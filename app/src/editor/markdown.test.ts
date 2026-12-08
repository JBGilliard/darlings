import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { canonicalInline, type DocNode, parseMarkdown, serializeMarkdown } from "./markdown";

const roundTrip = (markdown: string) => serializeMarkdown(parseMarkdown(markdown));

describe("canonical Markdown is byte-stable", () => {
  const samples: Record<string, string> = {
    paragraphs: "One line.\n\nAnother line.\n",
    headings: "# One\n\n## Two\n\n### Three\n\n#### Four\n\n##### Five\n\n###### Six\n",
    emphasis: "Some *italic* and **bold** and ***both*** and ~~struck~~ text.\n",
    "a quote": "> A quote.\n>\n> A second paragraph.\n",
    "a bullet list": "- one\n- two\n- three\n",
    "an ordered list": "1. one\n2. two\n3. three\n",
    "an ordered list that starts at 4": "4. four\n5. five\n",
    "a nested list": "- one\n  - inner\n  - inner two\n- two\n",
    "a scene break": "Before.\n\n* * *\n\nAfter.\n",
    "a hard break": "A line\\\nand another.\n",
    "a footnote": "Text.[^1] More text.\n\n[^1]: The note.\n",
    "escaped characters": "A \\*star\\* and a \\_score\\_ and \\~\\~tildes\\~\\~.\n",
    "a number that is not a list": "1\\. Not a list.\n",
    "literal characters": "5 * 3 and snake_case and a_b_c and 2 < 3 & more.\n",
    "text with unicode": "Un café à la lune, 日本語, and an ellipsis…\n",
    "an empty text": "",
  };
  for (const [name, markdown] of Object.entries(samples)) {
    it(name, () => {
      expect(roundTrip(markdown)).toBe(markdown);
    });
  }

  it("the scenes of the example project of the specification", () => {
    const folder = join(
      dirname(fileURLToPath(import.meta.url)),
      "../../../fixtures/format/appendix-b",
    );
    let checked = 0;
    for (const section of ["manuscript", "research", "notes"]) {
      for (const name of readdirSync(join(folder, section)).filter((file) =>
        file.endsWith(".md"),
      )) {
        const file = readFileSync(join(folder, section, name), "utf8").replace(/\r\n/g, "\n");
        const body = file.startsWith("---\n") ? file.slice(file.indexOf("\n---\n", 3) + 5) : file;
        expect(roundTrip(body), `${section}/${name}`).toBe(body);
        checked += 1;
      }
    }
    expect(checked).toBeGreaterThan(5);
  });
});

describe("text that the editor cannot edit is kept", () => {
  const samples: Record<string, string> = {
    "a pipe table": "Before.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nAfter.\n",
    "a code block": "Before.\n\n```\ncode *here*\n```\n\nAfter.\n",
    "raw html": "Before.\n\n<div>html</div>\n\nAfter.\n",
    "a link": "A [link](darlings:01KB0HQ3M0HM8HEE7QV4YSR5S4) in text.\n",
    "an image": "![The coast](darlings:01KB49WAG0CP69BSGAYP9VT16F)\n",
    "a code span": "A `code span` in text.\n",
    "a comment": '{>>{author="Mara"}Check this.<<} A line.\n',
    "a highlight": 'The {=={id="c1"}tide table==}{>>{author="Jonas"}Wrong.<<} was wrong.\n',
    "a quote with code": "> ```\n> code\n> ```\n",
    "a list with a table": "- item\n\n  | a |\n  |---|\n  | 1 |\n",
    "a footnote with two paragraphs": "Text.[^1]\n\n[^1]: One.\n\n    Two.\n",
    "a link definition": "A [ref].\n\n[ref]: https://example.com\n",
  };
  for (const [name, markdown] of Object.entries(samples)) {
    it(name, () => {
      expect(roundTrip(markdown)).toBe(markdown);
    });
  }
});

