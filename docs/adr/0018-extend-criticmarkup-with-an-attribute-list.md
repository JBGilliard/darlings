# 18. Extend CriticMarkup with an attribute list

- Status: accepted
- Date: 2026-12-07

## Context

Comments and suggested changes must be in the text. A Word comment and a Word tracked change have an author and a time. The import of a .docx file must keep them. CriticMarkup has no place for them.

## Decision

Use five CriticMarkup elements. Allow an attribute list at the start of the content of all five elements, including a highlight. The attributes are `author`, `date`, `id`, `parent` and `resolved`. The last three map the threaded replies and the resolved state of a Word comment. Unknown attributes are kept. Content that starts with `{` is written after an empty list `{}`. Section 8 defines the syntax.

## Alternatives

- Write the metadata in a second comment after each element. A tool that does not know the extension shows a plain comment, but each comment needs two elements.
- Store the metadata in a separate file. The text stays pure CriticMarkup, but the link to the position breaks when the text changes.

## Consequences

A tool that does not know the extension shows the attribute list as text. The syntax must be tested against the CriticMarkup tools that writers use before version 1.0.
