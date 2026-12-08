# 21. Write atomically and check before overwrite

- Status: proposed
- Date: 2026-12-07

## Context

Text must never be lost. A program can stop at any time. A sync service can replace a file while the program edits it. A lock file does not help, because the sync service copies a lock file late.

## Decision

Write each file through a temporary file in the same folder, flush it, then rename it over the target. Before the rename, read the target again and compare its digest with the digest of the version that the program loaded. If the digests differ, merge and do not overwrite. Do not use lock files. Section 13.1 and section 13.2 define the steps.

## Alternatives

- Lock files. They do not work across a sync service.
- Write in place. A stop in the middle of a write leaves a damaged file.
- Last write wins. The text of the other device is lost.

## Consequences

A short time remains between the check and the rename. A change in that time makes the sync service produce a conflict copy, which the format handles. Each write costs one more read.
