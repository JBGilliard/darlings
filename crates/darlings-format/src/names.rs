//! File names (spec section 11) and the names of conflict copies (13.4).

use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization;

use crate::types::{Id, find_ulids, is_ulid_text};

/// The longest path of a file inside a project, in UTF-16 code units.
pub const MAX_PATH_UNITS: usize = 128;

/// The longest name of a file, in bytes of UTF-8.
pub const MAX_NAME_BYTES: usize = 255;

const MAX_SLUG_BYTES: usize = 64;
const MAX_EXTENSION_LEN: usize = 16;

/// The text that marks a file as a conflict copy of a sync service, in lowercase
/// (spec section 13.4).
const CONFLICT_TEXTS: [&str; 5] = [
    "conflicted copy",
    "sync-conflict",
    "-conflict-",
    "_conflict-",
    "[conflict]",
];

/// The name of a notes file that belongs to the project and not to a node.
pub const PROJECT_NOTES_NAME: &str = "project.md";

/// The prefix of the temporary files of an atomic write.
pub const TEMP_PREFIX: &str = ".darlings-tmp-";

/// A name that a producer must not write, with the reason.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    /// The name is not in Unicode normalization form NFC.
    #[error("the name is not in Unicode normalization form NFC")]
    NotNfc,
    /// The name has more than 255 bytes in UTF-8.
    #[error("the name has {0} bytes, and the limit is 255")]
    TooLong(usize),
    /// The name has a character that Windows does not allow.
    #[error("the name has the character {0:?}, which a file name cannot have")]
    ForbiddenCharacter(char),
    /// The name ends with a space or a dot.
    #[error("the name ends with a space or a dot")]
    TrailingSpaceOrDot,
    /// The name is a device name that Windows reserves.
    #[error("the name is a device name that Windows reserves")]
    ReservedName,
    /// The name is empty.
    #[error("the name is empty")]
    Empty,
}

/// Checks the rules that all names that a producer writes follow (spec
/// section 11.3).
///
/// # Errors
///
/// Returns the first rule that the name breaks.
pub fn check_file_name(name: &str) -> Result<(), NameError> {
    if name.is_empty() {
        return Err(NameError::Empty);
    }
    if !name.nfc().eq(name.chars()) {
        return Err(NameError::NotNfc);
    }
    if name.len() > MAX_NAME_BYTES {
        return Err(NameError::TooLong(name.len()));
    }
    if let Some(bad) = name
        .chars()
        .find(|c| "<>:\"/\\|?*".contains(*c) || c.is_control())
    {
        return Err(NameError::ForbiddenCharacter(bad));
    }
    if name.ends_with(' ') || name.ends_with('.') {
        return Err(NameError::TrailingSpaceOrDot);
    }
    let stem = name.split('.').next().unwrap_or(name).to_uppercase();
    if is_reserved_device_name(&stem) {
        return Err(NameError::ReservedName);
    }
    Ok(())
}

fn is_reserved_device_name(stem: &str) -> bool {
    if matches!(stem, "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    let Some(number) = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
    else {
        return false;
    };
    matches!(
        number,
        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "\u{b9}" | "\u{b2}" | "\u{b3}"
    )
}

/// The form of a name for the comparison of two names on a file system that
/// ignores case (spec section 11.4).
#[must_use]
pub fn fold_name(name: &str) -> String {
    name.nfc().collect::<String>().to_lowercase()
}

/// Groups the names that a file system without case sensitivity treats as one
/// name (spec section 11.4). Each returned group has two names or more.
pub(crate) fn colliding_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<Vec<&'a str>> {
    let mut groups: std::collections::BTreeMap<String, Vec<&str>> =
        std::collections::BTreeMap::new();
    for name in names {
        groups.entry(fold_name(name)).or_default().push(name);
    }
    groups
        .into_values()
        .filter(|group| group.len() > 1)
        .collect()
}

/// The number of UTF-16 code units of a path (spec section 11.6).
#[must_use]
pub fn path_units(path: &str) -> usize {
    path.encode_utf16().count()
}

/// Makes the slug of a title (spec section 11.2).
///
/// The result is deterministic: the same title gives the same slug on every
/// platform.
#[must_use]
pub fn slug(title: &str) -> String {
    let lowered: String = title.nfc().collect::<String>().to_lowercase();
    let mut slug = String::new();
    let mut pending_hyphen = false;
    for c in lowered.chars() {
        if is_letter_mark_or_number(c) {
            if pending_hyphen && !slug.is_empty() {
                slug.push('-');
            }
            pending_hyphen = false;
            slug.push(c);
        } else {
            pending_hyphen = true;
        }
    }
    let mut end = slug.len().min(MAX_SLUG_BYTES);
    while !slug.is_char_boundary(end) {
        end -= 1;
    }
    slug.truncate(end);
    let slug = slug.trim_end_matches('-');
    let slug: String = slug.nfc().collect();
    if slug.is_empty() {
        "untitled".to_owned()
    } else {
        slug
    }
}

