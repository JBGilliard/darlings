//! Scene files and graveyard records: Markdown with YAML front matter
//! (spec sections 5 and 10).
//!
//! The reader accepts YAML 1.2. The writer writes the strict subset of
//! section 5.3, with fixed key order and quoting, so that the output is
//! byte-stable.

use yaml_rust2::{Yaml, YamlLoader};

use crate::fields::{FieldError, Fields};
use crate::model::{
    Attributes, NodeCut, Parent, PassageCut, Record, RecordKind, Scene, Section, Unknown, Value,
};
use crate::types::Id;

/// A scene file or a record that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileError {
    pub(crate) line: Option<usize>,
    pub(crate) column: Option<usize>,
    pub(crate) message: String,
}

impl FileError {
    fn plain(message: impl Into<String>) -> Self {
        Self {
            line: None,
            column: None,
            message: message.into(),
        }
    }
}

impl From<FieldError> for FileError {
    fn from(error: FieldError) -> Self {
        Self::plain(error.0)
    }
}

/// Decodes the bytes of a text file: UTF-8, no byte order mark, line feeds.
pub(crate) fn decode_text(bytes: &[u8]) -> Result<String, FileError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| FileError::plain(format!("the file is not UTF-8: {error}")))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    Ok(if text.contains('\r') {
        text.replace("\r\n", "\n")
    } else {
        text.to_owned()
    })
}

/// The parts of a file that has front matter.
struct Split<'a> {
    front: &'a str,
    body: &'a str,
}

fn split_front_matter(text: &str) -> Option<Split<'_>> {
    let after_open = text.strip_prefix("---\n")?;
    let mut offset = 0;
    for line in after_open.split_inclusive('\n') {
        if line.trim_end_matches('\n') == "---" {
            return Some(Split {
                front: &after_open[..offset],
                body: &after_open[offset + line.len()..],
            });
        }
        offset += line.len();
    }
    None
}

/// True if the text starts with front matter.
pub(crate) fn has_front_matter(text: &str) -> bool {
    split_front_matter(text).is_some()
}

fn yaml_to_value(yaml: Yaml) -> Result<Value, FileError> {
    Ok(match yaml {
        Yaml::Null => Value::Null,
        Yaml::Boolean(flag) => Value::Bool(flag),
        Yaml::Integer(number) => Value::Int(number),
        Yaml::Real(text) => Value::Real(text),
        Yaml::String(text) => Value::Text(text),
        Yaml::Array(items) => Value::List(
            items
                .into_iter()
                .map(yaml_to_value)
                .collect::<Result<_, _>>()?,
        ),
        Yaml::Hash(entries) => Value::Map(yaml_entries(entries)?),
        Yaml::Alias(_) | Yaml::BadValue => {
            return Err(FileError::plain(
                "the front matter has a value that is not supported",
            ));
        }
    })
}

fn yaml_entries(entries: yaml_rust2::yaml::Hash) -> Result<Vec<(String, Value)>, FileError> {
    entries
        .into_iter()
        .map(|(key, value)| match key {
            Yaml::String(key) => Ok((key, yaml_to_value(value)?)),
            _ => Err(FileError::plain(
                "each key of the front matter must be a string",
            )),
        })
        .collect()
}

fn parse_front_matter(front: &str) -> Result<Vec<(String, Value)>, FileError> {
    let mut documents = YamlLoader::load_from_str(front).map_err(|error| FileError {
        // The front matter starts on line 2 of the file.
        line: Some(error.marker().line() + 1),
        column: Some(error.marker().col() + 1),
        message: error.info().to_owned(),
    })?;
    match documents.len() {
        0 => Ok(Vec::new()),
        1 => match documents.remove(0) {
            Yaml::Hash(entries) => yaml_entries(entries),
            Yaml::Null => Ok(Vec::new()),
            _ => Err(FileError::plain("the front matter must be a mapping")),
        },
        _ => Err(FileError::plain("the front matter must have one document")),
    }
}

pub(crate) fn read_attributes(fields: &mut Fields) -> Result<Attributes, FileError> {
    Ok(Attributes {
        title: fields.required_string("title")?,
        synopsis: fields.string("synopsis")?.unwrap_or_default(),
        label: fields.string("label")?,
        status: fields.string("status")?,
        keywords: fields.strings("keywords")?,
        include: fields.boolean("include")?.unwrap_or(true),
        target_words: fields.count("target_words")?,
    })
}

fn read_custom(fields: &mut Fields) -> Result<Vec<(String, Value)>, FileError> {
    let Some(entries) = fields.map("custom")? else {
        return Ok(Vec::new());
    };
    for (key, value) in &entries {
        if !matches!(
            value,
            Value::Text(_) | Value::Int(_) | Value::Real(_) | Value::Bool(_)
        ) {
            return Err(FileError::plain(format!(
                "the key `custom.{key}` must be a string, a number or a boolean"
            )));
        }
    }
    Ok(entries)
}

