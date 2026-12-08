//! The manifest `darlings.toml` (spec sections 3 and 4).

use std::collections::BTreeMap;
use std::path::Path;

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, Value as TomlValue};

use crate::error::Error;
use crate::fields::{Fields, is_color, is_definition_key};
use crate::model::{
    Attributes, DEFAULT_LANGUAGE, Definition, Manifest, Node, NodeContent, Parent, Section,
    Targets, Value,
};
use crate::problem::{Code, Problem};
use crate::scene_file::read_attributes;
use crate::types::{FormatVersion, Id};

/// The name of the manifest file.
pub const MANIFEST_NAME: &str = "darlings.toml";

/// The result of reading a manifest.
#[derive(Debug)]
pub(crate) struct ParsedManifest {
    pub(crate) manifest: Manifest,
    pub(crate) problems: Vec<Problem>,
    /// True if an entry could not be read and is not in the model. A write of
    /// the manifest would then remove it.
    pub(crate) lossy: bool,
    /// The title comments of the file (spec section 4.6).
    pub(crate) title_comments: BTreeMap<Id, String>,
}

fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let column = before
        .rsplit('\n')
        .next()
        .map_or(0, |last| last.chars().count())
        + 1;
    (line, column)
}

fn toml_to_value(value: &TomlValue) -> Value {
    match value {
        TomlValue::String(text) => Value::Text(text.value().clone()),
        TomlValue::Integer(number) => Value::Int(*number.value()),
        TomlValue::Float(number) => Value::Real(number.display_repr().into_owned()),
        TomlValue::Boolean(flag) => Value::Bool(*flag.value()),
        TomlValue::Datetime(time) => Value::Datetime(time.value().to_string()),
        TomlValue::Array(items) => Value::List(items.iter().map(toml_to_value).collect()),
        TomlValue::InlineTable(table) => Value::Map(
            table
                .iter()
                .map(|(key, item)| (key.to_owned(), toml_to_value(item)))
                .collect(),
        ),
    }
}

fn item_to_value(item: &Item) -> Option<Value> {
    match item {
        Item::None => None,
        Item::Value(value) => Some(toml_to_value(value)),
        Item::Table(table) => Some(table_to_value(table)),
        Item::ArrayOfTables(tables) => {
            Some(Value::List(tables.iter().map(table_to_value).collect()))
        }
    }
}

fn table_to_value(table: &Table) -> Value {
    Value::Map(
        table
            .iter()
            .filter_map(|(key, item)| Some((key.to_owned(), item_to_value(item)?)))
            .collect(),
    )
}

fn table_entries(table: &Table) -> Vec<(String, Value)> {
    match table_to_value(table) {
        Value::Map(entries) => entries,
        _ => Vec::new(),
    }
}

/// Reads the title comments of a manifest: the text after `#` on the line of
/// each `id` key of the binder.
pub(crate) fn read_title_comments(text: &str) -> BTreeMap<Id, String> {
    let mut comments = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("id = \"") else {
            continue;
        };
        let Some((id_text, tail)) = rest.split_once('"') else {
            continue;
        };
        let Ok(id) = Id::parse(id_text) else { continue };
        if let Some(title) = tail.strip_prefix(" # ") {
            comments.insert(id, title.to_owned());
        }
    }
    comments
}

