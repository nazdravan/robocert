<div align="center">

<p align="center">
  <img src="assets/logo.png" alt="Robocert" width="130">
</p>

<img src="docs/assets/robocert-banner.png" alt="Robocert" />


**A learning environment for algorithms. Pupils write simple commands and the Robochert robot moves on the field in eight directions and draws colored lines.**

[![Licence](https://img.shields.io/badge/licence-GPL--3.0-3b82f6?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-B7410E?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
[![egui](https://img.shields.io/badge/UI-egui%20%2F%20eframe-EB8137?style=flat-square)](https://github.com/emilk/egui)
[![Windows](https://img.shields.io/badge/Windows-7%20%7C%2010%20%7C%2011-0078D6?style=flat-square&logo=windows&logoColor=white)](README.md#windows-7-32-și-64-de-biți)
[![Linux](https://img.shields.io/badge/Linux-AppImage-FCC624?style=flat-square&logo=linux&logoColor=black)](packaging/linux/)
[![macOS](https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Intel-000000?style=flat-square&logo=apple&logoColor=white)](README.md#macos)

[**Website**](https://nazdravan.github.io/robocert/en/) · [Quick start](#quick-start) · [The language](#the-language) · [The analyzer](#the-analyzer) · [Changes](CHANGELOG.en.md) · [Releases](../../releases) · [Issues](../../issues)

[Română](README.md) · **English** · [Русский](README.ru.md)

</div>

<br />

A **Rust** rewrite of the "Robocert" program ("Робочерт", version 1.10), used
in schools in Moldova. `.rbc` files from the old version open and run
unchanged, and programs saved here open in Robocert 1.10 too.

<img src="docs/assets/screenshot-en.png" alt="Robocert: the original example “Flower” after running" />

## Quick start

Ready-made packages are on the [Releases](../../releases) page: `.msi` and
portable `.zip` for Windows 10/11 (32 and 64 bit), a portable `.zip` for
Windows 7 and 8, AppImage, `.deb` and `.tar.gz` for Linux, and a universal
`.dmg` for macOS. The Romanian [README](README.md#pornire-rapidă) describes
each one in detail.

From source, with [Rust](https://rustup.rs) installed:

```sh
cargo run --release                 # start the app
cargo run --release -- program.rbc  # open a file directly
```

## What is new compared to the original

| | |
|---|---|
| **Interface** | light and dark theme; the interface in Romanian, Russian and English |
| **Editor** | line numbers, syntax highlighting, buttons that insert commands, suggestions while typing, auto-indent, formatting |
| **Execution** | smooth animation, the current line highlighted in the editor; step by step, pause, adjustable speed or instant |
| **Analyzer** | the program is checked while you type, with suggested fixes |
| **Languages** | keywords can be written in Romanian, Russian or English, with or without diacritics |
| **Files** | the program and the open tabs are kept between runs |

What the original had stays: several files in tabs, manual mode (with the
commands recorded into the editor), saving the field as a picture, the status
bar with `Line [0/1]` and `Border [0/1]`, the advanced commands panel.

## The language

A program has procedures (optional), then the algorithm between
`ALGORITHM BEGIN` and `ALGORITHM END`. One command per line; a line starting
with `*` is a comment.

| Command | What it does |
|---|---|
| `STEP` | one step forward, drawing a line in the current color |
| `JUMP` | one step forward without a line |
| `ROTATE 45` / `ROTATE 90` | clockwise turn |
| `COLOR=RED`, `COLOR+`, `COLOR-` | the line color: one of 16, the next or the previous one |
| `DESTROY` / `REBUILD` | the robot disappears / comes back; the program goes on |
| `CYCLE. EXECUTE N TIMES` … `END OF CYCLE` | repeat N times |
| `CYCLE. EXECUTE WHILE [NOT] condition` … `END OF CYCLE` | repeat while the condition holds |
| `CONDITION. IF [NOT] condition` / `THEN` … `ELSE` … `END OF CONDITION` | branching (`ELSE` is optional) |
| `PROCEDURE Name` … `END OF PROCEDURE` | defines a procedure (before the algorithm) |
| `EXECUTE Name` | calls the procedure |

Conditions: `BORDER` (the next step would leave the field) and `LINE` (there
is already a line or the border ahead). The robot starts in the top-left
corner facing right; the field is 16 × 20 cells by default. The full keyword
table in three languages is in the [Romanian README](README.md#cuvintele-cheie-în-trei-limbi).

## The analyzer

<img src="docs/assets/analizor-en.png" alt="The analyzer with errors and suggestions" />

The program is analyzed on every change. Misspelled words are underlined, the
**Problems** list shows every error and warning, and **Fix** replaces a
misspelled word or procedure name. A program with errors does not run;
warnings do not block it.

Where the old behavior was not documented, it was deduced from the original
examples: the robot starts at node (0, 0) facing east and turns clockwise;
cycles and conditions are matched **by text**, as in the original (in
`zigzag2.rbc` an `END OF CYCLE` inside `THEN` closes the outer cycle);
`DESTROY` hides the robot with a short animation and the program goes on.
Details in the [Romanian README](README.md#decizii-luate-acolo-unde-comportamentul-vechi-nu-era-documentat).

## Tests

```sh
cargo test
```

The tests check the language, the `.rbc` files, running every original example
(with the exact number of lines drawn) and the interface, clicking the real
buttons without a window.

## Licence

Robocert 2 is free software under the
[GNU General Public License v3](LICENSE) or, at your option, any later version
(`GPL-3.0-or-later`). Copyright © 2026 Nicolae Postica. Third-party parts are
listed in [NOTICE](NOTICE).
