# 26. Keep one Git directory for each device

- Status: accepted
- Date: 2026-12-07

## Context

The history is a Git repository in `.darlings/` (ADR 0023). A sync service copies the project folder to many devices. Two devices can run at the same time. The files of one Git directory that more than one device writes cannot be merged by a sync service. These files are the branch references, `HEAD`, `config`, `packed-refs` and the pack files that `git gc` rewrites.

## Decision

Keep one Git directory for each device: `.darlings/history/<device-id>.git/`. The device ID is a ULID in the local configuration of the application, not in a file of the project. A device writes only to its own directory and opens the others read-only. No file has two writers.

A device never runs `gc`, `repack` or `prune` in the directory of another device. A reader accepts missing objects and partial packs, and it shows these snapshots as not yet synced. A device builds each commit from the files on the disk, without a working tree. A restore uses the atomic write of the format layer and never `git checkout`. Drafts are branches in the directory of each device. The combined history orders the snapshots of all devices by time. Section 12 defines the rules.

## Alternatives

- One shared Git directory, with a reference namespace for each device (`refs/devices/<device-id>/`). The maintainer rejected this option. The files `HEAD`, `config`, `packed-refs` and the pack files still have more than one writer. A `gc` on one device rewrites the packs of all devices.
- Keep the history on one device and exclude it from the sync. The other devices lose the history, and each sync service needs its own rule.

## Consequences

The sync service never makes a conflict copy of a file of the history. Each device stores its own copy of the objects, so the history uses more disk space for each device that writes it. A device reads the history of the others only as far as the sync service has copied it. The combined history shows the order of the snapshots by time, and it does not merge the lines of two devices.
