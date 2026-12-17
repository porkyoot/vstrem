//! ANSI/CSI/OSC escape-sequence and control-character sanitizer.

use std::iter::Peekable;
use std::str::Chars;

/// Strips ANSI/CSI/OSC escape sequences and disallowed control characters (`< 0x20` except `\n`/`\t`, plus `0x7F` and C1).
#[must_use]
pub fn strip_ansi_and_controls(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            skip_escape_sequence(&mut chars);
        } else if ch == '\n' || ch == '\t' || !ch.is_control() {
            out.push(ch);
        }
    }
    out
}

fn skip_escape_sequence(chars: &mut Peekable<Chars<'_>>) {
    match chars.peek().copied() {
        Some(']') => skip_osc_sequence(chars),
        Some('[') => skip_csi_sequence(chars),
        Some(next) if next != '\n' => {
            chars.next();
        }
        _ => {}
    }
}

fn skip_osc_sequence(chars: &mut Peekable<Chars<'_>>) {
    chars.next();
    while let Some(&ch) = chars.peek() {
        if ch == '\n' {
            break;
        }
        chars.next();
        if ch == '\x07' {
            break;
        }
        if ch == '\x1b' && chars.peek() == Some(&'\\') {
            chars.next();
            break;
        }
    }
}

fn skip_csi_sequence(chars: &mut Peekable<Chars<'_>>) {
    chars.next();
    while let Some(&ch) = chars.peek() {
        if ch == '\n' {
            break;
        }
        chars.next();
        if ('@'..='~').contains(&ch) {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::strip_ansi_and_controls;

    #[test]
    fn strips_osc52_csi_and_control_bytes_preserving_newlines_and_tabs() {
        let raw = "\x1b]52;c;YWJj\x07\x1b[31mhello\x1b[0m\t\n\x00\x1f\x7fworld\x1b]0;t\x1b\\!";
        assert_eq!(strip_ansi_and_controls(raw), "hello\t\nworld!");
    }

    #[test]
    fn preserves_newline_immediately_after_escape_and_handles_short_osc() {
        assert_eq!(strip_ansi_and_controls("a\x1b\nb"), "a\nb");
        assert_eq!(strip_ansi_and_controls("a\x1bMhello"), "ahello");
        assert_eq!(strip_ansi_and_controls("a\x1b]0;a\x1bb\x07c"), "ac");
        assert_eq!(strip_ansi_and_controls("a\x1b]0;a\\b\x07c"), "ac");
        assert_eq!(strip_ansi_and_controls("a\x1b]title\nb"), "a\nb");
        assert_eq!(strip_ansi_and_controls("a\x1b[31\nb"), "a\nb");
    }
}
