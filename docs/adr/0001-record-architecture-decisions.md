# 1. Record architecture decisions

- Status: accepted
- Date: 2026-12-07

## Context

Darlings is an open-source project. Contributors join and leave. A future contributor will ask why a part of the project is as it is. The commit history does not answer this question well.

## Decision

Record each architecture decision in an Architecture Decision Record (ADR). Store ADRs in `docs/adr/`. Name each file `NNNN-short-title.md`. Number the files in order and never reuse a number.

Each ADR has these sections: Status, Date, Context, Decision, Alternatives and Consequences. Write ADRs in Simplified Technical English.

Write an ADR for each of these changes:

- A change to the technology stack.
- A decision that a future contributor would question.
- A decision in the format specification.

An accepted ADR is not edited, except to correct an error or to change its status. To reverse a decision, write a new ADR. Set the status of the old ADR to "superseded by NNNN".

## Alternatives

- Keep the reasons in pull request descriptions. Pull requests are hard to find and are not part of a checkout.
- Keep the reasons in a wiki. A wiki does not change with the code and has no review.

## Consequences

Each decision has a reviewed record that moves with the code. A contributor must spend a few minutes to write an ADR.
