/**
 * Markdown in and out of the editor document.
 *
 * The scene format (spec sections 6.1 to 6.3) is CommonMark with footnotes,
 * strikethrough and pipe tables. `parseMarkdown` reads it into the document
 * of the editor. `serializeMarkdown` writes the document in the canonical
 * form of section 6.2. Text that the editor cannot edit stays in the
 * document as a raw block or a raw inline node, and is written back as it
 * was read. Nothing is dropped.
 */
import type { Content, ListItem, Parent, PhrasingContent, Root } from "mdast";
import { fromMarkdown } from "mdast-util-from-markdown";
import { gfmFootnoteFromMarkdown } from "mdast-util-gfm-footnote";
import { gfmStrikethroughFromMarkdown } from "mdast-util-gfm-strikethrough";
import { gfmTableFromMarkdown } from "mdast-util-gfm-table";
import { gfmFootnote } from "micromark-extension-gfm-footnote";
import { gfmStrikethrough } from "micromark-extension-gfm-strikethrough";
import { gfmTable } from "micromark-extension-gfm-table";

/** A node of the editor document, in the JSON form of ProseMirror. */
export interface DocNode {
  type: string;
  attrs?: Record<string, unknown>;
  content?: DocNode[];
  marks?: { type: string }[];
  text?: string;
}

type MarkName = "strike" | "bold" | "italic";
const MARK_ORDER: MarkName[] = ["strike", "bold", "italic"];
const MARK_SYNTAX: Record<MarkName, string> = { strike: "~~", bold: "**", italic: "*" };

// ---- reading

/** Reads the Markdown of a scene or a notes file into an editor document. */
export function parseMarkdown(source: string): DocNode {
  const tree: Root = fromMarkdown(source, {
    extensions: [gfmFootnote(), gfmStrikethrough({ singleTilde: false }), gfmTable()],
    mdastExtensions: [
      gfmFootnoteFromMarkdown(),
      gfmStrikethroughFromMarkdown(),
      gfmTableFromMarkdown(),
    ],
  });
  const blocks = tree.children.flatMap((child) => blockNodes(child, source, true));
  return { type: "doc", content: blocks.length > 0 ? blocks : [{ type: "paragraph" }] };
}

function rawText(node: Content | PhrasingContent, source: string): string {
  const start = node.position?.start.offset ?? 0;
  const end = node.position?.end.offset ?? start;
  return source.slice(start, end);
}

function isSupported(node: Content): boolean {
  switch (node.type) {
    case "paragraph":
    case "heading":
    case "thematicBreak":
      return true;
    case "blockquote":
      return node.children.every(isSupported);
    case "list":
      return node.children.every((item) => item.children.every(isSupported));
    case "footnoteDefinition":
      return node.children.length === 1 && node.children[0]?.type === "paragraph";
    default:
      return false;
  }
}

function blockNodes(node: Content, source: string, topLevel: boolean): DocNode[] {
  if (topLevel && !isSupported(node)) {
    return [{ type: "rawBlock", attrs: { text: rawText(node, source) } }];
  }
  switch (node.type) {
    case "paragraph":
      return [{ type: "paragraph", content: inlineNodes(node.children, source, []) }];
    case "heading":
      return [
        {
          type: "heading",
          attrs: { level: node.depth },
          content: inlineNodes(node.children, source, []),
        },
      ];
    case "thematicBreak":
      return [{ type: "horizontalRule" }];
    case "blockquote":
      return [
        {
          type: "blockquote",
          content: node.children.flatMap((child) => blockNodes(child, source, false)),
        },
      ];
    case "list":
      return [listNode(node, source)];
    case "footnoteDefinition": {
      const paragraph = node.children[0];
      const content =
        paragraph?.type === "paragraph" ? inlineNodes(paragraph.children, source, []) : [];
      return [
        { type: "footnoteDefinition", attrs: { label: node.label ?? node.identifier }, content },
      ];
    }
    default:
      return [{ type: "rawBlock", attrs: { text: rawText(node, source) } }];
  }
}