describe("other forms of the same text are written in the canonical form", () => {
  const samples: [string, string, string][] = [
    ["underscore emphasis", "Some _italic_ and __bold__.\n", "Some *italic* and **bold**.\n"],
    ["a setext heading", "Title\n=====\n", "# Title\n"],
    ["a thematic break", "a\n\n---\n\nb\n", "a\n\n* * *\n\nb\n"],
    ["a star list", "* a\n* b\n", "- a\n- b\n"],
    ["a wrapped paragraph", "one\ntwo\nthree\n", "one two three\n"],
    ["no final line feed", "Text", "Text\n"],
    ["extra blank lines", "a\n\n\n\nb\n", "a\n\nb\n"],
  ];
  for (const [name, input, expected] of samples) {
    it(name, () => {
      expect(roundTrip(input)).toBe(expected);
    });
  }
});

describe("the document", () => {
  it("has the marks of the text", () => {
    const doc = parseMarkdown("A *b* **c**\n");
    expect(doc.content?.[0]?.content).toEqual([
      { type: "text", text: "A " },
      { type: "text", text: "b", marks: [{ type: "italic" }] },
      { type: "text", text: " " },
      { type: "text", text: "c", marks: [{ type: "bold" }] },
    ]);
  });

  it("has a footnote reference with the label as typed", () => {
    const doc = parseMarkdown("Text.[^note]\n\n[^note]: A note.\n");
    expect(doc.content?.[0]?.content?.[1]).toEqual({
      type: "footnoteReference",
      attrs: { label: "note" },
    });
    expect(doc.content?.[1]).toMatchObject({
      type: "footnoteDefinition",
      attrs: { label: "note" },
    });
  });

  it("has one empty paragraph for an empty text", () => {
    expect(parseMarkdown("")).toEqual({ type: "doc", content: [{ type: "paragraph" }] });
  });

  it("writes no empty paragraph", () => {
    const doc: DocNode = {
      type: "doc",
      content: [
        { type: "paragraph", content: [{ type: "text", text: "a" }] },
        { type: "paragraph" },
        { type: "paragraph" },
        { type: "paragraph", content: [{ type: "text", text: "b" }] },
      ],
    };
    expect(serializeMarkdown(doc)).toBe("a\n\nb\n");
  });

  it("moves the spaces out of the marks", () => {
    const doc: DocNode = {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [
            { type: "text", text: "a" },
            { type: "text", text: " bold ", marks: [{ type: "bold" }] },
            { type: "text", text: "b" },
          ],
        },
      ],
    };
    expect(serializeMarkdown(doc)).toBe("a **bold** b\n");
  });
});

// ---- the property test

const plainChars = [..."abcXYZ 019*_~[]()\\#>-+.<&!`'\"{}=:^|é日"];
const text = fc
  .array(fc.constantFrom(...plainChars), { minLength: 1, maxLength: 12 })
  .map((chars) => chars.join(""));
const word = fc
  .array(fc.constantFrom(..."abcXYZ019é日"), { minLength: 1, maxLength: 1 })
  .chain((edge) =>
    fc
      .array(fc.constantFrom(...plainChars), { maxLength: 8 })
      .map((middle) => `${edge[0]}${middle.join("")}${edge[0]}`),
  );

// CommonMark gives no way to close two different delimiters together before a
// letter (`~~*a*~~b`), so strike is generated alone or with no other mark.
const marksArb = fc.oneof(fc.subarray(["bold", "italic"]), fc.constant(["strike"]));

