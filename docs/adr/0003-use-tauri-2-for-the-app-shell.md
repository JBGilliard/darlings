# 3. Use Tauri 2 for the app shell

- Status: accepted
- Date: 2026-12-07

## Context

The app needs a native window, file dialogs, a menu and an installer on Mac, Windows and Linux. The UI is web technology (see ADR 0004). The core is Rust (see ADR 0002). A mobile app will follow.

## Decision

Use Tauri 2 as the app shell. Each Tauri command is a thin call into `darlings-core`. The UI has no file system access. All project input and output goes through Tauri commands.

The bundle identifier is `io.github.jbgilliard.darlings`.

## Alternatives

- Electron. The ecosystem is large. Each app ships a copy of Chromium and Node.js, which makes the installer large. The core would need a native module.
- A native UI for each platform. The result is the best fit for each platform. It needs three UI code bases and three sets of skills.
- Qt. One code base, but the editor component for rich text and tracked changes is less mature than ProseMirror.

## Consequences

The Rust core runs in the same process as the shell. Installers are small. Tauri 2 supports iOS and Android, but its team says that the mobile developer experience is not complete. The system web view differs by platform: WebKit on Mac and Linux, WebView2 on Windows. The editor must be tested on all three.
