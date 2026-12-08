# 9. Use Typst for PDF and print

- Status: accepted
- Date: 2026-12-07

## Context

Writers need print-ready PDF files in common trim sizes. Paid tools such as Vellum do this work today. The compile step must run on all three platforms without an installed LaTeX system.

## Decision

Embed Typst as a library in `darlings-export`. Make print presets as Typst templates.

## Alternatives

- LaTeX. The output is very good. A full installation is large and compile errors are hard for writers to understand.
- A web view print function. The result differs by platform and has weak control of page layout.
- Pandoc to PDF. It needs LaTeX or another engine.

## Consequences

Compile is fast, and it runs in the same process as the app. Typst is written in Rust. The project depends on the Typst library API, which changes between releases. Presets must pass the KDP upload checks before release.