// A paragraph does not start or end with space or a break, and a space after a
// break is dropped when the text is read, so the generator never makes them.
function tidy(nodes: DocNode[]): DocNode[] {
  const out: DocNode[] = [];
  for (const node of nodes) {
    const previous = out[out.length - 1];
    if (node.type === "hardBreak" && (previous === undefined || previous.type === "hardBreak"))
      continue;
    const afterBreak = previous === undefined || previous.type === "hardBreak";
    if (node.type === "text") {
      const text = afterBreak ? (node.text ?? "").trimStart() : (node.text ?? "");
      if (text !== "") out.push({ ...node, text });
    } else {
      out.push(node);
    }
  }
  for (;;) {
    const last = out[out.length - 1];
    if (last?.type === "hardBreak") {
      out.pop();
    } else if (last?.type === "text") {
      last.text = (last.text ?? "").trimEnd();
      if (last.text !== "") break;
      out.pop();
    } else {
      break;
    }
  }
  return out;
}

const inlineArb = fc
  .array(
    fc.oneof(
      { weight: 6, arbitrary: text.map((t) => ({ kind: "plain" as const, t })) },
      {
        weight: 4,
        arbitrary: fc.tuple(word, marksArb).map(([t, m]) => ({ kind: "marked" as const, t, m })),
      },
      {
        weight: 1,
        arbitrary: fc
          .constantFrom("a", "1", "note")
          .map((label) => ({ kind: "note" as const, label })),
      },
      { weight: 1, arbitrary: fc.constant({ kind: "break" as const }) },
    ),
    { minLength: 1, maxLength: 6 },
  )
  .map((parts): DocNode[] => {
    const nodes: DocNode[] = [];
    for (const [index, part] of parts.entries()) {
      if (part.kind === "plain") {
        nodes.push({ type: "text", text: part.t });
      } else if (part.kind === "marked") {
        nodes.push({
          type: "text",
          text: part.t,
          ...(part.m.length > 0 ? { marks: part.m.map((type) => ({ type })) } : {}),
        });
      } else if (part.kind === "note") {
        nodes.push({ type: "footnoteReference", attrs: { label: part.label } });
      } else if (index > 0 && index < parts.length - 1) {
        nodes.push({ type: "hardBreak" });
      }
    }
    return tidy(nodes);
  })
  .filter((nodes) => nodes.length > 0);

const paragraphArb = inlineArb.map((content): DocNode => ({ type: "paragraph", content }));
const noBreaks = (nodes: DocNode[]) => nodes.filter((node) => node.type !== "hardBreak");
const headingArb = fc
  .tuple(fc.integer({ min: 1, max: 6 }), inlineArb)
  .map(
    ([level, content]): DocNode => ({
      type: "heading",
      attrs: { level },
      content: tidy(noBreaks(content)),
    }),
  )
  .filter((node) => (node.content ?? []).length > 0);
const flatItemArb: fc.Arbitrary<DocNode> = paragraphArb.map((paragraph) => ({
  type: "listItem",
  content: [paragraph],
}));
const itemArb = (nested: fc.Arbitrary<DocNode>): fc.Arbitrary<DocNode> =>
  fc
    .tuple(paragraphArb, nested)
    .map(([paragraph, inner]) => ({ type: "listItem", content: [paragraph, inner] }));
const flatListArb: fc.Arbitrary<DocNode> = fc.oneof(
  fc
    .array(flatItemArb, { minLength: 1, maxLength: 3 })
    .map((content) => ({ type: "bulletList", content })),
  fc
    .array(flatItemArb, { minLength: 1, maxLength: 3 })
    .map((content) => ({ type: "orderedList", attrs: { start: 1 }, content })),
);
const mixedItemArb = fc.oneof(flatItemArb, itemArb(flatListArb));
const listArb: fc.Arbitrary<DocNode> = fc.oneof(
  fc
    .array(mixedItemArb, { minLength: 1, maxLength: 3 })
    .map((content) => ({ type: "bulletList", content })),
  fc
    .tuple(fc.integer({ min: 1, max: 20 }), fc.array(mixedItemArb, { minLength: 1, maxLength: 3 }))
    .map(([start, content]) => ({ type: "orderedList", attrs: { start }, content })),
);
const quoteArb = fc
  .array(fc.oneof(paragraphArb, listArb), { minLength: 1, maxLength: 3 })
  .map((content): DocNode => ({ type: "blockquote", content }));
