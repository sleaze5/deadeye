# Deadeye

A native Windows app that shows a crosshair in the center of the monitor, above other windows. The user designs the crosshair in a settings window, saves it in profiles, and switches between them from the tray menu or with a shortcut. It does one thing and does it right: it is not an aim assistant, a game overlay with statistics, or a screen drawing tool, and it never touches the game.

## Project metadata

Use this metadata wherever the app needs it.

```yaml
displayName: Deadeye
name: Deadeye
description: A lightweight, customizable crosshair overlay for Windows.
url: https://github.com/sleaze5/deadeye
identifier: com.github.sleaze5.deadeye
license: MIT
copyright: Copyright (c) 2026 sleaze

author:
    displayName: sleaze
    username: sleaze5
    url: https://github.com/sleaze5

application:
    packageName: deadeye
    executableName: deadeye.exe
    dataDirectory: deadeye
```

## Technology stack

- Language: Rust, edition 2024, at the version that `rust-toolchain.toml` pins
- Workspace: one package, `deadeye`, with a library and the binary, and the `xtask` member
- Main process: `windows-sys` `0.101` for the overlay, the tray icon, the tray menu, and the shortcuts
- Settings window: GPUI `0.3`, the official crate of Zed, with no WebView, `image` `0.25` for the pictures of the crosshairs, and `async-channel` `2` for the messages of the main process
- Settings and messages: `serde` and `serde_json`
- Build: `winresource`, which embeds the Windows version resource from `src/metadata.rs` and the icon
- Font and icons of the UI: Geist and Lucide, in `assets/`, with their licenses
- Icon of the app: `resvg` and `ico` in `xtask`

Use this stack. Do not add a dependency when the stack can solve the problem. Justify a necessary addition in the change summary, and check its license as [CI_CD.md](./docs/CI_CD.md#dependencies) describes.

## Tasks

Run every project command through `cargo xtask <task>`. The `xtask` member defines the tasks. Do not run Clippy, rustfmt, or the tests directly.

- `check`: runs Clippy on all targets and treats every warning as an error. `check --fix` applies the Clippy fixes, then checks.
- `format`: formats the code. `format --check` fails when a file is not formatted.
- `test`: runs every test.
- `fix`: applies the Clippy fixes, formats, checks, and tests.
- `icon`: writes `assets/icon.ico` from `assets/icon.svg`.

A change is done when `cargo xtask fix` passes and you read the full output. Do not add or remove tasks unless the request requires it. If it does, state the pros and cons.

## Documentation

Read every document before you make a change. Each document owns one topic and links to the others instead of repeating them.

- [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md): modules, the two processes, errors, concurrency, persisted formats, and logging
- [docs/CI_CD.md](./docs/CI_CD.md): versions, workflows, releases, and dependencies
- [docs/CODE.md](./docs/CODE.md): self-documenting code, comments, naming, Rust rules, and tests
- [docs/DESIGN.md](./docs/DESIGN.md): UI principles, design standards, accessibility, and motion
- [docs/GIT.md](./docs/GIT.md): commits, branches, pull requests, issues, and merging
- [docs/OVERLAY.md](./docs/OVERLAY.md): the performance rules of the crosshair and the main process
- [docs/PLATFORM.md](./docs/PLATFORM.md): supported platforms, user-mode limits, Windows integration, and data storage
- [docs/WRITING.md](./docs/WRITING.md): all text, capitalization, the document format, and the glossary of terms and verbs

The documents give rules and point to the code. The code documents its own details, as [CODE.md](./docs/CODE.md#self-documenting-code) describes.

### Following the documentation

The documents are the law when you make a change, and strong suggestions when the user discusses one.

- When you make a change, follow every rule.
- When the user brainstorms, suggests an idea, or rethinks a part of the project, treat the rules as the current decisions, not as limits. Judge the idea on its merits. You may say which rule the idea would change, but never use a rule as a reason against the idea.
- The latest instruction of the user wins over a rule after the user confirms it. If an instruction conflicts with a rule, name the rule, list the benefits and trade-offs, and ask for confirmation before you make the change.

### Changing the documentation

Treat the documents as read-only. Change them only in these cases:

- Change `README.md` or `AGENTS.md` only when the user asks for a change to that file. `README.md` presents the project to users, and `AGENTS.md` is the entry point for agents.
- Change a rule in `docs/` only after the user confirms it. When the user confirms an instruction that conflicts with a rule, update the rule in the same change, so that the documents match the code. Tell the user which rule you will update before you change it.
- An editable list in `docs/` starts with the italic line "_Editable list: …_". When your change adds, removes, or renames a part that the list names, or makes an entry wrong, update the entry without confirmation. Change only entries, never a rule, and state each changed entry in the change summary.

## Priorities

If rules conflict, the earlier item wins.

1. The crosshair stays correct and in place, and never takes the focus or a click from the game.
2. The main process stays asleep and small.
3. The app stays user-mode and self-contained, and never touches another process.
4. The UI stays consistent, honest, and accessible.
5. Code stays in the correct module.
6. Code stays simple, readable, statically checked, and tested where a test can catch a real bug.

## Agents checklist

Before you change anything:

- [ ] You read every document in `docs/`.
- [ ] You read the code that you will change, its callers, and the closest existing pattern.
- [ ] You searched for a module, a function, or a task that already does the work.
- [ ] The request does not conflict with a rule. If it does, you asked for confirmation, as [Following the documentation](#following-the-documentation) describes.

After you change something:

- [ ] The change does only what the task asks, with no unrelated refactoring.
- [ ] The change passes the checklist of each document that applies: [Architecture](./docs/ARCHITECTURE.md#architecture-checklist), [CI/CD](./docs/CI_CD.md#cicd-checklist), [Code](./docs/CODE.md#code-checklist), [Design](./docs/DESIGN.md#design-checklist), [Git](./docs/GIT.md#git-checklist), [Overlay](./docs/OVERLAY.md#overlay-checklist), [Platform](./docs/PLATFORM.md#platform-checklist), and [Writing](./docs/WRITING.md#writing-checklist).
- [ ] `cargo xtask fix` passed, and you read the full output. A change with a failed or skipped step is not done.
- [ ] The change summary states what the documents ask you to state, such as a new dependency, a new design pattern, or a changed entry of an editable list.
- [ ] The change summary reports what you could not verify, such as behavior on Windows. A build for Windows on another system never proves that the app works there.
