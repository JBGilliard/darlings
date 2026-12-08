# 24. Version the format with major and minor numbers

- Status: proposed
- Date: 2026-12-07

## Context

The format will change. Older and newer applications will open the same project, for example on two devices. An application must not damage a project that it does not fully understand.

## Decision

Write `format_version` as `MAJOR.MINOR` in the manifest. A newer minor version only adds optional data, and an older application keeps unknown data. A newer major version is not written. While the major number is 0, each change of the minor number counts as a major change. A migration moves a project one version forward. It makes a snapshot first, is safe to run again, and writes the new version last. Section 14 defines the rules.

## Alternatives

- One integer for the version. It does not tell an application whether a change adds data or breaks it.
- No version, and detect the format from the files. Detection is fragile and does not allow a safe refusal.

## Consequences

Each format change needs a migration and a test. In version 0, a project that a newer application made opens only read-only in an older application.
