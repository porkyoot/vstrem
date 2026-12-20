//! Pure privacy-scrubbing and ANSI/control-character sanitizer for exported telemetry logs.

use std::net::{Ipv4Addr, Ipv6Addr};

use crate::scrub_ansi::strip_ansi_and_controls;

const SECRET_KEYS: &[&str] = &["token=", "secret=", "password=", "passwd=", "api_key="];
const USER_PATH_PREFIXES: &[(&str, &str)] = &[
    ("/home/", "/home/<user>"),
    ("/Users/", "/Users/<user>"),
    ("/run/user/", "/run/user/<uid>"),
];

struct UserPathMatch {
    idx: usize,
    prefix_len: usize,
    replacement: &'static str,
}

/// Sanitizes ANSI/CSI/OSC escape sequences, control characters, user paths, IPs, and secrets.
#[must_use]
pub fn scrub_sensitive_log_text(input: &str) -> String {
    let clean = strip_ansi_and_controls(input);
    let paths_scrubbed = scrub_user_paths(&clean);
    let secrets_scrubbed = scrub_secrets(&paths_scrubbed);
    scrub_ips(&secrets_scrubbed)
}

const fn is_value_delimiter(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\n' | ',' | ';' | ')' | ']' | '}' | '"' | '\'' | '=' | '<' | '>'
    )
}

fn scrub_user_paths(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(found) = find_next_user_path(rest) {
        let after = &rest[found.idx + found.prefix_len..];
        if after.starts_with("<user>") || after.starts_with("<uid>") {
            result.push_str(&rest[..found.idx + found.prefix_len]);
            rest = after;
            continue;
        }
        result.push_str(&rest[..found.idx]);
        result.push_str(found.replacement);
        let seg_len = after
            .find(|c: char| c == '/' || c == ':' || is_value_delimiter(c))
            .unwrap_or(after.len());
        rest = &after[seg_len..];
    }
    result.push_str(rest);
    result
}

fn find_next_user_path(s: &str) -> Option<UserPathMatch> {
    USER_PATH_PREFIXES
        .iter()
        .filter_map(|&(prefix, replacement)| {
            s.find(prefix).map(|idx| UserPathMatch {
                idx,
                prefix_len: prefix.len(),
                replacement,
            })
        })
        .min_by_key(|m| m.idx)
}

fn scrub_secrets(input: &str) -> String {
    let after_kv = scrub_secret_kvs(input);
    scrub_bearer_tokens(&after_kv)
}

fn scrub_secret_kvs(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some((idx, key_len)) = find_next_secret_kv(rest) {
        let prefix_end = idx + key_len;
        out.push_str(&rest[..prefix_end]);
        let after = &rest[prefix_end..];
        let after_quote = if after.starts_with('"') || after.starts_with('\'') {
            out.push_str(&after[..1]);
            &after[1..]
        } else {
            after
        };
        out.push_str("<redacted>");
        rest = after_quote.strip_prefix("<redacted>").unwrap_or_else(|| {
            let len = after_quote
                .find(is_value_delimiter)
                .unwrap_or(after_quote.len());
            &after_quote[len..]
        });
    }
    out.push_str(rest);
    out
}

fn find_next_secret_kv(s: &str) -> Option<(usize, usize)> {
    let lower = s.to_ascii_lowercase();
    SECRET_KEYS
        .iter()
        .filter_map(|key| lower.find(key).map(|idx| (idx, key.len())))
        .min_by_key(|&(idx, _)| idx)
}

fn scrub_bearer_tokens(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(idx) = find_bearer_prefix(rest) {
        let after_bearer = &rest[idx + "bearer".len()..];
        let ws_len = after_bearer
            .find(|c: char| c != ' ' && c != '\t')
            .unwrap_or(after_bearer.len());
        let token_start = &after_bearer[ws_len..];
        let tok_len = token_start
            .find(is_value_delimiter)
            .unwrap_or(token_start.len());
        if ws_len == 0 || tok_len == 0 {
            out.push_str(&rest[..idx + "bearer".len() + ws_len]);
            rest = token_start;
            continue;
        }
        out.push_str(&rest[..idx + "bearer".len() + ws_len]);
        out.push_str("<redacted>");
        rest = &token_start[tok_len..];
    }
    out.push_str(rest);
    out
}

