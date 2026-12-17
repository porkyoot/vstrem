//! Pure privacy-scrubbing sanitizer for exported telemetry logs (`screen-14`).

use std::net::{Ipv4Addr, Ipv6Addr};

const SECRET_KEYS: &[&str] = &["token=", "secret=", "password=", "passwd=", "api_key="];

/// Redacts `/home/<user>`, IPv4/IPv6 addresses, and secret credentials from log text.
#[must_use]
pub fn scrub_sensitive_log_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for (idx, line) in input.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        scrub_line(line, &mut out);
    }
    out
}

fn scrub_line(line: &str, out: &mut String) {
    let mut tokens = line.split(' ').peekable();
    let mut first = true;
    let mut redact_next = false;
    while let Some(tok) = tokens.next() {
        if !first {
            out.push(' ');
        }
        first = false;
        if redact_next {
            out.push_str("<redacted>");
            redact_next = false;
            continue;
        }
        if tok.eq_ignore_ascii_case("Bearer") && tokens.peek().is_some() {
            out.push_str(tok);
            redact_next = true;
            continue;
        }
        out.push_str(&scrub_token(tok));
    }
}

fn scrub_token(tok: &str) -> String {
    if let Some(redacted) = scrub_secret_kv(tok) {
        return redacted;
    }
    let scrubbed_home = scrub_home_paths(tok);
    scrub_ip_in_token(&scrubbed_home)
}

fn scrub_secret_kv(tok: &str) -> Option<String> {
    let lower = tok.to_ascii_lowercase();
    for key in SECRET_KEYS {
        if let Some(pos) = lower.find(key) {
            let prefix_end = pos + key.len();
            return Some(format!("{}<redacted>", &tok[..prefix_end]));
        }
    }
    None
}

fn scrub_home_paths(tok: &str) -> String {
    let mut result = String::with_capacity(tok.len());
    let mut rest = tok;
    while let Some(idx) = rest.find("/home/") {
        result.push_str(&rest[..idx]);
        result.push_str("/home/<user>");
        let after = &rest[idx + "/home/".len()..];
        let user_len = after
            .find(['/', ':', ',', ')', ']', '"', '\''])
            .unwrap_or(after.len());
        rest = &after[user_len..];
    }
    result.push_str(rest);
    result
}

fn scrub_ip_in_token(tok: &str) -> String {
    let trimmed_end = tok.trim_end_matches([',', ';', ')', '"', '\'']);
    let suffix = &tok[trimmed_end.len()..];
    let core = trimmed_end;
    if let Some(replaced) = try_scrub_bracketed_ipv6(core) {
        return format!("{replaced}{suffix}");
    }
    if core.parse::<Ipv6Addr>().is_ok() {
        return format!("<ipv6>{suffix}");
    }
    if let Some((host, port)) = split_host_port(core)
        && host.parse::<Ipv4Addr>().is_ok()
    {
        return format!("<ip>:{port}{suffix}");
    }
    if core.parse::<Ipv4Addr>().is_ok() {
        return format!("<ip>{suffix}");
    }
    tok.to_owned()
}

fn try_scrub_bracketed_ipv6(core: &str) -> Option<String> {
    let rest = core.strip_prefix('[')?;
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
    if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) {
        Some((host, port))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::scrub_sensitive_log_text;

    #[test]
    fn scrubs_home_paths_ipv4_ipv6_and_secrets() {
        let raw = "2026-12-17 INFO loading /home/alice/models/avatar.vrm from 192.168.1.42:9000 and [::1]:7842\n\
                   WARN peer fe80::1ff:fe23:4567:890a sent token=supersecret123 Bearer abc.def.ghi";
        let scrubbed = scrub_sensitive_log_text(raw);
        assert!(scrubbed.contains("/home/<user>/models/avatar.vrm"));
        assert!(!scrubbed.contains("alice"));
        assert!(scrubbed.contains("<ip>:9000"));
        assert!(!scrubbed.contains("192.168.1.42"));
        assert!(scrubbed.contains("[<ipv6>]:7842"));
        assert!(scrubbed.contains("<ipv6>"));
        assert!(!scrubbed.contains("fe80::1ff:fe23:4567:890a"));
        assert!(scrubbed.contains("token=<redacted>"));
        assert!(!scrubbed.contains("supersecret123"));
        assert!(scrubbed.contains("Bearer <redacted>"));
        assert!(!scrubbed.contains("abc.def.ghi"));
    }

    #[test]
    fn preserves_non_sensitive_versions_and_bare_home() {
        let raw = "vstrem v0.1.0 osc=ok /home/bob";
        let scrubbed = scrub_sensitive_log_text(raw);
        assert_eq!(scrubbed, "vstrem v0.1.0 osc=ok /home/<user>");
    }

    #[test]
    fn handles_trailing_punctuation_multiline_and_plain_ipv4() {
        let raw = "line1 10.0.0.5,\nline2 api_key=xyz999;\nline3 192.168.1.1:";
        let scrubbed = scrub_sensitive_log_text(raw);
        assert_eq!(
            scrubbed,
            "line1 <ip>,\nline2 api_key=<redacted>\nline3 192.168.1.1:"
        );
    }
}
