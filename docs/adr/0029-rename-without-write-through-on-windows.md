# 29. Rename without write-through on Windows

- Status: accepted
- Date: 2026-12-08

## Context

Section 13.1 of the specification lists the steps of an atomic write. On Windows, step 4 uses `MoveFileExW` with `MOVEFILE_WRITE_THROUGH`. This flag makes the call return only after the system wrote the rename to the disk.

The standard library has no such call. `std::fs::rename` uses `MoveFileExW` with `MOVEFILE_REPLACE_EXISTING` and no write-through. A call with the flag needs `unsafe` code or a crate that wraps the Windows API. Every crate of the project forbids `unsafe` code, and a dependency for one flag is a cost that the benefit does not justify yet.

## Decision

On Windows, `darlings-format` flushes the temporary file with `sync_all` and then calls `std::fs::rename`. It does not use write-through. On Linux and macOS, it also flushes the folder.

The rename stays atomic. After a crash, the target is the old file or the new file, never a mix of the two. Only durability is weaker. After a power loss, the system can undo the last rename, and the user can lose the last autosave. The text of earlier saves is not at risk.

Accept this risk until real data loss shows that it matters. If a user reports a loss that this decision caused, replace the rename with a call that uses write-through.

## Alternatives

- Call `MoveFileExW` through `unsafe` code. This breaks the rule that no crate uses `unsafe`.
- Add `windows-sys` for one call. The dependency is large for one flag, and its calls are `unsafe` for the caller.
- Open the folder and flush it. Windows does not allow this for ordinary programs.

## Consequences

Windows has a weaker guarantee than Linux and macOS after a power loss. Section 13.1 now allows a producer to omit the flag, if it flushes the file before the rename. A lost autosave is the worst case.
