# 23. Keep the history directory private and isolated

- Status: accepted
- Date: 2026-12-07

## Context

History is a Git repository (ADR 0008). Some writers keep the project folder in their own Git repository. Darlings must not change that repository, and the repository of the user must not change the history of Darlings. The project folder can be synced, so a cache that a device writes must not be shared with another device.

## Decision

Keep the history of each device in `.darlings/history/<device-id>.git/` (ADR 0026). Open each directory by its path. Ignore `GIT_*` environment variables, user and system Git configuration, hooks, filters and signing. Build commits from trees, with no index and no working tree. Hide `.darlings/` from the repository of the user with a `.gitignore` file in it. Keep the cache in a folder for each device. Section 12 defines the rules.

## Alternatives

- Use the repository of the user. This changes the commits and the settings of the user.
- Keep the history outside the project folder. This breaks the rule that the project is a folder that can be copied with all its history.

## Consequences

The history can be read with any Git tool. ADR 0026 defines how devices share the history.
