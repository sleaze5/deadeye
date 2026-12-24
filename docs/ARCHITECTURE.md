# Architecture

This file says which module owns which code, and gives the rules for errors, concurrency, persisted formats, and logging. [OVERLAY.md](./OVERLAY.md) gives the performance rules of the main process, [CODE.md](./CODE.md) says how to write the code, [PLATFORM.md](./PLATFORM.md) covers Windows integration and data storage, and [DESIGN.md](./DESIGN.md) covers the UI.

The library owns the crosshair, the profiles, the settings, and every action of the user. The binary shows them: the main process on the desktop, and the settings process in its window.

## Modules

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

- `src/lib.rs`: the library. It never imports GPUI or a window API.
    - `crosshair`: the bars, the dot, and the offset, with the range of each value.
    - `render`: the picture of a crosshair at a scale, enlarged for the preview, or as a silhouette for a list, and the edges of its bars.
    - `canvas`: a picture that the tray menu fills with rounded areas and crosshairs.
    - `profiles`: the saved crosshairs, with one file for each profile, and the versioned export format that imports one profile or all of them.
    - `settings`: persistence of the app settings, and the actions that a shortcut can run.
    - `shortcut`: a key combination, its text, and its key codes in Windows.
    - `controller`: every action of the user on the crosshair, the profiles, and the settings, and when to save them. It reaches the desktop through the `System` trait, which the main process, the simulation on other systems, and the tests implement.
    - `messages`: the messages between the two processes.
    - `history`: undo and redo.
    - `hsv`: the color model of the color picker.
    - `storage`: versioned JSON files with migrations, backups, and atomic writes, for `settings` and `profiles`, and the data directory.
    - `old_config`: the import of `config.json` from version 1.0.0.
    - `logging`: the log files in the data directory, and the panic hook that writes to them.
    - `metadata`: the identity constants of the project.
- `src/main.rs`: the start of either process.
- `src/platform.rs`: the text size of Windows, which both processes use.
- `src/main_process/`: the main process.
    - `settings_process.rs`: the start of the settings process, and the messages to and from it.
    - `windows/`: the implementation for Windows. `mod.rs` owns the message loop, the controller, and what each event does. `events.rs` is the queue of events. `overlay.rs` owns the window of the crosshair, `monitors.rs` the list of monitors with their scaling, `shortcuts.rs` the global shortcuts, `tray_icon.rs` the tray icon, `tray_menu.rs` and `tray_menu/painter.rs` the tray menu, `startup.rs` Start with Windows, `instance.rs` the single instance, and `native_window.rs` what the windows share.
    - `development.rs`: the main process on other systems, which only runs the settings window.
- `src/settings_window/`: the settings process, which is the only code that runs GPUI. [DESIGN.md](./DESIGN.md#building-blocks) lists its files.
- `build.rs`: embeds the icon and the version resource, and delays the load of the libraries that only the settings process needs.
- `tests/`: integration tests through the public interface of the library.
- `xtask/`: the task runner, and the generator of the icon.

## Module rules

- Give each module one capability and a small, explicit interface, so that a new feature has an obvious home.
- Point every dependency toward the more stable module: `crosshair` ← `render` and `canvas`, `profiles`, and `settings` ← `controller` ← the binary. A module uses only the modules to its left.
- Keep the library free of GPUI and of windows, so that the tests run on every system.
- Decide in the library, and show in the binary. The settings window holds only presentation and interaction state.
- Add a trait only when it has two implementations.
- A change to one module must not require changes to unrelated modules.

## The two processes

[OVERLAY.md](./OVERLAY.md#two-processes) says why the app has two processes.

- The main process owns the state and the files. The settings process never reads or writes a file of the app, except the log and the files that the user selects for Import and Export.
- The settings process sends a request for each action, and the main process answers with the full state. Each message is one line of JSON on the standard input or output.
- The settings window shows an edit at once and does not wait for the answer. Each request has a number, so that the window ignores a state that is older than its last edit.
- When one process ends, the other one notices the closed pipe. The settings process then ends too, and the main process saves the changes and runs the shortcuts again.
- A failure of the settings process never ends the main process, so the crosshair stays.

## Errors

- Give each error that the UI shows a `Display` text that is a complete sentence and tells the user what to do, as [WRITING.md](./WRITING.md#errors-and-notifications) describes.
- Keep internal causes, such as Windows error codes, out of the UI text. Write them to the log.
- A failure never hides the crosshair or changes a profile.
- When the selected monitor is not connected, show the crosshair on the primary monitor, and keep the selection.

## Concurrency

- One thread owns the state and the windows of each process. Another thread only passes messages to it.
- Never write to the settings process from the main thread, because a window that does not respond would stop the shortcuts.
- Bound every wait, retry, and poll with a timeout or a maximum count. Say in a comment why a retry or delay exists.

## Persisted formats

The settings, the profiles, and the export are the persisted formats.

- Every persisted format stores a format version. The module that owns the format owns its version constant and its migrations.
- To change a format, increase its version and add one migration for the previous version. A migration transforms the JSON object of one version into the JSON object of the next version.
- Name each key so that it says what the value is without the code, and end it with the unit where the value has one, such as `length_px` and `opacity_percent`.
- Store a switch as a boolean, a choice as the stable key of its option, such as `"rounded"`, and a color as `#RRGGBB`. A label of an option may change, but its key stays.
- When the app reads a file, give a missing field its default, and move a value outside its range to the nearest valid value. Replace a field with its default when it has the wrong type. Keep the other fields.
- Write every field, also when it has its default value, so that a file always shows every option.
- If a file cannot be read, is not valid JSON, has no version, or has a newer version, move it to `<name>.bak` and start from the defaults.
- Write a file atomically: write a temporary file, flush it, and rename it over the original.
- Save half a second after the last change, and before the app ends.

### Settings

Settings hold the app options: the selected profile, the monitor, the scaling, the shortcuts, and the background of the preview. Start with Windows is not in the file, because the registry is its only record.

### Profiles

A profile holds the bars, the dot, and the offset. The monitor, a shortcut, or another app option never goes into a profile, because a profile must work on any computer. The name of the profile is the name of its file.

## Logging

The `logging` module writes `app.log` in the data directory. A file that would grow beyond 1 MiB becomes `app.log.1`, which replaces the previous one.

- Log events, not states: a failure, and the result of an action that the user cannot see. Never log the same state again.
- Never log a path or the name of a profile, because they can contain the name of the user.
- Write log messages as [WRITING.md](./WRITING.md#logs) describes.

## Architecture checklist

- [ ] Each change is in the module that owns its capability, and the library imports no GPUI and no window API.
- [ ] Each dependency points toward the more stable module, and each trait has two implementations.
- [ ] Only the main process changes the state and writes the files.
- [ ] Each error that the UI shows is a complete sentence that tells the user what to do.
- [ ] No failure hides the crosshair or changes a profile.
- [ ] Each resource has one owner, and every wait has a bound.
- [ ] A changed persisted format has a new version and a migration for the previous version. Each write is atomic.