/// Reads a scene file from decoded text.
pub(crate) fn parse_scene(text: &str) -> Result<Scene, FileError> {
    let split =
        split_front_matter(text).ok_or_else(|| FileError::plain("the file has no front matter"))?;
    let mut fields = Fields::new(parse_front_matter(split.front)?);
    Ok(Scene {
        id: fields.id("id")?,
        attributes: read_attributes(&mut fields)?,
        created: fields.timestamp("created")?,
        custom: read_custom(&mut fields)?,
        unknown: fields.into_unknown(),
        body: split.body.to_owned(),
    })
}

fn read_parent(text: &str, key: &str) -> Result<Parent, FileError> {
    if let Some(section) = Section::from_name(text) {
        return Ok(Parent::Section(section));
    }
    Id::parse(text).map(Parent::Folder).map_err(|_| {
        FileError::plain(format!(
            "the key `cut.{key}` must be an ID or a section name"
        ))
    })
}

fn read_node_cut(entries: Vec<(String, Value)>) -> Result<NodeCut, FileError> {
    let mut fields = Fields::new(entries);
    let section_text = fields.required_string("section")?;
    let from_text = fields.required_string("from")?;
    Ok(NodeCut {
        at: fields
            .timestamp("at")?
            .ok_or_else(|| FileError::plain("the key `cut.at` is missing"))?,
        section: Section::from_name(&section_text)
            .ok_or_else(|| FileError::plain("the key `cut.section` must be a section name"))?,
        from: read_parent(&from_text, "from")?,
        after: fields.optional_id("after")?,
    })
}

fn read_passage_cut(entries: Vec<(String, Value)>) -> Result<PassageCut, FileError> {
    let mut fields = Fields::new(entries);
    Ok(PassageCut {
        at: fields
            .timestamp("at")?
            .ok_or_else(|| FileError::plain("the key `cut.at` is missing"))?,
        scene: fields.id("scene")?,
        before_text: fields.string("before_text")?,
        after_text: fields.string("after_text")?,
    })
}

/// Reads a record of the graveyard from decoded text. An attachment of a
/// record of the kind `file` is added by the caller.
pub(crate) fn parse_record(text: &str) -> Result<Record, FileError> {
    let split =
        split_front_matter(text).ok_or_else(|| FileError::plain("the file has no front matter"))?;
    let mut fields = Fields::new(parse_front_matter(split.front)?);
    let id = fields.id("id")?;
    let attributes = read_attributes(&mut fields)?;
    let kind_text = fields.required_string("kind")?;
    let cut = fields
        .map("cut")?
        .ok_or_else(|| FileError::plain("the key `cut` is missing"))?;
    let created = fields.timestamp("created")?;
    let custom = read_custom(&mut fields)?;
    let mut unknown = fields.into_unknown();
    let kind = if kind_text == "scene" {
        RecordKind::Scene {
            created,
            custom,
            body: split.body.to_owned(),
            cut: read_node_cut(cut)?,
        }
    } else {
        // `created` and `custom` belong to scenes. Keep them if another kind has them.
        if let Some(created) = created {
            unknown.push(("created".to_owned(), Value::Text(created.to_string())));
        }
        if !custom.is_empty() {
            unknown.push(("custom".to_owned(), Value::Map(custom)));
        }
        match kind_text.as_str() {
            "folder" => RecordKind::Folder {
                cut: read_node_cut(cut)?,
            },
            "file" => RecordKind::File {
                attachment: crate::model::Attachment {
                    extension: String::new(),
                    bytes: Vec::new(),
                },
                cut: read_node_cut(cut)?,
            },
            "passage" => RecordKind::Passage {
                text: split.body.to_owned(),
                cut: read_passage_cut(cut)?,
            },
            _ => {
                return Err(FileError::plain(
                    "the key `kind` must be scene, folder, file or passage",
                ));
            }
        }
    };
    Ok(Record {
        id,
        attributes,
        unknown,
        kind,
    })
}

/// Writes YAML in the strict subset of section 5.3.
struct Emitter {
    out: String,
}

impl Emitter {
    fn new() -> Self {
        Self {
            out: String::from("---\n"),
        }
    }

    fn line(&mut self, key: &str, value: &str) {
        self.out.push_str(&yaml_key(key));
        self.out.push_str(": ");
        self.out.push_str(value);
        self.out.push('\n');
    }

    fn string(&mut self, key: &str, value: &str) {
        self.line(key, &quote(value));
    }

