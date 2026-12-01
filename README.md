# ReSync

A desktop app for syncing folders, for Windows, macOS and Linux.

Status: in development, no releases yet.

## Features

- Profiles: a pair of folders, the direction and the options of the sync, kept and run again in one click.
- One-way sync (mirror the source to the destination) or two-way sync, with conflicts shown when a file changed on
  both sides.
- Differences before the sync: a tree of what is added, replaced and deleted on each side; any part can be left
  out.
- Filters: folders, files and masks excluded from every sync, also added right from the differences.
- Deleted and replaced files go to the trash, to a versions folder of the profile, or are removed for good.
- A warning before a sync that deletes or replaces most of the files of a folder.

## Platforms

Built and tested on Windows x86_64. The macOS and Linux builds are not tested yet.

## Repository layout

| Path                 | Contents                                                                                                    |
| -------------------- | ----------------------------------------------------------------------------------------------------------- |
| `crates/resync-core` | The sync core: scan, compare, filters, profiles, sync; no UI                                                |
| `src-tauri`          | The desktop shell (Tauri 2): commands between the UI and the core                                           |
| `src`                | The UI (React + TypeScript): feature modules in `src/features`, each split into `domain`, `data` and `pres` |

## Building

| Tool    | Version                        |
| ------- | ------------------------------ |
| Rust    | 1.98.1 (`rust-toolchain.toml`) |
| Node.js | 22 (`.node-version`)           |

The system libraries Tauri needs on each platform are listed in the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev      # the app in development mode
npm run tauri build    # release build and installers
npm run check          # UI: types, lint, format, tests
cargo test             # the core and the shell
```

## Reporting a vulnerability

Please use [private vulnerability reporting](https://github.com/BigToEstDev/resync-app/security/advisories/new) on
GitHub, not a public issue.

## Contributing

Pull requests are not accepted. Bug reports and questions are welcome in
[issues](https://github.com/BigToEstDev/resync-app/issues).

## Licence

Copyright (C) 2026 BigToEstDev

This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public
License as published by the Free Software Foundation, version 3 (GPL-3.0-only).

This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied
warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

The full text is in [`LICENSE`](LICENSE).

The licence covers the code, not the name: "ReSync" and its logo are not licensed under the GPLv3. Forks are
welcome under their own name.