function listNode(
  node: Parent & { type: "list"; ordered?: boolean | null; start?: number | null },
  source: string,
): DocNode {
  const items = (node.children as ListItem[]).map((item) => {
    const blocks = item.children.flatMap((child) => blockNodes(child, source, false));
    if (blocks[0]?.type !== "paragraph") {
      blocks.unshift({ type: "paragraph" });
    }
    return { type: "listItem", content: blocks };
  });
  if (node.ordered) {
    return { type: "orderedList", attrs: { start: node.start ?? 1 }, content: items };
  }
  return { type: "bulletList", content: items };
}

function inlineNodes(children: PhrasingContent[], source: string, marks: MarkName[]): DocNode[] {
  const out: DocNode[] = [];
  const withMarks = (node: DocNode): DocNode =>
    marks.length > 0 ? { ...node, marks: marks.map((type) => ({ type })) } : node;
  for (const child of children) {
    switch (child.type) {
      case "text":
        if (child.value.length > 0) {
          out.push(withMarks({ type: "text", text: child.value.replace(/\s*\n\s*/g, " ") }));
        }
        break;
      case "emphasis":
        out.push(...inlineNodes(child.children, source, [...marks, "italic"]));
        break;
      case "strong":
        out.push(...inlineNodes(child.children, source, [...marks, "bold"]));
        break;
      case "delete":
        out.push(...inlineNodes(child.children, source, [...marks, "strike"]));
        break;
      case "break":
        out.push({ type: "hardBreak" });
        break;
      case "footnoteReference":
        out.push({ type: "footnoteReference", attrs: { label: child.label ?? child.identifier } });
        break;
      default:
        out.push(withMarks({ type: "rawInline", attrs: { text: rawText(child, source) } }));
    }
  }
  return normalizeInline(out);
}

// ---- inline normal form

function markNames(node: DocNode): MarkName[] {
  const names = (node.marks ?? []).map((mark) => mark.type);
  return MARK_ORDER.filter((name) => names.includes(name));
}

function sameMarks(a: DocNode, b: DocNode): boolean {
  return markNames(a).join() === markNames(b).join();
}

/** Joins neighbouring text nodes that have the same marks. */
export function normalizeInline(nodes: DocNode[]): DocNode[] {
  const out: DocNode[] = [];
  for (const node of nodes) {
    const last = out[out.length - 1];
    if (node.type === "text" && last?.type === "text" && sameMarks(last, node)) {
      last.text = (last.text ?? "") + (node.text ?? "");
    } else if (node.type !== "text" || (node.text ?? "") !== "") {
      out.push({ ...node });
    }
  }
  return out;
}

// ---- writing

/** Writes an editor document as the canonical Markdown of a scene. */
export function serializeMarkdown(doc: DocNode): string {
  const body = blocksToMarkdown(doc.content ?? []);
  return body === "" ? "" : `${body}\n`;
}

function blocksToMarkdown(blocks: DocNode[], inListItem = false): string {
  const parts: string[] = [];
  let previous: DocNode | undefined;
  let listRun = 0;
  for (const block of blocks) {
    if (block.type === "paragraph" && inlineToMarkdown(block.content ?? []) === "") {
      continue;
    }
    // Lists that touch are told apart by their markers, which alternate.
    listRun = previous?.type === block.type && block.type.endsWith("List") ? listRun + 1 : 0;
    const text = blockToMarkdown(block, listRun);
    const separator =
      inListItem && block.type.endsWith("List") && previous?.type === "paragraph" ? "\n" : "\n\n";
    if (parts.length > 0) {
      parts.push(separator);
    }
    parts.push(text);
    previous = block;
  }
  return parts.join("");
}

