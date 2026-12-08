# Security policy

## Supported versions

Darlings is pre-alpha. No release exists. The `main` branch is the only supported version.

## Report a vulnerability

Do not open a public issue for a security problem. Use GitHub private vulnerability reporting instead:

1. Open the [Security tab](https://github.com/JBGilliard/darlings/security) of the repository.
2. Select "Report a vulnerability".
3. Describe the problem and the steps that show it.

The maintainer will acknowledge the report, work on a fix and agree a date of disclosure with you. Credit is given if you want it.

## What to report

Report any problem that lets an attacker do one of these things:

- Run code through a project file, an imported file or a compile preset.
- Read or write a file outside the project folder, for example through a path in an imported archive.
- Cause loss of manuscript text without a user action.
- Make the app contact a network without a user action.

A bug that has no security effect is not a vulnerability. Open a normal issue for it.

## Private manuscripts

Do not attach a real manuscript to a report. Describe the problem, or make a small project with synthetic text that shows it.
