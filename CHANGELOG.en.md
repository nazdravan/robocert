# Changelog

[Română](CHANGELOG.md) · **English** · [Русский](CHANGELOG.ru.md)

Notable changes in each version. Versions follow
[Semantic Versioning](https://semver.org/).

## [2.1.1] — 2026-12-28

### Changed

- The examples in the menu and in the packages are formatted: cycles, conditions
  and procedures are indented. They draw exactly as before.

### Fixed

- The "Zigzag 2" example now finishes normally on the 16 × 20 field. Until now,
  after completing the drawing, the robot tried to leave the field and an error
  appeared.

## [2.1.0] — 2026-12-28

### Changed

- The robot has been redrawn: a flying robot with eyes, blue arms and two
  engines whose flames flicker while it moves. The lamp on its back still shows
  the pen color.
- When it leaves the field, the robot turns red, with X-shaped eyes and its
  engines off.
- In the dark theme the robot has a light outline and is easier to see.
- A new application icon: the robot's face on a blue background. It stays
  recognizable at small sizes.
- The examples in the menu open in the interface language: the commands, the
  title and the name in the menu. In Russian they remain exactly the originals.

## [2.0.0] — 2026-11-17

The first version rewritten in Rust after the "Robocert" 1.10 program. `.rbc`
files from the old version open and run unchanged, and programs saved here
open in Robocert 1.10 too.

- The original language: `STEP`, `JUMP`, `ROTATE 45` / `ROTATE 90`, `COLOR`
  (16 colors), `DESTROY` / `REBUILD`, cycles, conditions and procedures.
  Keywords can be written in Romanian, Russian or English, with or without
  diacritics.
- An editor with line numbers, syntax highlighting, buttons that insert
  commands, suggestions while you type, automatic indentation and
  **Format**.
- The analyzer checks the program while you type and suggests fixes.
- Animated execution with the current line highlighted; step by step, pause,
  adjustable speed or instant.
- Several files open in tabs, manual mode with algorithm recording, saving the
  field as a picture and the status bar with Line and Border, as in the
  original.
- Light and dark theme; the interface in Romanian, Russian and English.
- The **Check for updates** button in Settings.
- Packages for Windows (including Windows 7), Linux and macOS.

[2.1.1]: https://github.com/nazdravan/robocert/releases/tag/v2.1.1
[2.1.0]: https://github.com/nazdravan/robocert/releases/tag/v2.1.0
[2.0.0]: https://github.com/nazdravan/robocert/releases/tag/v2.0.0