fn is_letter_mark_or_number(c: char) -> bool {
    use GeneralCategory::{
        DecimalNumber, EnclosingMark, LetterNumber, LowercaseLetter, ModifierLetter,
        NonspacingMark, OtherLetter, OtherNumber, SpacingMark, TitlecaseLetter, UppercaseLetter,
    };
    matches!(
        get_general_category(c),
        UppercaseLetter
            | LowercaseLetter
            | TitlecaseLetter
            | ModifierLetter
            | OtherLetter
            | NonspacingMark
            | SpacingMark
            | EnclosingMark
            | DecimalNumber
            | LetterNumber
            | OtherNumber
    )
}

/// The extension for an attachment: lowercase letters and digits, 16
/// characters or fewer. Anything else becomes `bin`.
#[must_use]
pub fn attachment_extension(original: &str) -> String {
    let lowered = original.trim_start_matches('.').to_ascii_lowercase();
    let valid = !lowered.is_empty()
        && lowered.len() <= MAX_EXTENSION_LEN
        && lowered
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    if valid && lowered != "md" {
        lowered
    } else {
        "bin".to_owned()
    }
}

/// The name of a file of a node, a record or an attachment (spec section
/// 11.1): `<slug>-<ULID>.<extension>`.
#[must_use]
pub fn file_name(title: &str, id: &Id, extension: &str) -> String {
    format!("{}-{}.{}", slug(title), id, extension)
}

/// The name of the notes file of a node.
#[must_use]
pub fn notes_file_name(id: &Id) -> String {
    format!("{id}.md")
}

/// The parts of a name of the form `<slug>-<ULID>.<extension>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedName {
    /// The ID in the name.
    pub id: Id,
    /// The text before the ID, without the hyphen.
    pub slug: String,
    /// The extension, without the dot.
    pub extension: String,
}

/// Finds the ID in a name (spec section 11.1). A consumer matches the ID
/// without regard to case.
#[must_use]
pub fn parse_file_name(name: &str) -> Option<ParsedName> {
    let name: String = name.nfc().collect();
    let (stem, extension) = name.rsplit_once('.')?;
    if extension.is_empty() || stem.len() < 27 {
        return None;
    }
    let split = stem.len() - 26;
    if !stem.is_char_boundary(split) {
        return None;
    }
    let (head, id_text) = stem.split_at(split);
    let slug = head.strip_suffix('-')?;
    if !is_ulid_text(id_text) {
        return None;
    }
    Some(ParsedName {
        id: Id::parse(id_text).ok()?,
        slug: slug.to_owned(),
        extension: extension.to_owned(),
    })
}

/// The ID of a notes file named `<ULID>.md`.
#[must_use]
pub fn parse_notes_name(name: &str) -> Option<Id> {
    let stem = name.strip_suffix(".md")?;
    Id::parse(stem).ok()
}

/// True if the name has one of the texts of a conflict copy (spec section
/// 13.4). The comparison ignores case.
#[must_use]
pub fn has_conflict_text(name: &str) -> bool {
    let lowered = name.to_lowercase();
    CONFLICT_TEXTS.iter().any(|text| lowered.contains(text))
}