/// Reads a manifest from decoded text.
///
/// `file` is the path that errors carry.
pub(crate) fn parse_manifest(file: &Path, text: &str) -> Result<ParsedManifest, Error> {
    let document = toml_edit::Document::parse(text).map_err(|error| {
        let (line, column) = line_and_column(text, error.span().map_or(0, |span| span.start));
        Error::ManifestSyntax {
            path: file.to_owned(),
            line,
            column,
            message: error.message().to_owned(),
        }
    })?;
    let mut fields = Fields::new(table_entries(document.as_table()));
    let invalid = |key: &'static str, message: String| Error::ManifestInvalid {
        path: file.to_owned(),
        key,
        message,
    };

    let version_text = fields
        .string("format_version")
        .map_err(|error| invalid("format_version", error.0))?
        .ok_or_else(|| invalid("format_version", "is missing".to_owned()))?;
    let format_version = FormatVersion::parse(&version_text).ok_or_else(|| {
        invalid(
            "format_version",
            "must have the form MAJOR.MINOR".to_owned(),
        )
    })?;
    match format_version.support() {
        crate::types::VersionSupport::TooNew => {
            return Err(Error::VersionTooNew {
                path: file.to_owned(),
                found: format_version,
            });
        }
        crate::types::VersionSupport::TooOld => {
            return Err(Error::VersionTooOld {
                path: file.to_owned(),
                found: format_version,
            });
        }
        crate::types::VersionSupport::Same | crate::types::VersionSupport::NewerMinor => {}
    }
    let id = fields.id("id").map_err(|error| invalid("id", error.0))?;
    let title = fields
        .required_string("title")
        .map_err(|error| invalid("title", error.0))?;

    let mut reader = Reader {
        problems: Vec::new(),
        lossy: false,
    };
    let manifest = Manifest {
        format_version,
        id,
        title,
        subtitle: reader
            .optional(fields.string("subtitle"))
            .unwrap_or_default(),
        authors: reader
            .optional(fields.strings("authors").map(Some))
            .unwrap_or_default(),
        language: reader
            .optional(fields.string("language"))
            .unwrap_or_else(|| DEFAULT_LANGUAGE.to_owned()),
        created: reader.optional(fields.timestamp("created")),
        targets: reader.targets(&mut fields),
        labels: reader.definitions(&mut fields, "labels", true),
        statuses: reader.definitions(&mut fields, "statuses", false),
        keywords: reader.definitions(&mut fields, "keywords", true),
        binder: reader.binder(&mut fields),
        unknown: fields.into_unknown(),
    };
    Ok(ParsedManifest {
        manifest,
        problems: reader.problems,
        lossy: reader.lossy,
        title_comments: read_title_comments(text),
    })
}

struct Reader {
    problems: Vec<Problem>,
    lossy: bool,
}

impl Reader {
    fn problem(&mut self, code: Code, message: String) {
        self.problems
            .push(Problem::new(code, message).at(MANIFEST_NAME));
    }

    /// A key of the manifest with the wrong type is left out and reported.
    fn optional<T>(&mut self, result: crate::fields::FieldResult<Option<T>>) -> Option<T> {
        match result {
            Ok(value) => value,
            Err(error) => {
                self.problem(Code::ManifestKeyInvalid, error.0);
                self.lossy = true;
                None
            }
        }
    }

    fn targets(&mut self, fields: &mut Fields) -> Targets {
        let entries = match fields.map("targets") {
            Ok(entries) => entries.unwrap_or_default(),
            Err(error) => {
                self.problem(Code::ManifestKeyInvalid, error.0);
                self.lossy = true;
                return Targets::default();
            }
        };
        let mut table = Fields::new(entries);
        let targets = Targets {
            words: self.optional(table.count("words")),
            session_words: self.optional(table.count("session_words")),
            deadline: self.optional(table.date("deadline")),
            unknown: Vec::new(),
        };
        Targets {
            unknown: table.into_unknown(),
            ..targets
        }
    }

    fn definitions(
        &mut self,
        fields: &mut Fields,
        table: &str,
        has_color: bool,
    ) -> Vec<Definition> {
        let entries = match fields.maps(table) {
            Ok(entries) => entries,
            Err(error) => {
                self.problem(Code::DefinitionInvalid, error.0);
                self.lossy = true;
                return Vec::new();
            }
        };
        let mut definitions = Vec::new();
        for entry in entries {
            let mut entry = Fields::new(entry);
            let key = entry.required_string("key");
            let name = entry.required_string("name");
            let color = if has_color {
                entry.string("color")
            } else {
                Ok(None)
            };
            let (Ok(key), Ok(name), Ok(color)) = (key, name, color) else {
                self.problem(
                    Code::DefinitionInvalid,
                    format!("an entry of `{table}` has no valid `key` and `name`"),
                );
                self.lossy = true;
                continue;
            };
            if !is_definition_key(&key) {
                self.problem(
                    Code::DefinitionInvalid,
                    format!("the key `{key}` of `{table}` must match [a-z0-9][a-z0-9-]{{0,31}}"),
                );
            }
            if color.as_deref().is_some_and(|text| !is_color(text)) {
                self.problem(
                    Code::DefinitionInvalid,
                    format!("the color of `{key}` in `{table}` must have the form #rrggbb"),
                );
            }
            definitions.push(Definition {
                key,
                name,
                color,
                unknown: entry.into_unknown(),
            });
        }
        definitions
    }

