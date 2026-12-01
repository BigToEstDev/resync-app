# Changelog

All notable changes to ReSync are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2026-12-02

The first release.

### Added

- Profiles: a pair of folders, the direction and the options of the sync, kept and run again in one click; presets
  of the options.
- One-way sync (mirror the source to the destination) and two-way sync, with conflicts shown when a file changed on
  both sides.
- Differences before the sync: a tree of what is added, replaced and deleted on each side; any part can be left
  out.
- Filters: folders, files and masks excluded from every sync or from one profile, also added right from the
  differences.
- Deleted and replaced files go to the trash, to a versions folder of the profile, or are removed for good.
- A warning before a sync that deletes or replaces most of the files of a folder.
- Progress and cancel of a running sync.
- Settings: light and dark theme, English and Russian; "About" with the build, the license and the links.

[Unreleased]: https://github.com/BigToEstDev/resync-app/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/BigToEstDev/resync-app/releases/tag/v1.0.0