/// The IDs that a name contains, for the detection of conflict copies by ID
/// (spec section 13.3, rule 2).
#[must_use]
pub fn ids_in_name(name: &str) -> Vec<Id> {
    find_ulids(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "01KAZSP28027H6P3AMKDQG6STT";

    #[test]
    fn slug_follows_the_title() {
        assert_eq!(slug("Arrival"), "arrival");
        assert_eq!(slug("Chapter 3, abandoned"), "chapter-3-abandoned");
        assert_eq!(slug("  --Hello,   World!  "), "hello-world");
        assert_eq!(slug("The Salt Road"), "the-salt-road");
    }

    #[test]
    fn slug_of_empty_or_symbol_title_is_untitled() {
        assert_eq!(slug(""), "untitled");
        assert_eq!(slug("?!…"), "untitled");
    }

    #[test]
    fn slug_keeps_letters_marks_and_numbers_of_any_script() {
        assert_eq!(slug("Élan Vital"), "élan-vital");
        assert_eq!(slug("日本語 の 本"), "日本語-の-本");
        assert_eq!(slug("Ünï 2"), "ünï-2");
    }

    #[test]
    fn slug_converts_decomposed_text_to_nfc() {
        let decomposed = "Re\u{301}sume\u{301}";
        assert_eq!(slug(decomposed), "r\u{e9}sum\u{e9}");
    }

    #[test]
    fn slug_cuts_at_64_bytes_on_a_character_boundary() {
        let title = "é".repeat(50);
        let result = slug(&title);
        assert!(result.len() <= 64);
        assert_eq!(result.chars().count(), 32);
        let ascii = "a".repeat(100);
        assert_eq!(slug(&ascii).len(), 64);
    }

    #[test]
    fn slug_removes_hyphens_left_by_the_cut() {
        let title = format!("{} b", "a".repeat(63));
        assert_eq!(slug(&title), "a".repeat(63));
    }

    #[test]
    fn file_name_has_slug_id_and_extension() {
        let id = Id::parse(ID).expect("valid");
        assert_eq!(file_name("Arrival", &id, "md"), format!("arrival-{ID}.md"));
    }

    #[test]
    fn parse_file_name_finds_the_id() {
        let parsed = parse_file_name(&format!("arrival-{ID}.md")).expect("parses");
        assert_eq!(parsed.id.as_str(), ID);
        assert_eq!(parsed.slug, "arrival");
        assert_eq!(parsed.extension, "md");
        let lower = parse_file_name(&format!("x-{}.svg", ID.to_lowercase())).expect("parses");
        assert_eq!(lower.id.as_str(), ID);
    }

    #[test]
    fn parse_file_name_rejects_other_forms() {
        for name in [
            format!("arrival-{ID} (conflicted copy).md"),
            format!("arrival{ID}.md"),
            format!("{ID}.md"),
            "notes.md".to_owned(),
            format!("arrival-{ID}"),
        ] {
            assert!(parse_file_name(&name).is_none(), "{name}");
        }
    }

    #[test]
    fn notes_names() {
        assert_eq!(
            parse_notes_name(&format!("{ID}.md")).map(|id| id.to_string()),
            Some(ID.to_owned())
        );
        assert!(parse_notes_name("project.md").is_none());
    }

    #[test]
    fn name_rules() {
        assert!(check_file_name("arrival-01KAZSP28027H6P3AMKDQG6STT.md").is_ok());
        assert_eq!(check_file_name(""), Err(NameError::Empty));
        assert_eq!(
            check_file_name("a:b"),
            Err(NameError::ForbiddenCharacter(':'))
        );
        assert_eq!(
            check_file_name("a\u{7f}b"),
            Err(NameError::ForbiddenCharacter('\u{7f}'))
        );
        assert_eq!(check_file_name("a."), Err(NameError::TrailingSpaceOrDot));
        assert_eq!(check_file_name("a "), Err(NameError::TrailingSpaceOrDot));
        assert_eq!(check_file_name("Cafe\u{301}.md"), Err(NameError::NotNfc));
        assert_eq!(
            check_file_name(&"a".repeat(256)),
            Err(NameError::TooLong(256))
        );
    }

    #[test]
    fn windows_reserved_names() {
        for name in [
            "CON",
            "con.txt",
            "Nul.md",
            "COM1",
            "lpt9.md",
            "AUX.x.y",
            "com\u{b9}.md",
        ] {
            assert_eq!(
                check_file_name(name),
                Err(NameError::ReservedName),
                "{name}"
            );
        }
        assert!(check_file_name("console.md").is_ok());
        assert!(check_file_name("com10.md").is_ok());
    }

    #[test]
    fn fold_name_ignores_case_and_form() {
        assert_eq!(
            fold_name("R\u{e9}sum\u{e9}.MD"),
            fold_name("re\u{301}sume\u{301}.md")
        );
    }

    #[test]
    fn names_that_differ_only_in_case_or_form_collide() {
        let groups = colliding_names([
            "Arrival.md",
            "arrival.md",
            "other.md",
            "re\u{301}sume\u{301}.md",
            "r\u{e9}sum\u{e9}.md",
        ]);
        assert_eq!(groups.len(), 2);
        assert!(colliding_names(["a.md", "b.md"]).is_empty());
    }

    #[test]
    fn path_units_count_utf16() {
        assert_eq!(path_units("abc"), 3);
        assert_eq!(path_units("\u{1f600}"), 2);
    }

    #[test]
    fn conflict_texts_ignore_case() {
        for name in [
            "a (Joe's Conflicted Copy 2026-12-01).md",
            "a.sync-conflict-20261201-101500-ABCDEFG.md",
            "a-conflict-1.md",
            "a_conflict-2.md",
            "a [Conflict].md",
        ] {
            assert!(has_conflict_text(name), "{name}");
        }
        assert!(!has_conflict_text("arrival.md"));
    }

    #[test]
    fn attachment_extensions() {
        assert_eq!(attachment_extension("SVG"), "svg");
        assert_eq!(attachment_extension(".png"), "png");
        assert_eq!(attachment_extension("md"), "bin");
        assert_eq!(attachment_extension(""), "bin");
        assert_eq!(attachment_extension("a-b"), "bin");
        assert_eq!(attachment_extension(&"a".repeat(17)), "bin");
    }
}
