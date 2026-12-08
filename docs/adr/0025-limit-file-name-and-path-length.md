# 25. Limit file name and path length

- Status: accepted
- Date: 2026-12-07

## Context

Windows limits a path to 260 characters unless the user changes a setting. Some file systems return a name in Unicode form NFD, and some treat names that differ only in case as the same name. A project must work on Mac, Windows and Linux.

## Decision

Write names in NFC. Limit the slug to 64 bytes and a path inside the project to 128 UTF-16 code units. Use only letters, marks, numbers and hyphens in a slug. Avoid the reserved names of Windows and the forbidden characters. A consumer converts the names that it reads to NFC and reads longer paths. Section 11 defines the rules.

## Alternatives

- No limit. A project in a deep folder fails on Windows.
- A short limit of 64 for the whole path. The slug would be too short to read.

## Consequences

A long title gives a cut slug. The limit leaves about 130 characters for the path of the project folder. A project in OneDrive or in the Documents folder often uses a large part of the 260 characters before the project folder starts. The value can change in a later version.