function blockToMarkdown(block: DocNode, listRun: number): string {
  switch (block.type) {
    case "paragraph":
      return paragraphToMarkdown(block);
    case "heading": {
      const level = Math.min(6, Math.max(1, Number(block.attrs?.level ?? 1)));
      const text = inlineToMarkdown(block.content ?? []).replace(/(^| )(#+)$/, "$1\\$2");
      return text === "" ? "#".repeat(level) : `${"#".repeat(level)} ${text}`;
    }
    case "blockquote":
      return blocksToMarkdown(block.content ?? [])
        .split("\n")
        .map((line) => (line === "" ? ">" : `> ${line}`))
        .join("\n");
    case "bulletList": {
      const marker = listRun % 2 === 1 ? "+" : "-";
      return (block.content ?? []).map((item) => itemToMarkdown(item, `${marker} `)).join("\n");
    }
    case "orderedList": {
      const start = Number(block.attrs?.start ?? 1);
      const delimiter = listRun % 2 === 1 ? ")" : ".";
      return (block.content ?? [])
        .map((item, index) => itemToMarkdown(item, `${start + index}${delimiter} `))
        .join("\n");
    }
    case "horizontalRule":
      return "* * *";
    case "footnoteDefinition":
      return `[^${String(block.attrs?.label ?? "")}]: ${paragraphToMarkdown(block)}`.trimEnd();
    case "rawBlock":
      return String(block.attrs?.text ?? "");
    default:
      return inlineToMarkdown(block.content ?? []);
  }
}

function itemToMarkdown(item: DocNode, marker: string): string {
  const text = blocksToMarkdown(item.content ?? [], true);
  const indent = " ".repeat(marker.length);
  return text
    .split("\n")
    .map((line, index) => {
      if (index === 0) return line === "" ? marker.trimEnd() : marker + line;
      return line === "" ? "" : indent + line;
    })
    .join("\n");
}

function paragraphToMarkdown(block: DocNode): string {
  const text = inlineToMarkdown(block.content ?? []);
  return text.split("\\\n").map(escapeLineStart).join("\\\n");
}

function escapeLineStart(line: string): string {
  const trimmed = line.replace(/^[ \t]+/, "");
  const escapeFirst = () => `\\${trimmed}`;
  if (/^#{1,6}(\s|$)/.test(trimmed)) return escapeFirst();
  if (/^>/.test(trimmed)) return escapeFirst();
  if (/^[-+](\s|$)/.test(trimmed)) return escapeFirst();
  // A line of dashes is a table delimiter row or a setext underline, and "--"
  // after a list marker is a thematic break.
  if (/^[:|\s-]*-[:|\s-]*$/.test(trimmed)) return escapeFirst();
  if (/^([-=_])\1{2,}/.test(trimmed) || /^=+$/.test(trimmed)) return escapeFirst();
  if (/^(```|~~~)/.test(trimmed)) return escapeFirst();
  const ordered = /^(\d{1,9})([.)])(\s|$)/.exec(trimmed);
  if (ordered) {
    return `${ordered[1]}\\${trimmed.slice((ordered[1] ?? "").length)}`;
  }
  return trimmed;
}

interface Piece {
  node: DocNode;
  marks: MarkName[];
}

/** Splits the whitespace at the ends of marked text out of the marks, so that
 * the markers touch the words. */
/** The inline nodes in the form that a write and a read give: whitespace at the
 * ends of marked text is outside the marks, and neighbours that have the same
 * marks are one node. */
export function canonicalInline(nodes: DocNode[]): DocNode[] {
  return normalizeInline(
    pieces(nodes).map(({ node, marks }) => {
      const { marks: _ignored, ...rest } = node;
      return marks.length > 0 ? { ...rest, marks: marks.map((type) => ({ type })) } : rest;
    }),
  );
}

function pieces(nodes: DocNode[]): Piece[] {
  const out: Piece[] = [];
  for (const node of normalizeInline(nodes)) {
    const marks = markNames(node);
    if (node.type !== "text" || marks.length === 0) {
      out.push({ node, marks });
      continue;
    }
    const text = (node.text ?? "").replace(/\n/g, " ");
    const lead = /^\s*/.exec(text)?.[0] ?? "";
    const trail = text.length > lead.length ? (/\s*$/.exec(text)?.[0] ?? "") : "";
    const core = text.slice(lead.length, text.length - trail.length);
    if (lead) out.push({ node: { type: "text", text: lead }, marks: [] });
    if (core) out.push({ node: { type: "text", text: core }, marks });
    if (trail) out.push({ node: { type: "text", text: trail }, marks: [] });
  }
  return out;
}

function inlineToMarkdown(nodes: DocNode[]): string {
  let out = "";
  const open: MarkName[] = [];
  const closeTo = (keep: MarkName[]) => {
    const index = open.findIndex((mark) => !keep.includes(mark));
    if (index < 0) return;
    while (open.length > index) {
      const mark = open.pop();
      if (mark) out += MARK_SYNTAX[mark];
    }
  };
  const list = pieces(nodes);
  // The mark that lasts longest is opened first, so that marks end in the
  // order they were opened and a closing run is not split and reopened.
  const lastIndex = (from: number, mark: MarkName) => {
    let end = from;
    while (list[end + 1]?.marks.includes(mark)) end += 1;
    return end;
  };
  const plain = list.map(({ node }) =>
    node.type === "text" ? (node.text ?? "").replace(/\n/g, " ") : "\u0000",
  );
  let previousWasReference = false;
  for (const [index, { node, marks }] of list.entries()) {
    closeTo(marks);
    const opening = marks
      .filter((mark) => !open.includes(mark))
      .sort((a, b) => lastIndex(index, b) - lastIndex(index, a));
    for (const mark of opening) {
      open.push(mark);
      out += MARK_SYNTAX[mark];
    }
    switch (node.type) {
      case "text": {
        const escaped = escapeText(plain[index] ?? "", plain.slice(index).join(""));
        // "[^a]:" at the start of a line would read as a footnote definition.
        out += previousWasReference && escaped.startsWith(":") ? `\\${escaped}` : escaped;
        break;
      }
      case "hardBreak":
        out += "\\\n";
        break;
      case "footnoteReference":
        out += `[^${String(node.attrs?.label ?? "")}]`;
        break;
      case "rawInline":
        out += String(node.attrs?.text ?? "");
        break;
      default:
        break;
    }
    previousWasReference = node.type === "footnoteReference";
  }
  closeTo([]);
  return out.replace(/[ \t]+$/, "");
}

const PUNCTUATION = /[!-/:-@[-`{-~]/;
const SPACE = /\s/;
const ALPHANUMERIC = /[\p{L}\p{N}]/u;

/** Escapes the characters that a reader would take as syntax. `tail` is the
 * text of the rest of the paragraph, starting with `text`, because a link can
 * span marks. A character
 * that cannot be syntax stays as it is, so that text which has no syntax
 * is written as it was typed. */
function escapeText(text: string, tail = text): string {
  let out = "";
  for (let index = 0; index < text.length; index += 1) {
    const c = text.charAt(index);
    const previous = index > 0 ? text.charAt(index - 1) : "";
    const next = index + 1 < text.length ? text.charAt(index + 1) : "";
    const backslash = () => {
      out += `\\${c}`;
    };
    switch (c) {
      case "\\":
        if (next === "" || PUNCTUATION.test(next)) backslash();
        else out += c;
        break;
      case "`":
        backslash();
        break;
      case "*":
        if (SPACE.test(previous) && SPACE.test(next) && previous !== "" && next !== "") out += c;
        else backslash();
        break;
      case "_":
        if (
          (ALPHANUMERIC.test(previous) && ALPHANUMERIC.test(next)) ||
          (previous !== "" && next !== "" && SPACE.test(previous) && SPACE.test(next))
        ) {
          out += c;
        } else backslash();
        break;
      case "~":
        if (previous === "~" || next === "~" || previous === "" || next === "") backslash();
        else out += c;
        break;
      case "[":
        if (
          next === "^" ||
          tail.indexOf("](", index) >= 0 ||
          tail.indexOf("][", index) >= 0 ||
          tail.indexOf("]:", index) >= 0
        )
          backslash();
        else out += c;
        break;
      case "<":
        if (/[A-Za-z/!?]/.test(next)) backslash();
        else out += c;
        break;
      case "&":
        if (/^&(#\d+|#x[0-9a-f]+|[a-z][a-z0-9]*);/i.test(text.slice(index))) backslash();
        else out += c;
        break;
      default:
        out += c;
    }
  }
  return out;
}
