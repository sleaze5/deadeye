# Overlay

This file gives the rules that keep the crosshair light: what the main process may do while the user plays, how it draws, and what may wake it. [ARCHITECTURE.md](./ARCHITECTURE.md) says which module owns the code, and [PLATFORM.md](./PLATFORM.md) covers the rest of the Windows integration.

A crosshair runs next to a game for hours. It must take no frame time, no processor time, and almost no memory. Every other goal of the app comes after this one.

## Two processes

- The main process shows the crosshair, the tray icon, and the tray menu, and runs the shortcuts. It runs for as long as the app runs.
- The settings process shows the settings window. The main process starts it when the user opens the settings, and it ends when the user closes the window. Windows then takes back all of its memory, also the graphics memory.
- Both processes are the same executable. The settings process starts with `--settings`.
- The main process never runs GPUI and never creates a graphics device. `build.rs` delays the load of each library that only the settings process needs, so the main process never loads them. When a dependency adds such a library, add it to that list.
- The main process may use the constants of the theme, because they compile to plain numbers.

## Drawing

- Draw the crosshair once, into a bitmap that is only as large as the crosshair, and pass it to Windows with `UpdateLayeredWindow`. Windows keeps the picture and composes it. The app keeps no copy.
- Draw the tray menu into its own bitmap while it is open, and free the bitmap and the fonts when it closes.
- Draw again only when the crosshair, its place, or its scale changed. Compare them before you draw.
- Never draw on a timer, for each frame, or with the graphics card.
- Never hook, inject into, or read another process. The overlay is a normal window, so the app does not touch the game.
- Render in the library, in `src/render.rs`, without Windows, so that the tests check the exact pixels.

## Sleeping

- The main thread sleeps in `GetMessageW` until Windows has a message for it. Nothing polls.
- A timer runs only while a change waits to be saved, and stops when it fires.
- The threads that talk to the settings process exist only while the settings window is open.
- Shortcuts use `RegisterHotKey`. Windows wakes the app only for a registered shortcut. A keyboard hook would run for each key press in the game, so never use one.
- When Windows changes the monitors or the scaling, place the crosshair again once.
- A window procedure only adds an event to the queue. The message loop follows the events, so no code runs inside another call.

## The window

- The overlay is a layered window that is always on top. Clicks pass through it, it never takes the focus, and it is not in the taskbar or in Alt+Tab.
- It is as small as the crosshair, so that Windows has less to compose.
- It cannot appear above a game in exclusive fullscreen, because Windows then composes no other window. Say so in the README, and do not work around it.

## Measuring

Measure a release build on Windows with the settings window closed. Each number is a limit, not a goal.

- Processor time: 0 ms in 60 seconds, as `Get-Process deadeye` shows it in `CPU` before and after.
- Threads that belong to the app: 1.
- Loaded libraries: no `d3d11.dll`, `dxgi.dll`, `dwrite.dll`, or `d3dcompiler_47.dll`, as `(Get-Process deadeye).Modules` shows them.

State the numbers in the change summary when a change touches the main process, or say that you could not measure them.

## Overlay checklist

- [ ] The main process runs no GPUI, creates no graphics device, and loads no library that only the settings process needs.
- [ ] Nothing in the main process polls, and no timer runs while no change waits to be saved.
- [ ] The crosshair is drawn only when it, its place, or its scale changed.
- [ ] No keyboard hook, no injection, and no access to another process exists.
- [ ] Clicks pass through the overlay, and it never takes the focus.
- [ ] The change summary gives the numbers of [Measuring](#measuring), or says that they were not measured.