const blockArb = fc.oneof(
  { weight: 6, arbitrary: paragraphArb },
  { weight: 2, arbitrary: headingArb },
  { weight: 2, arbitrary: listArb },
  { weight: 1, arbitrary: quoteArb },
  { weight: 1, arbitrary: fc.constant({ type: "horizontalRule" } as DocNode) },
);
const LABELS = ["a", "1", "note"];
const withoutNotes = (nodes: DocNode[]) =>
  tidy(noBreaks(nodes).filter((node) => node.type !== "footnoteReference"));
const bodiesArb = fc.tuple(
  ...LABELS.map(() => inlineArb.map(withoutNotes).filter((nodes) => nodes.length > 0)),
);

function referencedLabels(node: DocNode, found: Set<string>): void {
  if (node.type === "footnoteReference") found.add(String(node.attrs?.label));
  for (const child of node.content ?? []) referencedLabels(child, found);
}

// A reference without a definition is read back as text, so every label that
// the blocks use gets a definition at the end of the document.
const docArb = fc
  .tuple(fc.array(blockArb, { minLength: 1, maxLength: 5 }), bodiesArb)
  .map(([blocks, bodies]): DocNode => {
    const found = new Set<string>();
    for (const block of blocks) referencedLabels(block, found);
    const definitions = LABELS.flatMap((label, index): DocNode[] =>
      found.has(label)
        ? [{ type: "footnoteDefinition", attrs: { label }, content: bodies[index] }]
        : [],
    );
    return { type: "doc", content: [...blocks, ...definitions] };
  });

function canonical(node: DocNode): DocNode {
  if (node.type === "text") return node;
  const children = node.content;
  if (!children) return node;
  const content = ["paragraph", "heading", "footnoteDefinition"].includes(node.type)
    ? canonicalInline(children)
    : children.filter((child) => !(child.type === "paragraph" && !child.content)).map(canonical);
  return { ...node, content };
}

describe("any document", () => {
  it("is written in a form that does not change when it is read and written again", () => {
    fc.assert(
      fc.property(docArb, (doc) => {
        const markdown = serializeMarkdown(doc);
        expect(serializeMarkdown(parseMarkdown(markdown))).toBe(markdown);
      }),
      { numRuns: 1500 },
    );
  });

  it("is read back as the same document", () => {
    fc.assert(
      fc.property(docArb, (doc) => {
        const markdown = serializeMarkdown(doc);
        expect(canonical(parseMarkdown(markdown)), markdown).toEqual(canonical(doc));
      }),
      { numRuns: 1500 },
    );
  });
});

describe("text that looks like block syntax", () => {
  const paragraph = (...content: DocNode[]): DocNode => ({ type: "paragraph", content });
  const text = (value: string): DocNode => ({ type: "text", text: value });
  const roundTrip = (doc: DocNode) => parseMarkdown(serializeMarkdown(doc));

  it("stays text at the end of a heading", () => {
    const doc: DocNode = {
      type: "doc",
      content: [{ type: "heading", attrs: { level: 1 }, content: [text("##")] }],
    };
    expect(roundTrip(doc)).toEqual(doc);
  });

  it("stays text on a line of dashes after a line break", () => {
    const doc: DocNode = {
      type: "doc",
      content: [paragraph(text("a"), { type: "hardBreak" }, text("-:"))],
    };
    expect(roundTrip(doc)).toEqual(doc);
  });

  it("stays text when two dashes open a list item", () => {
    const doc: DocNode = {
      type: "doc",
      content: [
        {
          type: "bulletList",
          content: [
            {
              type: "listItem",
              content: [
                paragraph(text("--")),
                {
                  type: "bulletList",
                  content: [{ type: "listItem", content: [paragraph(text("a"))] }],
                },
              ],
            },
          ],
        },
      ],
    };
    expect(roundTrip(doc)).toEqual(doc);
  });
});
