# Platform

This file says which platforms the app supports, what the app may change in Windows, and where the app keeps its data. The rules in [ARCHITECTURE.md](./ARCHITECTURE.md) and [CODE.md](./CODE.md) also apply to Windows code. [OVERLAY.md](./OVERLAY.md) covers the window of the crosshair, and [CI_CD.md](./CI_CD.md) covers builds.

## Supported platforms

- Windows 10 version 1703 and later, and Windows 11, x64 only.
- Before you claim that the app supports a Windows version, verify that every dependency supports it.
- Linux only runs the settings window, for development. It has no crosshair, tray icon, or shortcuts, and it gets no release.

## User mode

The app runs in user mode and is self-contained.

- Run everything in user mode. The app needs no administrator rights.
- Do not run external utilities or scripts at runtime. The app starts only its own executable.
- Never open, read, or change another process, as [OVERLAY.md](./OVERLAY.md#drawing) says.
- Do not add cloud features, telemetry, or network requests.

## Single instance

One main process runs for each user session. A second start opens the settings of the running one, and then ends.

## Registry

The only persistent registry entry that the app may write is the per-user Run value for the opt-in Start with Windows setting. When the user moves the executable and starts it, the app updates the path of the value.

## Data storage

The app keeps its data in `%LOCALAPPDATA%\deadeye\`. The data directory is local, not roaming, because monitor names belong to one computer. Linux uses `$XDG_DATA_HOME/deadeye/`.

```text
settings.json
settings.json.bak   # A settings file that the app could not use
settings.json.tmp   # The temporary file of an atomic write
profiles\           # One file for each profile, named after it, with the same backup and temporary files
config.json.bak     # The file of version 1.0.0, after the app imported it
app.log             # The log
app.log.1           # The previous log, up to 1 MiB
```

- Resolve every data path through the `storage` module. Do not rely on the working directory.
- Validate every name from the user or a file before it becomes part of a path, so that no path leaves the data directory.

## Platform checklist

- [ ] The change runs in user mode, needs no administrator rights, and adds no external utility or script.
- [ ] The app opens no other process and makes no network request.
- [ ] The only persistent registry entry is the per-user Run value for Start with Windows.
- [ ] Every data path resolves through the `storage` module.
- [ ] Each name that becomes part of a path is validated, and no path leaves the data directory.
- [ ] Each claimed Windows version is verified against the dependencies.
