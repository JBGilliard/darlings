# Darlings

*Kill your darlings. We keep the bodies.*

Darlings is a free, open-source writing app for long-form work: novels, nonfiction books, theses and scripts. It aims to replace Scrivener and the stack of tools that writers use around it.

The idea is to treat a manuscript the way software treats source code. A writer gets open files, real history, a compiler, an index of every name and a review process. A writer never has to see Git, Markdown syntax or a terminal.

## Status

Darlings is pre-alpha. There is no installer yet. You can build the desktop app from source.

The app opens a project folder, or creates one. It has a binder with drag and drop, an editor with autosave, an inspector, word counts with targets, focus mode and keyboard shortcuts. History, compile and import are not in the app yet.

The format specification (version 0.1, draft) is in `spec/format.md`. The `darlings-format` crate reads, validates and writes projects. The Scrivener importer is not done.

## Principles

These principles are fixed. Every design decision follows them.

1. Your book is files you own. A project is a folder of plain-text scenes and a small manifest. A person without Darlings can read every word.
2. Never lose text. Every write is atomic, autosave is always on and history is automatic.
3. Sync cannot corrupt. One file holds one scene. Any folder sync service is safe, also when two machines have the same project open.
4. Simple on day one, deep on day 100. New users see a binder and an editor. Advanced features stay hidden until the user asks for them.
5. Fast at 500,000 words. A project of that size opens in under 2 seconds. A keystroke paints in under 16 milliseconds.
6. No AI in the core, no telemetry and no network calls unless the user starts an action that needs the network.
7. Mac, Windows and Linux ship together. Mobile comes later.
8. Word is the common format of the trade. Darlings reads and writes .docx files, with tracked changes and comments mapped back onto scenes.

## Build

You can build the app and run the checks of the repository.

Install these tools first:

- [rustup](https://rustup.rs/)
- [just](https://github.com/casey/just)
- [Node.js](https://nodejs.org/) and [pnpm](https://pnpm.io/)
- [GitHub CLI](https://cli.github.com/) (only to manage labels and issues)

Then run these commands:

```
just setup
just check
```

`just check` runs all the checks that CI runs.

To run the app with hot reload, use `just dev`. The window opens on the start screen. Choose a folder, or create a new project. To open a project from the command line, pass its folder as the first argument.

To measure the speed of a large project, use `just perf <folder>`. The recipe makes a synthetic project of 500,000 words in the folder and measures the open time, a save and a reorder.

## Contribute

Read [CONTRIBUTING.md](CONTRIBUTING.md) before you open a pull request. Every change starts from an issue. Every commit needs a DCO sign-off.

Report a security problem as [SECURITY.md](SECURITY.md) describes. Follow the [code of conduct](CODE_OF_CONDUCT.md) in all project spaces.

## Contributors

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tbody>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/JBGilliard"><img src="https://github.com/JBGilliard.png?s=100" width="100px;" alt="JB Gilliard"/><br /><sub><b>JB Gilliard</b></sub></a></td>
    </tr>
  </tbody>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->

This project follows the [all-contributors](https://allcontributors.org) specification. Contributions of any kind are welcome.

## License

The licenses depend on the part of the repository:

| Part | License |
|---|---|
| Format specification in `spec/` | [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice |
| `darlings-format` and `darlings-import` crates | [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice |
| All other crates and the app | [GPL-3.0-or-later](LICENSE) |

The format and the importer use permissive licenses so that other tools can read Darlings projects and import Scrivener projects.
