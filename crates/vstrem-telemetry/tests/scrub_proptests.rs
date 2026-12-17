//! Property-based tests for [`vstrem_telemetry::scrub_sensitive_log_text`].

use std::net::{Ipv4Addr, Ipv6Addr};

use proptest::prelude::*;
use vstrem_telemetry::scrub_sensitive_log_text;

#[test]
fn scrubs_osc52_and_json_wrapped_addresses() {
    let raw = "\x1b]52;c;c2VjcmV0\x07{\"ip\":\"fe80::1\",\"peer\":\"192.168.1.42:9000\"}";
    let scrubbed = scrub_sensitive_log_text(raw);
    assert_eq!(scrubbed, "{\"ip\":\"<ipv6>\",\"peer\":\"<ip>:9000\"}");
}

#[test]
fn handles_colon_paths_bearer_boundaries_and_non_numeric_ports() {
    let raw = "/home/alice:9000 my_bearer keep xBearer keep Bearer\n\
               Bearer   \n192.168.1.1:abc 192.168.1.1: :1:2:3: ::1:";
    let scrubbed = scrub_sensitive_log_text(raw);
    assert_eq!(
        scrubbed,
        "/home/<user>:9000 my_bearer keep xBearer keep Bearer\n\
         Bearer   \n192.168.1.1:abc <ip>: :1:2:3: ::1:"
    );
}

proptest! {
    #[test]
    fn never_emits_escape_or_disallowed_control_chars(raw in ".*") {
        let scrubbed = scrub_sensitive_log_text(&raw);
        for ch in scrubbed.chars() {
            prop_assert_ne!(ch, '\x1b');
            prop_assert_ne!(ch, '\x7f');
            if ch.is_control() {
                prop_assert!(ch == '\n' || ch == '\t');
            }
        }
    }

    #[test]
    fn redacts_arbitrary_ipv4_and_ipv6_even_in_json(
        ip4 in any::<Ipv4Addr>(),
        ip6 in any::<Ipv6Addr>(),
        port in 1_u16..=65535,
    ) {
        let s4 = ip4.to_string();
        let s6 = ip6.to_string();
        let line = format!("peer=\"{s4}:{port}\" {{\"ip\":\"{s6}\"}} [{s6}]:{port}");
        let scrubbed = scrub_sensitive_log_text(&line);
        prop_assert!(!scrubbed.contains(&s4));
        prop_assert!(!scrubbed.contains(&s6));
        prop_assert!(scrubbed.contains("<ip>"));
        prop_assert!(scrubbed.contains("<ipv6>"));
    }

    #[test]
    fn redacts_user_paths_and_secrets_with_delimiters(
        user in "[a-z][a-z0-9_]{2,12}",
        secret in "[A-Za-z0-9._-]{4,16}",
        uid in 1000_u32..65000,
    ) {
        let line = format!(
            "/home/{user}/file /Users/{user}/doc /run/user/{uid}/bus token=\"{secret}\" Bearer {secret}"
        );
        let scrubbed = scrub_sensitive_log_text(&line);
        prop_assert!(!scrubbed.contains(&user));
        prop_assert!(!scrubbed.contains(&secret));
        prop_assert!(!scrubbed.contains(&uid.to_string()));
        prop_assert!(scrubbed.contains("/home/<user>/file"));
        prop_assert!(scrubbed.contains("/Users/<user>/doc"));
        prop_assert!(scrubbed.contains("/run/user/<uid>/bus"));
        prop_assert!(scrubbed.contains("<redacted>"));
    }
}
