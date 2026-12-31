// SPDX-License-Identifier: GPL-3.0-or-later

//! POSIX-style display quoting for program names and arguments.

use std::ffi::OsStr;

/// Quotes one word for human display; never used to invoke a shell.
pub(super) fn quote_word(word: &OsStr) -> String {
    let text = word.to_string_lossy();
    if !text.is_empty() && text.chars().all(is_plain) {
        return text.into_owned();
    }
    let mut out = String::from("'");
    for c in text.chars() {
        if c == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

fn is_plain(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '-' | '_' | '.' | '/' | ':' | '@' | '=' | '+' | ',' | '%')
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::quote_word;

    #[test]
    fn quotes_plain_and_unsafe_words() {
        assert_eq!(quote_word(OsStr::new("-o")), "-o");
        assert_eq!(quote_word(OsStr::new("")), "''");
        assert_eq!(quote_word(OsStr::new("a b")), "'a b'");
        assert_eq!(quote_word(OsStr::new("it's")), "'it'\\''s'");
    }
}