    fn binder(&mut self, fields: &mut Fields) -> Vec<Node> {
        let entries = match fields.maps("binder") {
            Ok(entries) => entries,
            Err(error) => {
                self.problem(Code::BinderNodeInvalid, error.0);
                self.lossy = true;
                return Vec::new();
            }
        };
        let mut nodes = Vec::new();
        for entry in entries {
            match read_node(Fields::new(entry)) {
                Ok(node) => nodes.push(node),
                Err((id, message)) => {
                    let mut problem =
                        Problem::new(Code::BinderNodeInvalid, message).at(MANIFEST_NAME);
                    if let Some(id) = id {
                        problem = problem.about(&id);
                    }
                    self.problems.push(problem);
                    self.lossy = true;
                }
            }
        }
        nodes
    }
}

fn read_node(mut fields: Fields) -> Result<Node, (Option<Id>, String)> {
    let id = fields.id("id").map_err(|error| (None, error.0))?;
    let fail = |message: String| (Some(id.clone()), message);
    let kind = fields
        .required_string("kind")
        .map_err(|error| fail(error.0))?;
    let parent_text = fields
        .required_string("parent")
        .map_err(|error| fail(error.0))?;
    let parent = match Section::from_name(&parent_text) {
        Some(section) => Parent::Section(section),
        None => Parent::Folder(
            Id::parse(&parent_text)
                .map_err(|_| fail("the key `parent` must be an ID or a section name".to_owned()))?,
        ),
    };
    let content = match kind.as_str() {
        "scene" => NodeContent::Scene,
        "folder" => NodeContent::Folder(node_attributes(&mut fields).map_err(&fail)?),
        "file" => NodeContent::File(node_attributes(&mut fields).map_err(&fail)?),
        _ => {
            return Err(fail(
                "the key `kind` must be scene, folder or file".to_owned(),
            ));
        }
    };
    Ok(Node {
        id: id.clone(),
        parent,
        content,
        unknown: fields.into_unknown(),
    })
}

fn node_attributes(fields: &mut Fields) -> Result<Attributes, String> {
    read_attributes(fields).map_err(|error| error.message)
}

// ---- writing

