//! Word counts.

/// Counts the words of a Markdown text.
///
/// A word is a run of characters between spaces that holds a letter or a
/// digit. Markers such as `#`, `>`, `-` and `* * *` are not words. The label
/// at the start of a footnote definition, such as `[^1]:`, is not a word.
#[must_use]
pub fn count_words(text: &str) -> u64 {
    text.split_whitespace()
        .filter(|token| token.chars().any(char::is_alphanumeric))
        .filter(|token| !is_footnote_label(token))
        .count() as u64
}

fn is_footnote_label(token: &str) -> bool {
    token.starts_with("[^") && token.ends_with("]:")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_between_spaces() {
        assert_eq!(count_words("The coach had been on the road."), 7);
    }

    #[test]
    fn markers_are_not_words() {
        assert_eq!(
            count_words("# Title\n\n> A quote\n\n- item\n\n* * *\n\nEnd"),
            5
        );
    }

    #[test]
    fn a_footnote_label_is_not_a_word() {
        assert_eq!(count_words("Text.[^1]\n\n[^1]: A note here."), 4);
    }

    #[test]
    fn an_empty_text_has_no_words() {
        assert_eq!(count_words(""), 0);
        assert_eq!(count_words("  \n \n"), 0);
    }

    #[test]
    fn counts_words_of_other_scripts() {
        assert_eq!(count_words("日本語 の 文章"), 3);
    }
}