    fn optional_string(&mut self, key: &str, value: Option<&str>) {
        if let Some(value) = value {
            self.string(key, value);
        }
    }

    fn attributes(&mut self, attributes: &Attributes) {
        self.string("title", &attributes.title);
        if !attributes.synopsis.is_empty() {
            self.string("synopsis", &attributes.synopsis);
        }
        self.optional_string("label", attributes.label.as_deref());
        self.optional_string("status", attributes.status.as_deref());
        if !attributes.keywords.is_empty() {
            let items: Vec<String> = attributes.keywords.iter().map(|k| quote(k)).collect();
            self.line("keywords", &format!("[{}]", items.join(", ")));
        }
        if !attributes.include {
            self.line("include", "false");
        }
        if let Some(words) = attributes.target_words {
            self.line("target_words", &words.to_string());
        }
    }

    fn created_and_custom(
        &mut self,
        created: Option<&crate::types::Timestamp>,
        custom: &[(String, Value)],
    ) {
        self.optional_string("created", created.map(crate::types::Timestamp::as_str));
        if !custom.is_empty() {
            self.out.push_str("custom:\n");
            for (key, value) in custom {
                self.out.push_str("  ");
                self.out.push_str(&yaml_key(key));
                self.out.push_str(": ");
                self.out.push_str(&flow(value));
                self.out.push('\n');
            }
        }
    }

    fn unknown(&mut self, unknown: &Unknown) {
        for (key, value) in unknown {
            self.line(key, &flow(value));
        }
    }

    fn mapping(&mut self, key: &str, entries: &[(&str, Option<String>)]) {
        self.out.push_str(key);
        self.out.push_str(":\n");
        for (name, value) in entries {
            if let Some(value) = value {
                self.out.push_str("  ");
                self.out.push_str(name);
                self.out.push_str(": ");
                self.out.push_str(&quote(value));
                self.out.push('\n');
            }
        }
    }

    fn finish(mut self, body: &str) -> String {
        self.out.push_str("---\n");
        self.out.push_str(body);
        if !body.is_empty() && !body.ends_with('\n') {
            self.out.push('\n');
        }
        self.out
    }
}

fn parent_text(parent: &Parent) -> String {
    match parent {
        Parent::Section(section) => section.name().to_owned(),
        Parent::Folder(id) => id.to_string(),
    }
}

/// Renders a scene file.
pub(crate) fn render_scene(scene: &Scene) -> String {
    let mut emitter = Emitter::new();
    emitter.string("id", scene.id.as_str());
    emitter.attributes(&scene.attributes);
    emitter.created_and_custom(scene.created.as_ref(), &scene.custom);
    emitter.unknown(&scene.unknown);
    emitter.finish(&scene.body)
}

/// Renders a record of the graveyard. The attachment of a record of the kind
/// `file` is a second file and is not part of the text.
pub(crate) fn render_record(record: &Record) -> String {
    let mut emitter = Emitter::new();
    emitter.string("id", record.id.as_str());
    emitter.attributes(&record.attributes);
    let mut body = "";
    match &record.kind {
        RecordKind::Scene {
            created,
            custom,
            body: text,
            cut,
        } => {
            emitter.created_and_custom(created.as_ref(), custom);
            emitter.string("kind", "scene");
            emitter.mapping("cut", &node_cut_entries(cut));
            body = text;
        }
        RecordKind::Folder { cut } => {
            emitter.string("kind", "folder");
            emitter.mapping("cut", &node_cut_entries(cut));
        }
        RecordKind::File { cut, .. } => {
            emitter.string("kind", "file");
            emitter.mapping("cut", &node_cut_entries(cut));
        }
        RecordKind::Passage { text, cut } => {
            emitter.string("kind", "passage");
            emitter.mapping(
                "cut",
                &[
                    ("at", Some(cut.at.to_string())),
                    ("scene", Some(cut.scene.to_string())),
                    ("before_text", cut.before_text.clone()),
                    ("after_text", cut.after_text.clone()),
                ],
            );
            body = text;
        }
    }
    emitter.unknown(&record.unknown);
    emitter.finish(body)
}

