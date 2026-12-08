# Darlings project format

Version 0.1 (draft)

This document defines how a Darlings project is stored on disk. A program that follows this document can read and write any Darlings project.

The specification is licensed under [MIT](../LICENSE-MIT) or [Apache-2.0](../LICENSE-APACHE), at your choice.

## Contents

1. [Scope and conventions](#1-scope-and-conventions)
2. [Folder layout](#2-folder-layout)
3. [The manifest](#3-the-manifest)
4. [The binder](#4-the-binder)
5. [Scene files](#5-scene-files)
6. [Markdown in scenes](#6-markdown-in-scenes)
7. [Notes and synopsis](#7-notes-and-synopsis)
8. [Comments and suggested changes](#8-comments-and-suggested-changes)
9. [Research](#9-research)
10. [The graveyard](#10-the-graveyard)
11. [File names](#11-file-names)
12. [The .darlings folder](#12-the-darlings-folder)
13. [Sync safety](#13-sync-safety)
14. [Versioning and migration](#14-versioning-and-migration)
15. [Validation](#15-validation)

Appendix A is the mapping from Scrivener 3 to Darlings. Appendix B is a complete example project.

## 1. Scope and conventions

### 1.1 Scope

This document defines the files and folders of a project and the content of each file. It also defines the rules that keep a project safe when a sync service copies it. It does not define the user interface, the search index or the compile presets.

### 1.2 Requirement words

The words MUST, MUST NOT, SHOULD, SHOULD NOT and MAY in capital letters are used as RFC 2119 and RFC 8174 define them.

### 1.3 Terms

The glossary in the contributing guide defines these terms: project, manifest, binder, scene, folder, draft, snapshot, compile, preset, graveyard and research.

These additional terms are used in this document:

| Term | Meaning |
|---|---|
| consumer | A program that reads a project. |
| producer | A program that creates or changes a file of a project. A program can be a consumer and a producer. |
| node | One entry of the binder: a scene, a folder or a research file. |
| section | One of the two top-level parts of the binder: `manuscript` and `research`. |
| record | A file in the graveyard. It holds one cut node or one cut passage. |
| ULID | A 26-character identifier, as the [ULID specification](https://github.com/ulid/spec) defines. |
| conflict copy | A file that a sync service made because two devices changed the same file. |

### 1.4 Data types

- A ULID is written in uppercase Crockford base32. It matches the expression `[0-7][0-9A-HJKMNP-TV-Z]{25}`. A consumer MUST accept lowercase letters and MUST write uppercase letters.
- A key is a short identifier for a label, a status or a keyword. It matches the expression `[a-z0-9][a-z0-9-]{0,31}`.
- A timestamp is an [RFC 3339](https://www.rfc-editor.org/rfc/rfc3339) date and time in UTC, with the letter `Z`, for example `2026-12-07T10:15:00Z`.
- A color is a string of the form `#rrggbb`, in lowercase hexadecimal digits.

### 1.5 Text files

Every text file in a project MUST be encoded as UTF-8. A producer MUST NOT write a byte order mark. A consumer MUST accept and ignore a byte order mark.

A producer MUST end each line with a line feed (U+000A). A consumer MUST accept a carriage return and a line feed (CRLF) as a line end.

A producer MUST end each text file with one line feed.

### 1.6 Unknown data

A project can contain data that this version does not define. A consumer MUST NOT delete or change this data. A producer MUST write it back unchanged. This rule applies to:

- unknown keys in the manifest and in front matter,
- unknown attributes in comment markup,
- unknown files and folders in the project folder.

This rule lets a program of an older version edit a project that a newer version made, without data loss.

## 2. Folder layout

A project is a folder. The name of the folder is not part of the format.

```
the-salt-road/
  darlings.toml
  manuscript/
  research/
  graveyard/
  notes/
  .darlings/
```

| Path | Content |
|---|---|
| `darlings.toml` | The manifest. A project exists if and only if this file exists. |
| `manuscript/` | The scene files of the manuscript section. See section 5. |
| `research/` | The scene files and the attachments of the research section. See section 9. |
| `graveyard/` | The records of cut nodes and cut passages. See section 10. |
| `notes/` | One notes file for each binder node that has notes, and one for the project. See section 7. |
| `.darlings/` | Data that can be rebuilt, and the history. See section 12. |

Each of `manuscript/`, `research/`, `graveyard/` and `notes/` is flat. It holds files and no folders. The binder tree is not a tree of folders on disk (see ADR 0013).

A producer SHOULD create the four folders when it creates a project. A consumer MUST treat a missing folder as an empty folder.

A consumer MUST ignore other entries in the project folder, for example a `README.md` file or a `.git` folder of the user. A producer MUST NOT change them.

A complete example tree of a small novel is in Appendix B.

## 3. The manifest

The manifest is the file `darlings.toml` in the root of the project. It is a [TOML 1.0](https://toml.io/en/v1.0.0) file.

The manifest holds the project metadata, the definitions of labels, statuses and keywords, the project targets and the binder. It does not hold text.

### 3.1 Top-level keys

| Key | Type | Required | Default | Meaning |
|---|---|---|---|---|
| `format_version` | string | yes | none | The version of this format, as `MAJOR.MINOR`. For this document, the value is `"0.1"`. See section 14. |
| `id` | string | yes | none | The ID of the project, as a ULID. A producer creates it once. It never changes. |
| `title` | string | yes | none | The title of the work. |
| `subtitle` | string | no | `""` | The subtitle of the work. |
| `authors` | array of strings | no | `[]` | The names of the authors, in the order that compile prints them. |
| `language` | string | no | `"en"` | The main language of the text, as a [BCP 47](https://www.rfc-editor.org/info/bcp47) tag. |
| `created` | datetime | no | none | The time when the project was created. A TOML offset date-time. |

A producer MUST write a new `id` when it makes a copy of a project. Two different projects MUST NOT have the same `id`.

### 3.2 Project targets

The `[targets]` table holds the targets of the whole project.

| Key | Type | Required | Default | Meaning |
|---|---|---|---|---|
| `words` | integer | no | none | The number of words that the manuscript must have. The value is 0 or more. |
| `session_words` | integer | no | none | The number of words to write in one session. The value is 0 or more. |
| `deadline` | date | no | none | The date when the manuscript must be complete. A TOML local date. |

If a key is not present, the project has no such target.

### 3.3 Labels, statuses and keywords

A label, a status and a keyword are values that a node can have. The manifest defines the allowed values. A node refers to a value by its key and not by its name. A user can rename a value without a change to any scene file.

Each definition is a table in an array of tables. The order of the tables is the order in which the app shows them.

`[[labels]]`

| Key | Type | Required | Default | Meaning |
|---|---|---|---|---|
| `key` | string | yes | none | The key of the label. It is unique among the labels. |
| `name` | string | yes | none | The name that the user sees. |
| `color` | string | no | none | A color. |

`[[statuses]]`

| Key | Type | Required | Default | Meaning |
|---|---|---|---|---|
| `key` | string | yes | none | The key of the status. It is unique among the statuses. |
| `name` | string | yes | none | The name that the user sees. |

`[[keywords]]`

| Key | Type | Required | Default | Meaning |
|---|---|---|---|---|
| `key` | string | yes | none | The key of the keyword. It is unique among the keywords. |
| `name` | string | yes | none | The name that the user sees. |
| `color` | string | no | none | A color. |

A node can have one label, one status and any number of keywords.

A scene file can refer to a key that the manifest does not define. This can occur when a sync service delivers the scene file before the manifest. A consumer MUST NOT treat this as an error. It MUST show the node without that value, and it MUST keep the key in the scene file.

### 3.4 The binder

The binder is the array of tables `[[binder]]`. Section 4 defines it.

### 3.5 Key order

A producer MUST write the keys in this order: the top-level keys, `[targets]`, `[[labels]]`, `[[statuses]]`, `[[keywords]]`, then `[[binder]]`. This order keeps the differences between two versions of the manifest small.

A consumer MUST accept any order that TOML allows.

A producer MUST write every string value as a TOML basic string, with double quotes and with the escapes that TOML defines. A producer MUST omit a key that has the default value. A producer MUST write unknown keys after the known keys of the same table, in their original order.

## 4. The binder

The binder is the ordered tree of folders and scenes. The manifest stores it as a flat list of nodes. Each node names its parent. The position of a node in the list gives its order among its siblings.

```toml
[[binder]]
id = "01KAW1GVC01HEAD8X4A1JH69RE" # Part one
kind = "folder"
parent = "manuscript"
title = "Part one"

[[binder]]
id = "01KAZSP28027H6P3AMKDQG6STT" # Arrival
kind = "scene"
parent = "01KAW1GVC01HEAD8X4A1JH69RE"
```

The text after `#` on the line of an `id` key is a title comment. Section 4.6 defines it.

### 4.1 Keys of a node

| Key | Type | Required | Default | Meaning |
|---|---|---|---|---|
| `id` | string | yes | none | The ID of the node, as a ULID. It never changes. |
| `kind` | string | yes | none | `"scene"`, `"folder"` or `"file"`. |
| `parent` | string | yes | none | The ID of the parent folder, or `"manuscript"`, or `"research"`. |

A node of the kind `folder` or `file` has no scene file, and so it has no front matter. It MUST have this key:

| Key | Type | Required | Default | Meaning |
|---|---|---|---|---|
| `title` | string | yes | none | The title of the node. |

A node of the kind `folder` or `file` MAY have the keys `synopsis`, `label`, `status`, `keywords`, `include` and `target_words`. These keys mean the same as in a scene file, and they have the same defaults (see section 5.2).

A node of the kind `scene` has no other key that this version defines. Its title and its metadata are in its scene file.

### 4.2 Parents and sections

- The value `"manuscript"` and the value `"research"` name the two sections. A node with one of these parents is at the top level of that section.
- The section of a node is the section that you reach when you follow the `parent` keys.
- A node of the kind `file` MUST be in the `research` section.
- The parent of a node MUST be a node of the kind `folder`, or a section name. A scene and a file cannot have children.
- A chain of parents MUST NOT contain a loop.

### 4.3 Order

The order of the siblings is the order of their tables in the manifest, from the first to the last. Two nodes that have different parents have no order relation.

A producer that moves a node changes the `parent` key of the node. If the node moves to a different position among its siblings, the producer also moves the table of the node in the list. The producer does not change any other node.

### 4.4 Where the file of a node is

A node of the kind `scene` is a file in the folder of its section. The name of the file contains the ID of the node (see section 11.1). A consumer finds the file from the ID and the folder contents. It does not read the files to find them.

A node of the kind `file` is an attachment in `research/`. A node of the kind `folder` has no file.

If a consumer cannot find the file in the folder of its section, it MUST look in the two other folders of `manuscript/`, `research/` and `graveyard/`. If it finds the file there, an operation stopped early or a sync service did not finish. The consumer MUST use that file. The producer SHOULD repair the position of the file (see section 10.4).

### 4.5 Rules for a valid binder

- The `id` of each node is unique in the manifest. It is also not the ID of a record in the graveyard.
- Each `parent` refers to a node of the kind `folder`, or is a section name.
- The binder has no loops.
- Each node of the kind `scene` and `file` has a file that is found by the rules of section 4.4.

If a rule is broken, the consumer MUST report the problem to the user. It MUST NOT remove the node and it MUST NOT remove the file. For a dangling `parent`, the consumer shows the node at the top level of the `manuscript` section until the user moves it.

A scene file that has no node in the binder is an unlisted scene. A consumer MUST show unlisted scenes to the user and offer to add each of them to the binder. It MUST NOT delete them. This case occurs when a sync service delivers a scene file before it delivers the manifest.

### 4.6 Title comments

A person who has no Darlings application must be able to read the structure of the book. The binder has the order and the tree, but the key `id` of a scene is a ULID. So a producer MUST write the title of each node as a TOML comment at the end of the line of its `id` key.

```toml
[[binder]]
id = "01KAZSP28027H6P3AMKDQG6STT" # Arrival
kind = "scene"
parent = "01KAWSHWR0H4QX4FR84G98PBSK"
```

Rules:

- The title of a node of the kind `scene` is the `title` in its scene file. The title of a node of the kind `folder` or `file` is its `title` key.
- The comment is one space, `#`, one space and the title. TOML does not allow control characters in a comment. A producer replaces each control character (U+0000 to U+001F and U+007F) in the title with a space. It does not cut the title.
- A consumer MUST ignore comments. It MUST NOT take a title from a comment. The only source of the title of a scene is its front matter (section 5.2). The only source of the title of a folder or a file is its `title` key.
- A producer writes the comments again each time that it writes the manifest. It writes the current titles.
- If a producer cannot read the title of a scene, it keeps the old comment of that node. An example is a scene file that is not downloaded (section 13.6).
- A comment can differ from the title after a rename on another device. This is not an error. The next write of the manifest corrects it.
- The merge of the manifest (section 13.5) ignores differences in comments.

The reasons for this design are in ADR 0027.

## 5. Scene files

A scene is one Markdown file with YAML front matter. It is in `manuscript/` or in `research/`. The binder gives the section of the scene (see section 4.4).

### 5.1 Structure

A scene file has two parts:

1. The front matter. It starts on the first line with a line that has only `---`. It ends with the next line that has only `---`.
2. The body. It is the Markdown text after the front matter (see section 6).

```markdown
---
id: "01KAZSP28027H6P3AMKDQG6STT"
title: "Arrival"
synopsis: "Mara reaches the salt town at dusk."
label: "pov-mara"
status: "draft"
keywords: ["sea", "salt"]
include: true
target_words: 1800
---
The coach stopped at the edge of the town, where the road turned to sand.
```

A file without front matter is not a scene file. A consumer MUST treat it as an unlisted file (see section 11.5). It MUST NOT change it.

### 5.2 Front matter keys

| Key | Type | Required | Default | Meaning |
|---|---|---|---|---|
| `id` | string | yes | none | The ID of the scene, as a ULID. It never changes. |
| `title` | string | yes | none | The title of the scene. It can be an empty string. |
| `synopsis` | string | no | `""` | A short summary in plain text. See section 7.1. |
| `label` | string | no | none | The key of a label that the manifest defines. |
| `status` | string | no | none | The key of a status that the manifest defines. |
| `keywords` | array of strings | no | `[]` | The keys of keywords that the manifest defines. |
| `include` | boolean | no | `true` | If `false`, compile leaves out the scene. It has no effect in the research section. |
| `target_words` | integer | no | none | The number of words that the scene must have. The value is 0 or more. |
| `created` | string | no | none | The time when the scene was created, as a timestamp. |
| `custom` | mapping | no | `{}` | Metadata of the user. Each key is a string. Each value is a string, a number or a boolean. |

The `title` of a scene is the only source of its title. The name of the file contains a copy of the title in a short form (see section 11.2). The manifest has a second copy as a comment (see section 4.6). If a copy differs from `title`, the consumer uses `title`.

A scene in the graveyard has one more key, `cut`. See section 10.

### 5.3 Writing the front matter

The front matter is YAML. A producer MUST write only this subset of YAML 1.2:

- One key and one value on each line. A value is a double-quoted string, an integer, `true` or `false`.
- The value of `keywords` is a list in flow style, for example `["sea", "salt"]`.
- The value of `custom` is a block mapping with one level and two spaces of indent.
- A string value that has a line feed uses the escape `\n` in a double-quoted string.

A producer MUST write the keys in the order of the table in section 5.2. It MUST write double quotes around every string value. This rule prevents the YAML 1.1 types that surprise users: for example, the unquoted word `no` is a boolean in YAML 1.1.

A producer MUST omit a key that has the default value. A producer MUST write unknown keys after the known keys, in their original order.

A consumer MUST accept all YAML 1.2 that uses the core schema. A consumer MUST NOT apply the YAML 1.1 type rules.

### 5.4 Rules for a valid scene file

- `id` is a ULID. It is the same as the ID in the file name (see section 11.1).
- `title` is present and is a string.
- A key that this version defines has the type that section 5.2 gives.

If `id` in the front matter differs from the ID in the file name, the consumer MUST use the ID in the front matter. It MUST report the problem to the user.

## 6. Markdown in scenes

The body of a scene, and a notes file, use [CommonMark 0.31](https://spec.commonmark.org/0.31.2/) with the extensions in this section. A consumer MUST NOT accept other extensions as part of the format. A tool can show other syntax as plain text.

### 6.1 Extensions

| Extension | Syntax | Reason |
|---|---|---|
| Footnotes | Pandoc footnotes: `[^1]` in the text, and `[^1]: Text of the note.` at the end of the file | Word has footnotes. Pandoc reads and writes this syntax, so the .docx and EPUB output keeps the footnotes. |
| Pipe tables | Pandoc and GitHub pipe tables | Nonfiction books and theses have tables. Many tools read this syntax. |
| Strikethrough | `~~text~~` | Word has strikethrough. Pandoc and many editors read this syntax. |
| Comments and changes | CriticMarkup with attributes. See section 8. | Comments and suggested changes need to be in the text. This is the format that the stack decision chose. |

No other extension is part of version 0.1. In particular, there is no syntax for underline, small capitals, color, font or alignment. The reason is that the format keeps the text and its structure. A compile preset sets the appearance.

### 6.2 Rules for the writer of the file

- A producer MUST write each paragraph on one line. It MUST NOT wrap lines. This rule keeps the differences between two versions small and makes a merge work by paragraph.
- A producer MUST separate blocks with one empty line.
- A producer MUST write a forced line break as a backslash at the end of a line.
- A producer MUST write a break between two parts of a scene as a thematic break with the text `* * *`.
- A producer MUST write headings in the ATX style (`#`, `##`, and so on).
- A producer MUST write emphasis with single asterisks (`*text*`) and strong emphasis with double asterisks (`**text**`).
- A producer MUST NOT change the characters of the text of the user. It does not replace straight quotes with curved quotes, and it does not normalize Unicode in the text.
- The body does not repeat the title of the scene as a heading. Compile adds headings.

A consumer MUST accept every valid CommonMark form of these constructs.

### 6.3 Footnotes

A footnote label is a string of letters and digits. It is unique in one file. A producer SHOULD keep the label of an existing footnote when the user adds or removes another footnote. This rule prevents changes in lines that did not change.

The text of a footnote is one paragraph on the same line as its label. Version 0.1 has no footnote with more than one paragraph.

### 6.4 Links and images

A link to a node of the project uses the scheme `darlings:` and the ID of the node: `[the inn](darlings:01KB0HQ3M0HM8HEE7QV4YSR5S4)`. A link MUST NOT contain the name of a file. The reason is that a rename must not break links.

An image in a scene uses the same scheme and refers to a node of the kind `file`: `![The coast](darlings:01KB49WAG0CP69BSGAYP9VT16F)`.

A link to an ID that does not exist is a broken link. The consumer MUST show the link text and MUST NOT delete the link.

### 6.5 Constructs that are not part of the format

Raw HTML can occur in a file that another tool wrote. A consumer MUST NOT delete it. An app that cannot edit it MAY show it as a locked block or show a warning. Compile ignores raw HTML.

## 7. Notes and synopsis

### 7.1 Synopsis

The synopsis is a short summary of a node, in plain text. It has no Markdown syntax. It SHOULD have 500 characters or fewer.

For a scene, the synopsis is the key `synopsis` in the front matter. For a folder and for a research file, it is the key `synopsis` of the node in the manifest.

### 7.2 Notes

The notes of a node are the working notes of the author about the node. Compile never includes them. Any node in the binder can have notes: a scene, a folder or a research file.

The notes of a node are in the file `notes/<ID>.md`, where `<ID>` is the ID of the node. Examples:

- `notes/01KAZSP28027H6P3AMKDQG6STT.md` has the notes of a scene.
- `notes/01KAWSHWR0H4QX4FR84G98PBSK.md` has the notes of a folder.

The notes of the project belong to no node. They are in the file `notes/project.md`.

Rules:

- A notes file uses Markdown as section 6 defines it. It has no front matter.
- A node or a project has no notes if it has no notes file. A consumer MUST NOT treat a missing notes file as an error.
- A notes file stays in `notes/` when its node moves to another section, and when its node goes to the graveyard. A node that is restored finds its notes again from its ID.
- A notes file has the node ID in its name, and nothing else. A rename of a node does not change a notes file.
- A notes file that has no node in the binder and no record in the graveyard is an orphan. A consumer MUST report it. It MUST NOT delete it. The file `project.md` is never an orphan.

The reasons for this design, and the alternatives, are in ADR 0016.

## 8. Comments and suggested changes

Comments and suggested changes are in the text of a scene and in a notes file. They use a subset of [CriticMarkup](https://github.com/CriticMarkup/CriticMarkup-toolkit), with one extension that adds the author and the time.

### 8.1 Elements

| Element | Syntax | Meaning |
|---|---|---|
| Addition | `{++` text `++}` | Text that someone suggests to add. |
| Deletion | `{--` text `--}` | Text that someone suggests to delete. |
| Substitution | `{~~` old `~>` new `~~}` | Text that someone suggests to replace. |
| Comment | `{>>` text `<<}` | A comment. |
| Highlight | `{==` text `==}` | A range of text. It is always followed at once by a comment. The comment is about the range. |

A comment that is not after a highlight is about the point where it stands.

### 8.2 Attributes

Each of the five elements can have an attribute list. The list is the first part of the content of the element. It is in braces. For a substitution, it is at the start of the old text. For a highlight, it is at the start of the highlighted text.

```markdown
The coach stopped{>>{author="Mara Voss" date="2026-12-01T09:30:00Z"}Which coach? Name it.<<} at the edge of the town.
```

```markdown
She walked {--very--}{++slowly++} to the door.
She walked {~~{author="Jonas Reed" date="2026-12-02T14:05:00Z"}slowly~>with care~~} to the door.
```

```markdown
{=={author="Mara Voss"}The lamp==}{>>{author="Mara Voss"}Is it lit at noon?<<}
```

An attribute list has this form:

```
attribute-list = "{" [ attribute *( " " attribute ) ] "}"
attribute      = name "=" %x22 value %x22
```

| Attribute | Value | Meaning |
|---|---|---|
| `author` | text | The name of the person who made the comment or the change. |
| `date` | timestamp | The time when the person made it. |
| `id` | text | A name for the element, so that another element can refer to it. |
| `parent` | text | The `id` of the comment that this comment answers. The comment is a reply. |
| `resolved` | `"true"` | The thread of this comment is resolved. |

A thread is a comment with no `parent`, and the replies that name it. A Word comment with replies and a resolved Word comment map to a thread. The next example has a thread of two comments that is resolved:

```markdown
The coach stopped{>>{id="c1" author="Mara Voss" date="2026-12-01T09:30:00Z" resolved="true"}Which coach? Name it.<<}{>>{parent="c1" author="Jonas Reed" date="2026-12-01T11:00:00Z"}The mail coach from Dunmere.<<} at the edge of the town.
```

Rules:

- A value uses double quotes. In a value, a double quote is written `\"` and a backslash is written `\\`. A value has no line feed.
- A producer SHOULD write `author` and `date` if it knows them. A producer MUST NOT write an attribute for which it has no value. A comment from an import of Scrivener has no author and no date.
- The value of `id` has 1 to 64 characters. It is unique in the file. A producer MUST write `id` on each comment that another comment names in `parent`.
- Only a comment has `parent`. A producer SHOULD write a reply directly after the last comment of its thread. A consumer MUST find the parent by its `id` in any place in the same file. If the parent does not exist, or the parents make a loop, the consumer shows the comment as the first comment of a thread. It keeps the attribute.
- A producer writes `resolved="true"` on the first comment of a thread, and on no other element. A producer does not write the attribute for a thread that is open. A consumer MAY hide or fold a resolved thread. It MUST NOT remove it.
- A consumer MUST accept an attribute that it does not know, and a producer MUST write it back unchanged (see section 1.6).
- Some content starts with the character `{` but is not an attribute list. If the content of any of the five elements starts with `{`, the producer MUST write an empty attribute list `{}` before it. The consumer reads `{}` as an empty list, and the rest is the content. Example: `{>>{}{author="x"} is the text of this comment.<<}`.
- If a consumer cannot parse an attribute list, it MUST treat the whole list as text.

The extension is part of the format for these reasons. A Word comment and a Word tracked change have an author and a time. A Word comment can have replies and can be resolved. The import of a .docx file must keep all of them.

### 8.3 Rules for the content

- The content of an element has no empty line. A comment or a change that crosses a paragraph is written as one element for each paragraph.
- The content can have inline Markdown. It can not have another element.
- The content of a comment does not have the text `<<}`. A producer MUST NOT write it.

### 8.4 Literal braces

Text of the user can have the characters `{++`, `{--`, `{~~`, `{>>` or `{==`. A producer MUST write a backslash before the brace (`\{++`). A consumer MUST read `\{` as a literal brace.

### 8.5 Accept and reject

To accept a change is to remove the markup and keep the new text:

| Element | Result of accept | Result of reject |
|---|---|---|
| Addition | The text | Nothing |
| Deletion | Nothing | The text |
| Substitution | The new text | The old text |

To resolve a thread is to write `resolved="true"` on its first comment. The text does not change.

To delete a comment is to remove it, and to remove all its replies. If a highlight is before the comment, the producer keeps the text of the highlight and removes the markers.

## 9. Research

The research section holds material that is not part of the manuscript: notes on places and people, source texts, maps, images and other files. Compile never includes it.

The files of the research section are in `research/`. There are two kinds:

- A scene file. It has the same format as a scene in the manuscript (section 5). Its binder node has the kind `scene`.
- An attachment. It is a file in any format, for example a PDF file or an image. Its binder node has the kind `file`.

An attachment has no front matter. The manifest holds its title and its metadata (see section 4.1). The name of an attachment follows section 11.1. The extension of an attachment MUST NOT be `md`.

A producer MUST NOT change the bytes of an attachment.

The key `include` has no effect in the research section.

## 10. The graveyard

The graveyard holds the material that the user cut. A producer MUST NOT delete a record automatically. A record is deleted only when the user chooses to delete it for good. The history of the project keeps the content (see section 12).

### 10.1 Records

A record is a file in `graveyard/`. Its name follows section 11.1 and ends with `.md`. A record has front matter and a body.

A record has the front matter keys of its kind, and two more keys. A producer writes them after the other keys, in the order `kind`, `cut`.

| Key | Type | Required | Meaning |
|---|---|---|---|
| `kind` | string | yes | `"scene"`, `"folder"`, `"file"` or `"passage"`. |
| `cut` | mapping | yes | Where and when the node or the passage was cut. See section 10.2. |

The kinds are:

| Kind | Body | Front matter |
|---|---|---|
| `scene` | The text of the scene. | The keys of a scene (section 5.2), `kind` and `cut`. |
| `folder` | Empty. | `id`, `title` and the optional keys of a folder node, `kind` and `cut`. |
| `file` | Empty. The attachment is a second file in `graveyard/` with the same name and its own extension. | `id`, `title` and the optional keys of a file node, `kind` and `cut`. |
| `passage` | The text that was cut. | `id`, `title`, `kind` and `cut`. The `id` is the ID of the passage. It is new. |

The `title` of a passage is the first words of the text, or a title that the user gave.

A cut scene keeps the same ID and the same front matter as before. Its links and its notes still work.

### 10.2 The cut mapping

For a record of the kind `scene`, `folder` or `file`:

| Key | Type | Required | Meaning |
|---|---|---|---|
| `at` | string | yes | The time of the cut, as a timestamp. |
| `section` | string | yes | `"manuscript"` or `"research"`. |
| `from` | string | yes | The `parent` of the node at the time of the cut: an ID or a section name. |
| `after` | string | no | The ID of the sibling that was before the node. If the node was the first child, the key is not present. |

For a record of the kind `passage`:

| Key | Type | Required | Meaning |
|---|---|---|---|
| `at` | string | yes | The time of the cut, as a timestamp. |
| `scene` | string | yes | The ID of the scene that the text came from. |
| `before_text` | string | no | Up to 80 characters of text that were before the passage, in the same paragraph. |
| `after_text` | string | no | Up to 80 characters of text that were after the passage, in the same paragraph. |

The values in `before_text` and `after_text` help a person or a tool find the place again after the scene changed. A tool MUST NOT use them to change a scene without a request from the user.

### 10.3 Cut a node

To cut a scene, a folder or a file, a producer does these steps in this order:

1. Write the `kind` key and the `cut` mapping. For a scene, change the front matter of the scene file. For a folder or a file, make the record `graveyard/<name>.md` from the keys of the manifest entry.
2. Move the scene file or the attachment to `graveyard/`. A move is an atomic rename.
3. Remove the node from the manifest.

If the node is a folder, the producer cuts each node below it in the same operation. Each descendant has its own record. Its `cut.from` is the ID of the parent. The producer cuts the children before the folder, from the last to the first.

### 10.4 Restore a node

To restore a record of the kind `scene`, `folder` or `file`, a producer does these steps in this order:

1. Find the new parent. If `cut.from` is the ID of a folder in the binder, use it. If it is a section name, use that section. If it is the ID of a record in the graveyard, restore that record first, then use it. If `cut.from` is the ID of nothing, use the `cut.section` at the top level.
2. Find the position. If `cut.after` is not present, put the node before all other children of the new parent. If `cut.after` is present and that node is a child of the new parent, put the node after it. If not, put the node at the end of the children.
3. Move the file back to the folder of its section.
4. Add the node to the manifest.
5. Remove `kind` and `cut` from the front matter.

An operation that is interrupted leaves one of these states. A consumer MUST handle each of them:

| State | What the consumer does |
|---|---|
| The node is in the binder and its file is in `graveyard/`. | Use the file. Offer to finish the restore or to finish the cut. |
| The node is not in the binder and its file is in the folder of its section. | Show it as an unlisted scene (section 4.5). |

### 10.5 Cut a passage

To cut a passage, a producer makes a record of the kind `passage` with a new ID. It does this before it removes the text from the scene. The user can then restore the text. To restore a passage is to copy its text into a scene. The format does not say where. The record stays in the graveyard until the user deletes it.

## 11. File names

### 11.1 The form of a name

The file of a scene, a record or an attachment has this name:

```
<slug>-<ULID>.<extension>
```

- The slug is a short form of the title (see section 11.2).
- The ULID is the ID of the node, in uppercase letters.
- The extension is `md` for a scene file and for a record. For an attachment, it is the extension of the original file, in lowercase letters. It has 16 characters or fewer, and only the letters `a` to `z` and the digits `0` to `9`. If the original file has no valid extension, it is `bin`.

A notes file is named `<ULID>.md` and has no slug. The notes file of the project is named `project.md`.

A consumer finds the ID of a file from its name. It uses the last 26 characters before the final `.`. They must be a valid ULID, and the character before them must be `-`. A consumer MUST match the ID without regard to case.

The name carries the ID so that a consumer can find the file of a node from the folder contents. It does not need to open any file for this.

### 11.2 The slug

A producer makes the slug from the title with these steps:

1. Convert the title to Unicode normalization form NFC.
2. Convert it to lowercase with the default Unicode case mapping.
3. Replace each run of characters that are not a letter (category L), a mark (M) or a number (N) with one hyphen.
4. Remove hyphens from the start and from the end.
5. Cut the result to 64 bytes in UTF-8. Cut only at the end of a character. Then remove hyphens from the end.
6. If the result is empty, use `untitled`.

The slug is only a hint for a person who looks at the folder. A consumer MUST NOT use it to find a node or to find the title.

### 11.3 Rules for all names

A name that a producer writes MUST follow these rules:

- The name is in Unicode normalization form NFC. A consumer MUST convert the names that it reads to NFC before it compares them. Some file systems return a name in a different form.
- The name has at most 255 bytes in UTF-8.
- The name has none of these characters: `<` `>` `:` `"` `/` `\` `|` `?` `*`, and the control characters U+0000 to U+001F and U+007F.
- The name does not end with a space or a dot.
- The part of the name before the first dot is not one of these words, in any mix of uppercase and lowercase letters: `CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, `LPT1` to `LPT9`. Windows also reserves `COM` and `LPT` with the superscript digits 1, 2 and 3. The name MUST NOT have them.

A name of the form in section 11.1 cannot break these rules. The rules exist for other names that a producer writes.

### 11.4 Names that differ only in case

Some file systems, for example the default ones on Windows and macOS, treat two names as the same name if they differ only in case. Each name has a different ULID, so two nodes never have names that collide. Before a producer writes a file, it MUST compare the NFC and lowercase form of the new name with the names in the folder. If the form is the same as the form of another name, the producer MUST NOT write the file. This rule is a protection against a name that another tool made.

### 11.5 Unlisted files

An unlisted file is a file in `manuscript/`, `research/` or `graveyard/`. Its name does not follow section 11.1, or its ULID is not the ID of a node. A consumer MUST show unlisted files to the user. It MUST NOT delete them. A file that looks like a scene file, with valid front matter, can be added to the binder. If its `id` is already the ID of another node, the consumer gives it a new ID before it adds it.

Files that match a name pattern in section 13.3 are conflict copies. They are not unlisted files.

### 11.6 Length of a path

The path of a file from the project folder, for example `manuscript/arrival-01KAZSP28027H6P3AMKDQG6STT.md`, MUST have 128 or fewer UTF-16 code units. The longest folder name is `manuscript/` with 11 characters. The longest slug is 64 bytes. So the rule is met for every name of the form in section 11.1 with an extension of 16 characters or fewer.

The reason is that Windows limits a path to 260 characters unless the user changes a setting. A project in OneDrive or in the Documents folder often has a long path before the name of the project folder starts. An example is `C:\Users\<name>\OneDrive - <organization>\Documents\Writing\Novels\`. The limit leaves about 130 characters for this part. A producer SHOULD warn the user if the path of the project folder has more than 130 characters.

A consumer MUST be able to read files whose path is longer. On Windows, it uses the extended-length path prefix.

### 11.7 Rename

To rename a scene, a producer does these steps in this order:

1. Write the new `title` in the front matter. Use an atomic write (section 13.1).
2. Rename the file to the name that the new title gives. Use one rename operation of the file system.

The producer changes nothing else. The binder, the notes file and the links use IDs, so they stay the same. If the producer stops after step 1, the file has the new title and the old slug. This state is valid.

If two devices rename the same scene at the same time, the project can have two files with the same ID. Section 13.3 handles this case.

A producer MUST NOT rename a file to change only the case of its slug.

## 12. The .darlings folder

The `.darlings/` folder holds data that a program makes for its own use, and the history of the project. It holds no text that a person must have to read the project.

### 12.1 Contents

| Path | Content | Can be rebuilt |
|---|---|---|
| `.darlings/.gitignore` | One line with `*`. It hides the folder from a Git repository of the user. | Yes |
| `.darlings/cache/<device-id>/` | The search index and other derived data of one device. The format is not part of this specification. | Yes |
| `.darlings/history/<device-id>.git/` | The private Git directory of one device. It holds the history that the device made. See section 12.3. | No |

A producer MUST NOT put another file in `.darlings/`, unless a later version of this specification defines it.

### 12.2 Rules

- A consumer MUST be able to open a project that has no `.darlings/` folder. A producer then makes the folder.
- If the user deletes `.darlings/cache/`, no text is lost. A producer rebuilds the cache.
- If the user deletes a folder in `.darlings/history/`, the text is not lost, but the history in that folder is lost. A producer SHOULD tell the user. If the user deletes the folder of the own device, the device starts a new history.
- A producer MUST NOT rely on the content of the cache. It checks the cache against the files, and it discards a cache that does not match.
- A device ID is a ULID. A device makes it once for each user account. It stores the ID only in the local configuration of the application, outside the project. The project has the ID only in the names `cache/<device-id>/` and `history/<device-id>.git/`. A project folder can be synced to many devices, and the devices must not share a cache or a Git directory.
- A device writes only inside its own `.darlings/cache/<device-id>/` folder and its own `.darlings/history/<device-id>.git/` folder. No file in `.darlings/` has two writers.
- The format has no lock file. A lock file does not work in a folder that a sync service copies (see section 13.7).

### 12.3 The history

The history of a device is a Git repository. It is in the Git directory `.darlings/history/<device-id>.git/`. Each snapshot is a Git commit. Each draft is a Git branch in that directory.

The history MUST NOT interfere with a Git repository of the user in the same folder. A producer MUST follow these rules:

1. The producer never reads or changes the `.git` folder, the `.gitignore` file or the `.gitattributes` file of the user, or the file `.git/info/exclude`.
2. The producer opens the Git directory by its path. It does not search for a repository from the current folder. It ignores the environment variables whose names start with `GIT_`.
3. The producer ignores the Git configuration of the user and of the system. It uses only the file `config` of the Git directory.
4. The producer runs no Git hook. It applies no filter, no line-ending conversion and no signing.
5. The producer makes each commit from a tree that it builds from the files on the disk. It does not use a working tree or an index. The Git directory has no `index` file. The producer never runs `git checkout`.
6. The file `.darlings/.gitignore` hides `.darlings/` from the repository of the user.

The tracked set of a snapshot is the file `darlings.toml` and all files in `manuscript/`, `research/`, `graveyard/` and `notes/`. It does not include temporary files (section 13.1) or conflict copies (section 13.3). It does not include any other file in the project folder.

Additional rules:

- A producer makes the first draft with the key `main`. A draft key follows the key type (section 1.4). It is the name of the branch in `refs/heads/`. The name that the user sees is in the file `config` of the Git directory, in the section `darlings-draft "<key>"`, key `name`.
- The name of the author and of the committer of a commit is the first author in the manifest, or `Darlings` if there is none. The e-mail is `history@darlings.invalid`. Each commit message ends with the line `Darlings-Device: <device-id>`.
- A producer makes a snapshot automatically at an interval that the application chooses. The user can also make a named snapshot. The first line of the message of a named snapshot is the name.
- To restore a file from a snapshot, a producer reads the content of the file from the Git object. It then writes the file with the atomic write of section 13.1. It does not copy the tree of the snapshot to the folder of the project.

### 12.4 History on many devices

A sync service copies `.darlings/history/` to every device. Each Git directory in it has one writer, the device that has its ID. So the sync service never has two versions of one file to merge. It never makes a conflict copy of a file of the history.

Rules:

- A device writes only to its own Git directory. It opens the Git directories of other devices as read-only. It MUST NOT change, repack, prune or delete a file in them. It MUST NOT run `git gc` there.
- A commit has parents only in the same Git directory. A commit never refers to an object of another directory.
- A device MUST accept that the Git directory of another device is not complete. A reference can point to a commit whose objects the sync service has not copied yet. A pack can be partial. The device MUST NOT report this as an error. It shows the snapshots that it cannot read as not yet synced, and it reads them when the files arrive.
- The combined history shows the snapshots of all Git directories. It orders them by the time of the commit. If two commits have the same time, it orders them by the device ID, and then by the ID of the commit.
- A draft has the same key on every device. The combined history of a draft is the snapshots of the branch with that key in every Git directory. A device shows a draft that exists only in the directory of another device. The user can start the draft on the own device from it.
- A device that retires leaves its Git directory in the folder. Any device can read it. The user can delete it (section 12.2).

The reasons for this design are in ADR 0026.

## 13. Sync safety

A sync service copies the files of a project between devices. The service does not know the format. The rules in this section keep the project safe in two cases. In the first case, two devices change it at the same time. In the second case, the service copies the files in any order.

### 13.1 Atomic write

A producer MUST write each file with these steps:

1. Create a temporary file in the same folder as the target. The name of the temporary file is `.darlings-tmp-` and 16 random hexadecimal digits. Create it so that it fails if the name exists.
2. Write all the bytes to the temporary file.
3. Flush the temporary file to the disk (`fsync` on Linux, `F_FULLFSYNC` on macOS, `FlushFileBuffers` on Windows).
4. Rename the temporary file to the name of the target. The rename replaces the target in one operation (`rename` on Linux and macOS, `MoveFileExW` with `MOVEFILE_REPLACE_EXISTING` and `MOVEFILE_WRITE_THROUGH` on Windows). A producer on Windows MAY omit `MOVEFILE_WRITE_THROUGH`. The rename stays atomic, but a power loss can undo it. ADR 0029 records this choice.
5. On Linux and macOS, flush the folder to the disk.

If a step fails before step 4, the producer deletes the temporary file. The target does not change.

To create a file that does not exist, the producer uses a rename that fails if the target exists. If it fails, another device made the file first. The producer follows section 13.3.

More rules:

- A producer MUST NOT write into a file in place. It MUST NOT truncate a file.
- A producer MUST NOT write a file if the new bytes are the same as the bytes in the file. This rule prevents sync traffic and conflicts that have no cause.
- A consumer MUST ignore every file whose name starts with `.darlings-tmp-`. A producer MAY delete its own temporary files that are more than 24 hours old.
- A producer MUST NOT write a file that a sync service has not downloaded (section 13.6).

### 13.2 Check before you overwrite

Another device can change a file while the user edits it. When a producer reads a file to edit it, it keeps a SHA-256 digest of the bytes. This is the base version.

Before step 4 of an atomic write, the producer reads the target again and calculates its digest.

- If the digest is the same as the digest of the base version, the producer continues.
- If the digest is different, or if the target does not exist, another device changed the file. The producer MUST NOT replace it. It merges the base version, the new content and the file on the disk, as section 13.5 describes, and writes the result.

A short time remains between the check and the rename. A change in that time can make the sync service produce a conflict copy. Section 13.3 handles that case. This rule applies to the manifest, to scene files and to notes files.

### 13.3 Conflict copies

A sync service makes a conflict copy if two devices change the same file. A consumer MUST find conflict copies with all of these rules. A file is a conflict copy if one rule applies to it.

1. The name has a text from the table in section 13.4. This rule does not apply to a name that has the form of section 11.1, because the slug of a title can contain such a text, for example `the-conflict-<ULID>.md`.
2. The name has the ULID of a node, but it does not have the form of section 11.1. For example, the name has more text after the ULID.
3. Two or more files in the same folder have the same ULID in the form of section 11.1. This case occurs if two devices rename the same scene. The file with the latest modification time is the primary file. The others are conflict copies.
4. The front matter of a file has an `id` that is the same as the `id` of another file. The file with the name that has this ID in the form of section 11.1 is the primary file.
5. In the project folder, a file has a name that starts with `darlings`, ends with `.toml`, and is not `darlings.toml`.

A consumer MUST obey these rules:

- It opens the project with the primary files. It does not put a conflict copy in the binder.
- It tells the user that conflict copies exist, and it offers to merge them (section 13.5). The message does not block the user.
- It MUST NOT delete, rename or ignore a conflict copy. It deletes a conflict copy only after a merge and after the user confirmed (section 13.5).

### 13.4 Names of conflict copies

Each service uses its own name. The table shows the form of the name for a file `<stem>.<ext>`.

| Service | Name of the conflict copy | Source |
|---|---|---|
| Dropbox | `<stem> (<user>'s conflicted copy <YYYY-MM-DD>).<ext>`. A number can follow. A case conflict adds `(Case Conflict)`. | The help pages of Dropbox |
| iCloud Drive | `<stem> <n>.<ext>`, where `n` is 2 or more. | Observed. Apple does not document it. |
| OneDrive | `<stem>-<computer name>.<ext>`. A number can follow. | The support pages of Microsoft and reports of users |
| Google Drive | Not documented. Reports show a text `[Conflict]`. | Reports of users |
| Syncthing | `<stem>.sync-conflict-<YYYYMMDD>-<HHMMSS>-<device>.<ext>`. Old versions have no device part. | The documentation of Syncthing |

The table shows examples. A consumer MUST treat a file as a conflict copy if its name has one of these texts: `conflicted copy`, `sync-conflict`, `-conflict-`, `_conflict-` or `[conflict]`. It compares the texts without regard to case.

Rules 2 and 3 in section 13.3 find the other cases, because the name of each file has an ID.

A producer that knows a new pattern adds it to the list. The list is not part of the version of the format.

### 13.5 Merge

A merge uses three versions: the base version, the primary file P and the conflict copy C. The merge procedure for a scene file is:

1. Parse P and C. If the `id` in the front matter of C is not the `id` of P, the file C is not a copy of P. Stop. Treat C as an unlisted file (section 11.5).
2. Find the base version. It is the newest version of the scene in the combined history (section 12.4) from before the earlier modification time of P and C. If the history has no such version, there is no base version.
3. Merge the front matter, key by key:
   - If P and C have the same value, use it.
   - If only one of them is different from the base version, use that value.
   - For `keywords`, if both are different from the base version, use all keywords of P, then the new keywords of C.
   - For any other key, if both are different from the base version, or if there is no base version, use the value of P. Tell the user that the key is not resolved.
4. Merge the body by block. A block is a paragraph, a heading or another Markdown block. Blocks are separated by empty lines. Use a three-way merge (diff3) of the blocks of the base version, P and C. If there is no base version, use an empty text as the base version.
   - Changes that do not overlap merge without help.
   - If both sides changed the same blocks in different ways, write the blocks of P. Write the blocks of C after them. Write a comment after each group of blocks: `{>>{author="Darlings merge" date="<timestamp>"}Conflict: version A.<<}` after the blocks of P, and `{>>...Conflict: version B.<<}` after the blocks of C. No text is lost. The user removes the version that they do not want.
5. Write the result to the name of P with an atomic write (section 13.1).
6. Store the bytes of C in the history of this device. This step MUST be done before the next step.
7. Show the result to the user. If the user confirms, delete C. If the user does not confirm, keep C.

If P and C have the same bytes, the producer follows steps 6 and 7 only.

The merge procedure for the manifest uses the same three versions. It works on the nodes, by ID:

- A node that only one side added is in the result. It is placed after the node that was before it on that side. If there is no such node, it is placed at the end of its siblings.
- A node that only one side removed is removed, if the other side did not change it. If the other side changed it (it changed the parent or a key), the node stays and the user is told.
- If only one side changed the `parent` of a node, use it. If both sides changed it differently, use the value of P and tell the user.
- The order of the siblings starts from the order of the base version. Each side's insertions and moves are then applied.
- A top-level key and a key of a node are merged like a key of the front matter. For `format_version`, use the higher version.
- The title comments (section 4.6) are not data. The merge ignores differences in them. The producer writes new comments from the current titles.
- The definitions of labels, statuses and keywords are merged by `key`. A definition that only one side added is in the result.
- If the result has a loop of parents, undo the changes of `parent` that C made for the nodes in the loop.

The result of a merge MUST pass the checks in section 4.5.

### 13.6 Files that are not downloaded

A sync service can keep a file in the cloud and leave a placeholder on the disk. These are examples. On macOS before version 14, iCloud Drive makes a file `.<name>.icloud`. On macOS 14 and later, it makes a dataless file. OneDrive and Dropbox make cloud-only files.

A consumer MUST treat a placeholder as a file that exists. It MUST ask the operating system to download the file, if the operating system has an interface for this. If the file cannot be read, for example because the device is offline, the consumer MUST say that the file is not available now. It MUST NOT show the node as missing, and it MUST NOT write over it.

A consumer MUST NOT treat a file with the name `.<name>.icloud` as an unlisted file.

### 13.7 Two devices open at the same time

A project can be open on two devices. The format has no lock, for the reason that a lock file is a file that a sync service copies late. Each producer follows sections 13.1 and 13.2. Each consumer SHOULD watch the folder, and reload a file that another device changed.

## 14. Versioning and migration

### 14.1 The version

The version of the format is the key `format_version` of the manifest. Its value is a string with the form `MAJOR.MINOR`, for example `"0.1"`. Each part is a number without leading zeros. A consumer compares the parts as numbers.

If the key does not exist, or its value is not of this form, the consumer MUST NOT open the project for writing.

A change that can make a project unreadable for an older consumer is a change of the major number. A change that only adds optional data is a change of the minor number. While the major number is 0, each change of the minor number is also treated as a change of the major number. The format is not stable in version 0.

### 14.2 What a consumer does

| The project is | The consumer MUST |
|---|---|
| The same version as the consumer | Open the project for reading and writing. |
| An older version than the consumer | Offer to migrate the project (section 14.3). It MUST NOT write to the project before the user accepts. It MAY open the project read-only if it still supports the old version. |
| A newer minor version, with the same major number, and the major number is not 0 | Open the project for reading and writing. Keep all unknown data (section 1.6). Tell the user that a newer version made the project. Leave `format_version` as it is. |
| A newer version in all other cases | Open the project read-only at most. Tell the user that the project needs a newer version of the application. Do not write to the project. |

All text files of a project are plain text. A user can read the text of a project with a newer version without any Darlings application.

### 14.3 Migrations

A migration changes a project from one version to the next version in the list of versions. A consumer that needs to change a project over many versions applies the migrations in order.

Each migration MUST follow these rules:

1. Before it changes a file, it makes a snapshot with the message `Before migration to <version>`. If the history does not exist, it makes the history first.
2. It changes each file with an atomic write (section 13.1).
3. It writes the new `format_version` last. This write is the commit point of the migration.
4. It can run again on a project that it changed in part. If an earlier run stopped, the next run gives the same result.
5. It does not delete text, notes or attachments. It changes only the data that the version change needs.
6. It has a test. The test migrates a fixture of the previous version and compares the result with the expected files.

A producer MUST NOT migrate a project if the manifest has unresolved conflict copies. The producer asks the user to close the project on other devices before a migration. A device that sees a newer version after a sync follows section 14.2.

### 14.4 Changes to this document

Each change to the format changes the version, and adds a migration and a test (see section 14.3). A change that is not a format change, for example a correction of the text, does not change the version.

Version 0.1 is the first version.

## 15. Validation

A consumer opens a project as far as it can. It does not remove data to make a project valid.

A consumer MUST refuse to open a project in these cases:

- The file `darlings.toml` does not exist.
- The file `darlings.toml` is not valid TOML.
- The key `format_version`, `id` or `title` does not exist or has the wrong type.

Each refusal has a code:

| Code | Cause | Section |
|---|---|---|
| `manifest-missing` | The folder has no `darlings.toml`. | 2 |
| `manifest-syntax` | The manifest is not valid TOML. The error has a line and a column. | 3 |
| `manifest-invalid` | The key `format_version`, `id` or `title` does not exist or has the wrong type. | 3.1 |
| `version-too-new` | The project has a newer version than the consumer reads, and section 14.2 does not allow writing to it. | 14.2 |
| `version-too-old` | The project has an older version than the consumer reads. The project needs a migration. | 14.3 |

For all other problems, the consumer shows a warning, uses the data that it can read and keeps the data that it cannot use. An unknown key, attribute or file is not a problem (section 1.6). A consumer reports every other problem with a code from the next table. A report has the code, a message for the user and, where they apply, the file, the line, the column and the ID.

| Code | Problem | Section |
|---|---|---|
| `binder-duplicate-id` | Two nodes have the same ID. | 4.5 |
| `binder-dangling-parent` | The parent of a node is not in the binder. | 4.5 |
| `binder-parent-not-folder` | The parent of a node is a scene or a file. | 4.5 |
| `binder-loop` | The parents of some nodes make a loop. A consumer reports a loop once. | 4.5 |
| `binder-file-outside-research` | A node of the kind `file` is not in the research section. | 4.5 |
| `binder-node-invalid` | An entry of the binder has a missing key, a wrong type or an unknown `kind`. | 4.1 |
| `manifest-key-invalid` | A key of the manifest or of `[targets]` has the wrong type or a wrong value. | 3.1, 3.2 |
| `definition-invalid` | A definition of a label, a status or a keyword has a missing key or a wrong value. | 3.3 |
| `definition-duplicate-key` | Two definitions of one kind have the same key. | 3.3 |
| `key-undefined` | A node has a label, a status or a keyword that the manifest does not define. | 3.3 |
| `node-file-missing` | A scene or a file has no file on the disk. | 4.4 |
| `node-file-misplaced` | The file of a node is in the wrong folder. A consumer uses the file. | 4.4 |
| `scene-unlisted` | A scene file has no node in the binder. | 4.5 |
| `file-unlisted` | A file in a folder of the project is not a file of the format. A consumer keeps it. | 11.5 |
| `scene-id-mismatch` | The ID in the name of a file is not the `id` in its front matter. | 5.4 |
| `front-matter-invalid` | The front matter of a scene file cannot be read. The error has a line and a column if the YAML parser gives them. | 5.4 |
| `record-invalid` | A record in the graveyard cannot be read. | 10.1 |
| `notes-orphan` | A notes file has no node and no record. | 7.2 |
| `link-broken` | A link points to an ID that is not in the project. | 6.4 |
| `conflict-copy` | A file is a conflict copy. The message names the rule of section 13.3. | 13.3 |
| `placeholder-file` | A sync service keeps the file in the cloud. | 13.6 |
| `path-too-long` | The path of a file has more than 128 UTF-16 code units. | 11.6 |
| `name-case-collision` | Two names in one folder differ only in case or in Unicode form. | 11.4 |

## Appendix A. Scrivener 3 to Darlings

This appendix says what the Scrivener 3 importer does with each Scrivener concept. It is a design. The importer (Phase 0, task 4) checks each row against real Scrivener projects, and this appendix changes if a row is wrong.

Status values:

- **Imported**: all the data is in the Darlings project.
- **Imported with loss**: the data is in the project, but a part is lost. The column "Loss" says which part.
- **Not imported**: the importer does not read it in version 0.1.

The importer never changes the Scrivener project.

| Scrivener concept | Darlings | Status | Loss |
|---|---|---|---|
| Binder | The `[[binder]]` list. A folder of Scrivener is a `folder` node. A text document is a `scene` node. The order of the Scrivener binder is the order of the list. | Imported | None. |
| Draft folder | The `manuscript` section. Its children are the top-level nodes of the section. The Draft folder itself is not a node. | Imported | The Draft folder has no node, so its own title and metadata have no place. |
| Research folder | The `research` section. Its children are the top-level nodes of the section. A text document is a research scene. A PDF, an image, a media file or a web archive is a `file` node. The importer copies the bytes of the file. | Imported | None for the bytes. Version 0.1 has no viewer for a web page, so a web archive is stored as an attachment. |
| Other top-level folders | Folders in the `research` section. | Imported | None. |
| Trash | The graveyard. Each item in the Trash is a record. If the project stores the original parent of the item, it is `cut.from`. If not, `cut.from` is `manuscript`. | Imported with loss | The original position of an item, if the Scrivener project does not store it. |
| A document that has both text and children | One `folder` node with the title of the document, and one `scene` node as its first child. The scene has the text and the same title. The folder has the label, the status, the keywords, the synopsis and the notes of the document. The scene has `custom.scrivener_container` set to `true`. | Imported | None for the text. The structure changes. See ADR 0015. |
| Synopsis | The key `synopsis`. | Imported | None. The synopsis is plain text in Scrivener. |
| Notes (document notes) | The file `notes/<ID>.md`. The importer converts the RTF text to Markdown. | Imported with loss | Font, size, color and alignment. Formatting that has no Markdown form. |
| Labels | `[[labels]]` and the key `label`. The color is converted to `#rrggbb`. | Imported | None. |
| Status | `[[statuses]]` and the key `status`. | Imported | None. |
| Keywords | `[[keywords]]` and the key `keywords`. The color is converted to `#rrggbb`. | Imported | None. |
| Custom metadata | The mapping `custom`. Each field is a key. A value is a string, a number or a boolean. | Imported with loss | The type and the list of allowed values of a field. The definition of the fields in the project settings. |
| Inline annotations | A comment at the point of the annotation: `{>>text<<}`, with no author and no date. | Imported with loss | The color of the annotation. Scrivener stores no author and no date. |
| Linked comments (comments in the margin) | A highlight and a comment: `{==text==}{>>comment<<}`, with no author and no date. | Imported with loss | The color of the comment. Scrivener stores no author and no date. |
| Footnotes (inline and in the Inspector) | Pandoc footnotes, `[^n]` and `[^n]: text`. | Imported with loss | Formatting in the note that has no Markdown form. A note with more than one paragraph is joined into one paragraph. |
| Snapshots | One snapshot in the Git directory of the importing device (section 12.3) for each Scrivener snapshot, on the draft `main`. The title of the Scrivener snapshot is the message. The date of the Scrivener snapshot is the date of the commit. | Imported with loss | A Scrivener snapshot is a copy of one document. The importer cannot rebuild the state of the whole project at that date. Each commit changes one scene. |
| Project target | `[targets]`: `words`, `session_words` and `deadline`. | Imported with loss | A target in characters. The option to count the target by the whole draft or by the text that is included. |
| Document targets | The key `target_words`. | Imported with loss | A target in characters. The rule "at least", "at most" or "about". |
| Bookmarks | Not in the project. | Not imported | All of it. |
| Compile settings (formats, section types, section layouts, the compile formats of the project) | Not in the project. Presets are defined in Phase 2. | Not imported | All of it. |
| Include in compile | The key `include`. | Imported | None. |
| Section type of a document | Not in the project. | Not imported | All of it. |
| Text formatting | Markdown: emphasis, strong emphasis, strikethrough, headings, block quotes, lists, links and thematic breaks. | Imported with loss | Underline, small capitals, color, font, size, alignment and indent. |
| Links to other documents | Links with the scheme `darlings:` and the ID of the node. | Imported | None. |
| Images in the text | Not in the project. | Not imported | The image is not in the text. If the image is in a research file, the file is imported. |
| Collections | Not in the project. | Not imported | All of it. |
| Dates of creation and change | The key `created`. | Imported with loss | The date of change, because the format does not store it. |
| Icons of documents | Not in the project. | Not imported | All of it. |
| History of the word count | Not in the project. | Not imported | All of it. |

## Appendix B. Example project

This appendix shows a complete small project, with every file. The text is synthetic.

The project has these files:

```
the-salt-road/
  darlings.toml
  manuscript/
    epigraph-01KAZ1N0W02R00K6AGV0VFCXEC.md
    arrival-01KAZSP28027H6P3AMKDQG6STT.md
    the-inn-01KB0HQ3M0HM8HEE7QV4YSR5S4.md
    the-crossing-01KB19R500TEP0Y8EXPSPATJH6.md
    salt-01KB21S6C0YA61ZCBW4E8C34PF.md
  research/
    the-salt-road-01KB3HV9401ZBF578DN6AKYJ7H.md
    coast-map-01KB49WAG0CP69BSGAYP9VT16F.svg
  graveyard/
    old-opening-01KB51XBW072CFKTYTSG6B3RMW.md
    chapter-3-abandoned-01KB5SYD80VF28X0CQ7R5YSNXG.md
    the-lighthouse-01KB6HZEM0DD64M8YNJRH1FFND.md
    a-storm-01KB7A0G003RKRMTK3XGJEVSN4.md
  notes/
    01KAZSP28027H6P3AMKDQG6STT.md
    01KAWSHWR0H4QX4FR84G98PBSK.md
    project.md
  .darlings/
    .gitignore
    cache/
    history/
```

The folder `.darlings/cache/` holds data that a program makes. The folder `.darlings/history/` holds the Git directories of the devices. The files in these two folders are not part of the example, because their content is not defined by this specification. The only file that this specification defines in `.darlings/` is `.gitignore`.

The binder has this tree:

```
manuscript
  Epigraph                      (scene)
  Part one                      (folder)
    Chapter 1                   (folder)
      Arrival                   (scene)
      The inn                   (scene)
    Chapter 2                   (folder)
      The crossing              (scene)
  Part two                      (folder)
    Salt                        (scene)
research
  Places                        (folder)
    The salt road               (scene)
  Coast map                     (file)
```

The graveyard has these records:

- A cut scene, `Old opening`. It was in Chapter 1.
- A cut folder, `Chapter 3, abandoned`, with one cut scene in it, `The lighthouse`.
- A cut passage, `A storm`. It came from `The crossing`.

### B.1 darlings.toml

```toml
format_version = "0.1"
id = "01KAV9FT004TFF59TDWH9EDD1R"
title = "The Salt Road"
subtitle = "A novel"
authors = ["Mara Voss"]
language = "en-GB"
created = 2026-11-24T08:00:00Z

[targets]
words = 90000
session_words = 1000
deadline = 2027-06-01

[[labels]]
key = "pov-mara"
name = "Mara"
color = "#2a6f97"

[[labels]]
key = "pov-jonas"
name = "Jonas"
color = "#bc4749"

[[statuses]]
key = "draft"
name = "First draft"

[[statuses]]
key = "revised"
name = "Revised"

[[statuses]]
key = "final"
name = "Final"

[[keywords]]
key = "sea"
name = "Sea"
color = "#4d908e"

[[keywords]]
key = "salt"
name = "Salt"

[[binder]]
id = "01KAZ1N0W02R00K6AGV0VFCXEC" # Epigraph
kind = "scene"
parent = "manuscript"

[[binder]]
id = "01KAW1GVC01HEAD8X4A1JH69RE" # Part one
kind = "folder"
parent = "manuscript"
title = "Part one"

[[binder]]
id = "01KAWSHWR0H4QX4FR84G98PBSK" # Chapter 1
kind = "folder"
parent = "01KAW1GVC01HEAD8X4A1JH69RE"
title = "Chapter 1"
synopsis = "Mara arrives in the salt town and meets the people who will help her."

[[binder]]
id = "01KAZSP28027H6P3AMKDQG6STT" # Arrival
kind = "scene"
parent = "01KAWSHWR0H4QX4FR84G98PBSK"

[[binder]]
id = "01KB0HQ3M0HM8HEE7QV4YSR5S4" # The inn
kind = "scene"
parent = "01KAWSHWR0H4QX4FR84G98PBSK"

[[binder]]
id = "01KAXHJY40JMRNV7E9Z0C1HT0H" # Chapter 2
kind = "folder"
parent = "01KAW1GVC01HEAD8X4A1JH69RE"
title = "Chapter 2"

[[binder]]
id = "01KB19R500TEP0Y8EXPSPATJH6" # The crossing
kind = "scene"
parent = "01KAXHJY40JMRNV7E9Z0C1HT0H"

[[binder]]
id = "01KAY9KZG0G7KYHRJXJG7DJ13N" # Part two
kind = "folder"
parent = "manuscript"
title = "Part two"

[[binder]]
id = "01KB21S6C0YA61ZCBW4E8C34PF" # Salt
kind = "scene"
parent = "01KAY9KZG0G7KYHRJXJG7DJ13N"

[[binder]]
id = "01KB2ST7R0M2FT2W5K70WJCC2S" # Places
kind = "folder"
parent = "research"
title = "Places"

[[binder]]
id = "01KB3HV9401ZBF578DN6AKYJ7H" # The salt road
kind = "scene"
parent = "01KB2ST7R0M2FT2W5K70WJCC2S"

[[binder]]
id = "01KB49WAG0CP69BSGAYP9VT16F" # Coast map
kind = "file"
parent = "research"
title = "Coast map"
synopsis = "A sketch of the coast between the town and the salt flats."
```

### B.2 manuscript/epigraph-01KAZ1N0W02R00K6AGV0VFCXEC.md

```markdown
---
id: "01KAZ1N0W02R00K6AGV0VFCXEC"
title: "Epigraph"
---
*The sea gives nothing that it does not take back.*
```

### B.3 manuscript/arrival-01KAZSP28027H6P3AMKDQG6STT.md

```markdown
---
id: "01KAZSP28027H6P3AMKDQG6STT"
title: "Arrival"
synopsis: "Mara reaches the salt town at dusk."
label: "pov-mara"
status: "draft"
keywords: ["sea", "salt"]
target_words: 1800
created: "2026-11-25T19:10:00Z"
custom:
  location: "The harbour"
---
The coach stopped at the edge of the town, where the road turned to sand. Mara climbed down and stood for a moment with her bag at her feet.

The air smelled of tar and brine. Somewhere a bell rang once and then stopped.

* * *

By the time she found the inn, the lamps were lit.
```

### B.4 manuscript/the-inn-01KB0HQ3M0HM8HEE7QV4YSR5S4.md

```markdown
---
id: "01KB0HQ3M0HM8HEE7QV4YSR5S4"
title: "The inn"
synopsis: "Mara meets Jonas, who keeps the books of the salt works."
label: "pov-jonas"
status: "draft"
---
Jonas did not look up when she came in. He wrote a column of numbers, drew a line under it, and only then put down his pen.

"You are the one from the coast road," he said. "We expected you [yesterday](darlings:01KB19R500TEP0Y8EXPSPATJH6)."
```

### B.5 manuscript/the-crossing-01KB19R500TEP0Y8EXPSPATJH6.md

```markdown
---
id: "01KB19R500TEP0Y8EXPSPATJH6"
title: "The crossing"
synopsis: "Mara and Jonas cross the flats before the tide turns."
label: "pov-mara"
status: "revised"
keywords: ["sea"]
target_words: 2400
---
They left before dawn. The flats lay grey and flat under a sky with no edge, and the only sound was the suck of their boots.

Mara walked{>>{author="Jonas Reed" date="2026-12-01T09:30:00Z"}Too quick. She does not know the way yet.<<} {~~{author="Jonas Reed" date="2026-12-01T09:31:00Z"}quickly~>with care~~} across the first channel.

The tide table in the inn had been wrong by an hour.[^1] She said nothing about it.

{==The water came back faster than anyone could run.==}{>>{author="Mara Voss" date="2026-12-02T08:00:00Z"}Check the tide times with the research note.<<}

[^1]: Jonas wrote it himself, in a hand that grew smaller towards the bottom of the page.
```

### B.6 manuscript/salt-01KB21S6C0YA61ZCBW4E8C34PF.md

```markdown
---
id: "01KB21S6C0YA61ZCBW4E8C34PF"
title: "Salt"
synopsis: "The two of them reach the salt works."
status: "draft"
---
The works stood on a low rise, a row of long sheds with their doors open to the wind. Inside, the pans lay in rows, white and cracked like old plates.

| Shed | Pans | Output |
|---|---|---|
| North | 12 | 40 |
| South | 9 | 31 |
```

### B.7 research/the-salt-road-01KB3HV9401ZBF578DN6AKYJ7H.md

```markdown
---
id: "01KB3HV9401ZBF578DN6AKYJ7H"
title: "The salt road"
synopsis: "How salt moved from the flats to the inland towns."
---
Carts carried the salt along the old road in the dry months. In the wet months the flats flooded and the work stopped. See the [coast map](darlings:01KB49WAG0CP69BSGAYP9VT16F).
```

### B.8 research/coast-map-01KB49WAG0CP69BSGAYP9VT16F.svg

```xml
<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 200 100">
  <path d="M0 60 Q 50 40 100 60 T 200 55" fill="none" stroke="#4d908e" stroke-width="3"/>
  <circle cx="100" cy="60" r="4" fill="#bc4749"/>
</svg>
```

### B.9 graveyard/old-opening-01KB51XBW072CFKTYTSG6B3RMW.md

This is a cut scene. It was the first child of Chapter 1. The binder at that time had no earlier sibling, so the key `after` is not present.

```markdown
---
id: "01KB51XBW072CFKTYTSG6B3RMW"
title: "Old opening"
synopsis: "A first version of the arrival, told from the coach."
label: "pov-mara"
kind: "scene"
cut:
  at: "2026-11-30T21:00:00Z"
  section: "manuscript"
  from: "01KAWSHWR0H4QX4FR84G98PBSK"
---
The coach had been on the road for three days, and Mara had stopped looking at the window.
```

### B.10 graveyard/chapter-3-abandoned-01KB5SYD80VF28X0CQ7R5YSNXG.md

This is a cut folder. It has no text. Its child (B.11) has this ID in `cut.from`.

```markdown
---
id: "01KB5SYD80VF28X0CQ7R5YSNXG"
title: "Chapter 3, abandoned"
kind: "folder"
cut:
  at: "2026-12-03T18:00:00Z"
  section: "manuscript"
  from: "01KAW1GVC01HEAD8X4A1JH69RE"
  after: "01KAXHJY40JMRNV7E9Z0C1HT0H"
---
```

### B.11 graveyard/the-lighthouse-01KB6HZEM0DD64M8YNJRH1FFND.md

```markdown
---
id: "01KB6HZEM0DD64M8YNJRH1FFND"
title: "The lighthouse"
kind: "scene"
cut:
  at: "2026-12-03T18:00:00Z"
  section: "manuscript"
  from: "01KB5SYD80VF28X0CQ7R5YSNXG"
---
The lighthouse had been dark for ten years. Jonas said that the lamp was still inside, under a sheet.
```

### B.12 graveyard/a-storm-01KB7A0G003RKRMTK3XGJEVSN4.md

This is a cut passage. It came from "The crossing".

```markdown
---
id: "01KB7A0G003RKRMTK3XGJEVSN4"
title: "A storm"
kind: "passage"
cut:
  at: "2026-12-04T11:20:00Z"
  scene: "01KB19R500TEP0Y8EXPSPATJH6"
  before_text: "They left before dawn. The flats lay grey and flat under a sky with no edge"
  after_text: "The tide table in the inn had been wrong by an hour."
---
A storm came in from the west and for an hour nobody spoke.
```

### B.13 notes/01KAZSP28027H6P3AMKDQG6STT.md

```markdown
Check the name of the harbour against the research note. Keep the bell: it comes back in the last scene.
```

### B.14 notes/01KAWSHWR0H4QX4FR84G98PBSK.md

```markdown
This chapter sets the pace for the book. Two scenes, one night. Do not add a third.
```

### B.15 notes/project.md

```markdown
Setting: a salt town on the north coast, about 1890. Keep the weather consistent with the research file.
```

### B.16 .darlings/.gitignore

```
*
```
