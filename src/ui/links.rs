//! Addresses found in mail. The sender chooses them, so only a few kinds are opened.

use std::ops::Range;

use gpui::App;

const ALLOWED: [&str; 4] = ["https://", "http://", "mailto:", "tel:"];

fn allowed(link: &str) -> bool {
    ALLOWED.iter().any(|scheme| {
        link.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    })
}

/// Hands the address to the system's browser, mail or phone app.
pub fn open(link: &str, cx: &mut App) {
    if allowed(link) {
        cx.open_url(link);
    }
}

/// Byte ranges of the addresses written out in a plain text.
pub fn find(text: &str) -> Vec<Range<usize>> {
    text.split(|c: char| c.is_whitespace() || "<>\"".contains(c))
        .filter_map(|word| {
            let word = word.trim_start_matches(['(', '[', '\'']);
            // Punctuation that ends the sentence, not the address.
            let word = word.trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '\'']);
            if !allowed(word) {
                return None;
            }
            let start = word.as_ptr() as usize - text.as_ptr() as usize;
            Some(start..start + word.len())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_addresses_that_may_be_opened() {
        let text = "Veja (https://example.com/a?b=1). Escreva: <mailto:a@b.test>, \
                    nunca file:///etc/passwd ou javascript:alert(1)";
        let found: Vec<_> = find(text).into_iter().map(|r| &text[r]).collect();
        assert_eq!(found, ["https://example.com/a?b=1", "mailto:a@b.test"]);
    }
}