fn node_cut_entries(cut: &NodeCut) -> [(&'static str, Option<String>); 4] {
    [
        ("at", Some(cut.at.to_string())),
        ("section", Some(cut.section.name().to_owned())),
        ("from", Some(parent_text(&cut.from))),
        ("after", cut.after.as_ref().map(ToString::to_string)),
    ]
}

/// A double-quoted YAML string.
fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{feff}') => {
                out.push_str(&format!("\\u{:04x}", u32::from(c)));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A key of a mapping. A plain word stays plain. Any other key is quoted, and
/// so is a word that YAML 1.1 reads as a boolean or a null.
fn yaml_key(key: &str) -> String {
    let plain = key
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let reserved = matches!(
        key.to_ascii_lowercase().as_str(),
        "true" | "false" | "null" | "yes" | "no" | "on" | "off" | "y" | "n"
    );
    if plain && !reserved {
        key.to_owned()
    } else {
        quote(key)
    }
}

/// A value in flow style, which is also valid JSON except for `Real`.
fn flow(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Int(number) => number.to_string(),
        Value::Real(text) => text.clone(),
        Value::Text(text) | Value::Datetime(text) => quote(text),
        Value::List(items) => {
            format!(
                "[{}]",
                items.iter().map(flow).collect::<Vec<_>>().join(", ")
            )
        }
        Value::Map(entries) => format!(
            "{{{}}}",
            entries
                .iter()
                .map(|(key, value)| format!("{}: {}", quote(key), flow(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENE: &str = "---\nid: \"01KAZSP28027H6P3AMKDQG6STT\"\ntitle: \"Arrival\"\nsynopsis: \"Mara reaches the salt town at dusk.\"\nlabel: \"pov-mara\"\nstatus: \"draft\"\nkeywords: [\"sea\", \"salt\"]\ninclude: true\ntarget_words: 1800\n---\nThe coach stopped.\n";

    #[test]
    fn reads_a_scene() {
        let scene = parse_scene(SCENE).expect("valid scene");
        assert_eq!(scene.attributes.title, "Arrival");
        assert_eq!(scene.attributes.keywords, ["sea", "salt"]);
        assert_eq!(scene.attributes.target_words, Some(1800));
        assert_eq!(scene.body, "The coach stopped.\n");
    }

    #[test]
    fn writes_the_scene_in_fixed_order_without_defaults() {
        let scene = parse_scene(SCENE).expect("valid scene");
        let text = render_scene(&scene);
        assert_eq!(text, SCENE.replace("include: true\n", ""));
    }

    #[test]
    fn unknown_keys_are_kept_after_the_known_keys() {
        let text = "---\nid: \"01KAZSP28027H6P3AMKDQG6STT\"\nfuture: {a: 1, b: [x, y]}\ntitle: \"A\"\n---\n";
        let scene = parse_scene(text).expect("valid scene");
        assert_eq!(scene.unknown.len(), 1);
        let out = render_scene(&scene);
        assert_eq!(
            out,
            "---\nid: \"01KAZSP28027H6P3AMKDQG6STT\"\ntitle: \"A\"\nfuture: {\"a\": 1, \"b\": [\"x\", \"y\"]}\n---\n"
        );
    }

    #[test]
    fn yaml_11_words_are_strings_when_quoted_and_not_booleans() {
        let text = "---\nid: \"01KAZSP28027H6P3AMKDQG6STT\"\ntitle: \"no\"\nstatus: \"yes\"\n---\n";
        let scene = parse_scene(text).expect("valid scene");
        assert_eq!(scene.attributes.title, "no");
        assert_eq!(render_scene(&scene), text);
    }

    #[test]
    fn a_title_that_is_not_a_string_is_an_error() {
        let text = "---\nid: \"01KAZSP28027H6P3AMKDQG6STT\"\ntitle: 2026\n---\n";
        let error = parse_scene(text).expect_err("title is a number");
        assert!(error.message.contains("title"), "{}", error.message);
    }

    #[test]
    fn yaml_errors_have_a_line_and_column() {
        let text = "---\nid: \"01KAZSP28027H6P3AMKDQG6STT\"\ntitle: \"A\n---\n";
        let error = parse_scene(text).expect_err("unterminated string");
        assert!(error.line.is_some());
    }

    #[test]
    fn escapes_control_characters() {
        assert_eq!(
            quote("a\nb\t\"c\"\\\u{7}"),
            "\"a\\nb\\t\\\"c\\\"\\\\\\u0007\""
        );
    }

    #[test]
    fn crlf_and_byte_order_mark_are_accepted() {
        let bytes = format!("\u{feff}{}", SCENE.replace('\n', "\r\n"));
        let text = decode_text(bytes.as_bytes()).expect("utf-8");
        assert_eq!(
            parse_scene(&text).expect("valid").attributes.title,
            "Arrival"
        );
    }

    #[test]
    fn a_file_without_front_matter_is_not_a_scene() {
        assert!(!has_front_matter("Just text.\n"));
        assert!(!has_front_matter("---\nid: x\n"));
        assert!(has_front_matter("---\n---\n"));
    }

    #[test]
    fn custom_keys_that_look_like_booleans_are_quoted() {
        assert_eq!(yaml_key("no"), "\"no\"");
        assert_eq!(yaml_key("pov"), "pov");
        assert_eq!(yaml_key("a-b"), "\"a-b\"");
    }
}