fn basic_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The TOML text of a value. TOML has no null, so a null is left out.
fn toml_text(value: &Value) -> Option<String> {
    Some(match value {
        Value::Null => return None,
        Value::Bool(flag) => flag.to_string(),
        Value::Int(number) => number.to_string(),
        Value::Real(text) | Value::Datetime(text) => text.clone(),
        Value::Text(text) => basic_string(text),
        Value::List(items) => {
            format!(
                "[{}]",
                items
                    .iter()
                    .filter_map(toml_text)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        Value::Map(entries) => {
            let parts: Vec<String> = entries
                .iter()
                .filter_map(|(key, value)| {
                    Some(format!("{} = {}", basic_string(key), toml_text(value)?))
                })
                .collect();
            if parts.is_empty() {
                "{}".to_owned()
            } else {
                format!("{{ {} }}", parts.join(", "))
            }
        }
    })
}

/// A value with the exact text that this crate chooses.
///
/// The text is parsed so that toml_edit keeps it as written.
fn raw_value(text: &str, comment: Option<&str>) -> Option<Item> {
    let mut value = text.parse::<TomlValue>().ok()?;
    value.decor_mut().set_prefix(" ");
    value.decor_mut().set_suffix(match comment {
        Some(title) => format!(" # {}", comment_text(title)),
        None => String::new(),
    });
    Some(Item::Value(value))
}

/// TOML does not allow control characters in a comment (spec section 4.6).
fn comment_text(title: &str) -> String {
    title
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

struct TableBuilder {
    table: Table,
}

impl TableBuilder {
    fn new(position: &mut isize) -> Self {
        let mut table = Table::new();
        table.set_position(Some(*position));
        *position += 1;
        table.decor_mut().set_prefix("\n");
        Self { table }
    }

    fn raw(&mut self, key: &str, text: &str) {
        self.raw_with_comment(key, text, None);
    }

    fn raw_with_comment(&mut self, key: &str, text: &str, comment: Option<&str>) {
        if let Some(item) = raw_value(text, comment) {
            self.table.insert(key, item);
        }
    }

    fn string(&mut self, key: &str, text: &str) {
        self.raw(key, &basic_string(text));
    }

    fn strings(&mut self, key: &str, items: &[String]) {
        let parts: Vec<String> = items.iter().map(|item| basic_string(item)).collect();
        self.raw(key, &format!("[{}]", parts.join(", ")));
    }

    fn unknown(&mut self, unknown: &[(String, Value)]) {
        for (key, value) in unknown {
            if let Some(text) = toml_text(value) {
                self.raw(key, &text);
            }
        }
    }
}

fn definitions_table(tables: &mut ArrayOfTables, position: &mut isize, definitions: &[Definition]) {
    for definition in definitions {
        let mut builder = TableBuilder::new(position);
        builder.string("key", &definition.key);
        builder.string("name", &definition.name);
        if let Some(color) = &definition.color {
            builder.string("color", color);
        }
        builder.unknown(&definition.unknown);
        tables.push(builder.table);
    }
}

fn add_attributes(builder: &mut TableBuilder, attributes: &Attributes) {
    builder.string("title", &attributes.title);
    if !attributes.synopsis.is_empty() {
        builder.string("synopsis", &attributes.synopsis);
    }
    if let Some(label) = &attributes.label {
        builder.string("label", label);
    }
    if let Some(status) = &attributes.status {
        builder.string("status", status);
    }
    if !attributes.keywords.is_empty() {
        builder.strings("keywords", &attributes.keywords);
    }
    if !attributes.include {
        builder.raw("include", "false");
    }
    if let Some(words) = attributes.target_words {
        builder.raw("target_words", &words.to_string());
    }
}

/// Renders the manifest with the key order of section 3.5.
///
/// `titles` gives the title of each scene for its title comment. A node that
/// is not in the map gets the comment that `fallback` has, if any.
pub(crate) fn render_manifest(
    manifest: &Manifest,
    scene_titles: &BTreeMap<Id, String>,
    fallback: &BTreeMap<Id, String>,
) -> String {
    let mut document = DocumentMut::new();
    let root = document.as_table_mut();
    let mut set_root = |key: &str, text: &str| {
        if let Some(item) = raw_value(text, None) {
            root.insert(key, item);
        }
    };
    set_root(
        "format_version",
        &basic_string(&manifest.format_version.to_string()),
    );
    set_root("id", &basic_string(manifest.id.as_str()));
    set_root("title", &basic_string(&manifest.title));
    if !manifest.subtitle.is_empty() {
        set_root("subtitle", &basic_string(&manifest.subtitle));
    }
    if !manifest.authors.is_empty() {
        let parts: Vec<String> = manifest
            .authors
            .iter()
            .map(|name| basic_string(name))
            .collect();
        set_root("authors", &format!("[{}]", parts.join(", ")));
    }
    if manifest.language != DEFAULT_LANGUAGE {
        set_root("language", &basic_string(&manifest.language));
    }
    if let Some(created) = &manifest.created {
        set_root("created", created.as_str());
    }
    for (key, value) in &manifest.unknown {
        if let Some(text) = toml_text(value) {
            set_root(key, &text);
        }
    }

    let mut position = 0isize;
    if !manifest.targets.is_empty() {
        let mut builder = TableBuilder::new(&mut position);
        if let Some(words) = manifest.targets.words {
            builder.raw("words", &words.to_string());
        }
        if let Some(words) = manifest.targets.session_words {
            builder.raw("session_words", &words.to_string());
        }
        if let Some(deadline) = &manifest.targets.deadline {
            builder.raw("deadline", deadline.as_str());
        }
        builder.unknown(&manifest.targets.unknown);
        document
            .as_table_mut()
            .insert("targets", Item::Table(builder.table));
    }
    for (name, definitions) in [
        ("labels", &manifest.labels),
        ("statuses", &manifest.statuses),
        ("keywords", &manifest.keywords),
    ] {
        if definitions.is_empty() {
            continue;
        }
        let mut tables = ArrayOfTables::new();
        definitions_table(&mut tables, &mut position, definitions);
        document
            .as_table_mut()
            .insert(name, Item::ArrayOfTables(tables));
    }
    if !manifest.binder.is_empty() {
        let mut tables = ArrayOfTables::new();
        for node in &manifest.binder {
            let mut builder = TableBuilder::new(&mut position);
            let title = match &node.content {
                NodeContent::Scene => scene_titles
                    .get(&node.id)
                    .or_else(|| fallback.get(&node.id)),
                NodeContent::Folder(attributes) | NodeContent::File(attributes) => {
                    Some(&attributes.title)
                }
            };
            builder.raw_with_comment(
                "id",
                &basic_string(node.id.as_str()),
                title.map(String::as_str),
            );
            builder.string("kind", node.kind().name());
            builder.string(
                "parent",
                &match &node.parent {
                    Parent::Section(section) => section.name().to_owned(),
                    Parent::Folder(id) => id.to_string(),
                },
            );
            if let NodeContent::Folder(attributes) | NodeContent::File(attributes) = &node.content {
                add_attributes(&mut builder, attributes);
            }
            builder.unknown(&node.unknown);
            tables.push(builder.table);
        }
        document
            .as_table_mut()
            .insert("binder", Item::ArrayOfTables(tables));
    }
    document.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = "format_version = \"0.1\"\nid = \"01KAV9FT004TFF59TDWH9EDD1R\"\ntitle = \"The Salt Road\"\nsubtitle = \"A novel\"\nauthors = [\"Mara Voss\"]\nlanguage = \"en-GB\"\ncreated = 2026-11-24T08:00:00Z\n\n[targets]\nwords = 90000\ndeadline = 2027-06-01\n\n[[labels]]\nkey = \"pov-mara\"\nname = \"Mara\"\ncolor = \"#2a6f97\"\n\n[[binder]]\nid = \"01KAW1GVC01HEAD8X4A1JH69RE\" # Part one\nkind = \"folder\"\nparent = \"manuscript\"\ntitle = \"Part one\"\n";

    fn parse(text: &str) -> ParsedManifest {
        parse_manifest(Path::new("darlings.toml"), text).expect("valid manifest")
    }

    #[test]
    fn reads_and_writes_the_same_bytes() {
        let parsed = parse(MANIFEST);
        assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
        let text = render_manifest(&parsed.manifest, &BTreeMap::new(), &parsed.title_comments);
        assert_eq!(text, MANIFEST);
    }

    #[test]
    fn syntax_error_has_line_and_column() {
        let error =
            parse_manifest(Path::new("darlings.toml"), "format_version = \n").expect_err("bad");
        match error {
            Error::ManifestSyntax { line, column, .. } => assert_eq!((line, column), (1, 18)),
            other => panic!("unexpected error: {other}"),
        }
    }

    #[test]
    fn missing_title_is_fatal() {
        let text = "format_version = \"0.1\"\nid = \"01KAV9FT004TFF59TDWH9EDD1R\"\n";
        let error = parse_manifest(Path::new("darlings.toml"), text).expect_err("no title");
        assert_eq!(error.code(), Some("manifest-invalid"));
    }

    #[test]
    fn title_comments_do_not_change_the_data() {
        let changed = MANIFEST.replace("# Part one", "# Another title");
        assert_eq!(parse(MANIFEST).manifest, parse(&changed).manifest);
    }

    #[test]
    fn a_title_with_a_control_character_gets_a_clean_comment() {
        assert_eq!(comment_text("a\tb\nc"), "a b c");
    }

    #[test]
    fn unknown_keys_survive() {
        let text = MANIFEST.replace(
            "language = \"en-GB\"\n",
            "language = \"en-GB\"\nfuture = { a = 1, b = [\"x\"] }\n",
        );
        let parsed = parse(&text);
        assert_eq!(parsed.manifest.unknown.len(), 1);
        let out = render_manifest(&parsed.manifest, &BTreeMap::new(), &parsed.title_comments);
        assert!(
            out.contains("future = { \"a\" = 1, \"b\" = [\"x\"] }"),
            "{out}"
        );
    }
}