fn find_bearer_prefix(s: &str) -> Option<usize> {
    let lower = s.to_ascii_lowercase();
    let mut offset = 0;
    while let Some(pos) = lower[offset..].find("bearer") {
        let abs = offset + pos;
        let prev_ok = abs == 0
            || !s[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if prev_ok {
            return Some(abs);
        }
        offset = abs + "bearer".len();
    }
    None
}

const fn is_ip_delimiter(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\n' | ',' | ';' | '(' | ')' | '{' | '}' | '"' | '\'' | '=' | '<' | '>'
    )
}

fn scrub_ips(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut start = 0;
    for (idx, ch) in input.char_indices() {
        if is_ip_delimiter(ch) {
            if idx > start {
                scrub_ip_span(&input[start..idx], &mut out);
            }
            out.push(ch);
            start = idx + ch.len_utf8();
        }
    }
    if start < input.len() {
        scrub_ip_span(&input[start..], &mut out);
    }
    out
}

fn scrub_ip_span(span: &str, out: &mut String) {
    if let Some(replaced) = try_scrub_bracketed_ipv6(span) {
        out.push_str(&replaced);
        return;
    }
    if span.parse::<Ipv6Addr>().is_ok() {
        out.push_str("<ipv6>");
        return;
    }
    let (core, trailing_colon) = span.strip_suffix(':').map_or((span, ""), |s| (s, ":"));
    if let Some((host, port)) = split_host_port(core)
        && host.parse::<Ipv4Addr>().is_ok()
    {
        out.push_str("<ip>:");
        out.push_str(port);
        out.push_str(trailing_colon);
        return;
    }
    if core.parse::<Ipv4Addr>().is_ok() {
        out.push_str("<ip>");
        out.push_str(trailing_colon);
        return;
    }
    out.push_str(span);
}

fn try_scrub_bracketed_ipv6(span: &str) -> Option<String> {
    let rest = span.strip_prefix('[')?;
    let close = rest.find(']')?;
    let inner = &rest[..close];
    if inner.parse::<Ipv6Addr>().is_ok() {
        let after = &rest[close + 1..];
        return Some(format!("[<ipv6>]{after}"));
    }
    None
}

fn split_host_port(core: &str) -> Option<(&str, &str)> {
    let (host, port) = core.rsplit_once(':')?;
    (!port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())).then_some((host, port))
}

#[cfg(test)]
mod tests {
    use super::scrub_sensitive_log_text;

    #[test]
    fn scrubs_ansi_paths_ips_json_and_secrets() {
        let raw = "\x1b]52;c;YWJj\x07\x1b[31m2026-12-17\x1b[0m INFO \
                   loading /home/alice/models/avatar.vrm /Users/bob/a /run/user/1000/sock \
                   peer=\"192.168.1.42:9000\" {\"ip\":\"fe80::1\"} [::1]:7842\n\
                   WARN token=\"supersecret123\" Bearer abc.def.ghi\x00\x7f";
        let scrubbed = scrub_sensitive_log_text(raw);
        assert!(!scrubbed.contains('\x1b'));
        assert!(!scrubbed.contains("52;c;YWJj"));
        assert!(scrubbed.contains("/home/<user>/models/avatar.vrm"));
        assert!(scrubbed.contains("/Users/<user>/a"));
        assert!(scrubbed.contains("/run/user/<uid>/sock"));
        assert!(scrubbed.contains("peer=\"<ip>:9000\""));
        assert!(scrubbed.contains("{\"ip\":\"<ipv6>\"}"));
        assert!(scrubbed.contains("[<ipv6>]:7842"));
        assert!(scrubbed.contains("token=\"<redacted>\""));
        assert!(scrubbed.contains("Bearer <redacted>"));
        assert_eq!(scrub_sensitive_log_text(&scrubbed), scrubbed);
    }

    #[test]
    fn preserves_non_sensitive_versions_and_punctuation() {
        let raw = "vstrem v0.1.0 osc=ok\nline2 api_key=xyz999;\nline3 192.168.1.1:";
        let expected = "vstrem v0.1.0 osc=ok\nline2 api_key=<redacted>;\nline3 <ip>:";
        assert_eq!(scrub_sensitive_log_text(raw), expected);
    }
}
