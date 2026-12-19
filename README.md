<div align="center">

```
__        ___            ____               _
\ \      / / |__  _   _ / ___|_ __ __ _ ___| |__
 \ \ /\ / /| '_ \| | | | |   | '__/ _` / __| '_ \
  \ V  V / | | | | |_| | |___| | | (_| \__ \ | | |
   \_/\_/  |_| |_|\__, |\____|_|  \__,_|___/_| |_|
                  |___/
```

### Why did my PC crash?

WhyCrash reads your Windows event logs and crash dumps, then explains blue screens, sudden shutdowns, freezes and app crashes in plain language, with clear steps to fix them.

**English** · [Türkçe](i18n/README.tr.md) · [Deutsch](i18n/README.de.md) · [Español](i18n/README.es.md) · [Français](i18n/README.fr.md) · [Português](i18n/README.pt.md) · [Русский](i18n/README.ru.md) · [简体中文](i18n/README.zh.md)

[![CI](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml/badge.svg)](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/hhasanguclu/whycrash)](https://github.com/hhasanguclu/whycrash/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

**[Download for Windows](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Website](https://hhasanguclu.github.io/whycrash/?lang=en)

<img src="assets/en-overview.svg" alt="WhyCrash" width="900">

</div>

## What it finds

- **Blue screens, decoded.** Every stop code (like VIDEO_TDR_FAILURE or IRQL_NOT_LESS_OR_EQUAL) is explained in plain words, with the likely cause and what to do.
- **Sudden shutdowns and freezes.** Tells a power cut apart from a frozen PC that was switched off with the power button, and points to the usual suspects.
- **Graphics driver problems.** Connects display driver resets, graphics blue screens and game crashes into one finding, and names the vendor: NVIDIA, AMD or Intel.
- **App crashes that repeat.** Groups crashes by program and by faulting module, and spots when many programs fail in the same place, a sign of a system-wide problem.
- **Early hardware warnings.** Shows corrected hardware (WHEA) errors and disk errors before they turn into crashes or lost files.
- **A report you can share.** Save or copy a clean text report to send to a friend, a forum or a repair shop. JSON output is there for scripts.

## How it works

1. **Download and run.** Download whycrash.exe and double-click it, or run it from Windows Terminal. Nothing to install.
2. **It reads, it never changes.** WhyCrash reads the System and Application event logs and the headers of crash dump files. It changes nothing and sends nothing.
3. **Read the findings.** The most serious patterns come first. Open one to see what happened, the likely cause, and numbered steps to fix it.

## Download

Get the latest whycrash.exe for 64-bit Windows 10 or 11. **[whycrash.exe](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [All releases](https://github.com/hhasanguclu/whycrash/releases)

> Windows SmartScreen may warn about a new, unsigned program. Click "More info" and then "Run anyway". The source code is public, and every release is built by GitHub Actions.

## Usage

```bat
whycrash                          :: open the interactive view
whycrash --demo                   :: try it with sample data
whycrash report --days 90 --lang tr  :: print a report for the last 90 days, in Turkish
whycrash report --json --out r.json
whycrash --ascii --no-color       :: JSON for scripts, plain ASCII for old consoles
```

## Keys

| | |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> · <kbd>j</kbd> <kbd>k</kbd> | Move in a list |
| <kbd>Enter</kbd> | Open details |
| <kbd>Tab</kbd> · <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | Switch screen |
| <kbd>P</kbd> | Period: 7, 30, 90, 365 days |
| <kbd>←</kbd> <kbd>→</kbd> · <kbd>F</kbd> | Filter events |
| <kbd>/</kbd> | Search |
| <kbd>E</kbd> · <kbd>C</kbd> | Save or copy the report |
| <kbd>L</kbd> | Language |
| <kbd>?</kbd> · <kbd>Q</kbd> | Help · Quit |

## Screenshots

<table><tr><td><img src="assets/en-events.svg" alt="Events"></td><td><img src="assets/en-detail.svg" alt="Details"></td></tr></table>

## What it reads

- **System log:** blue screens (Kernel-Power 41, BugCheck 1001), sudden shutdowns, display driver resets (4101), hardware errors (WHEA-Logger), disk and file system errors.
- **Application log:** program crashes (1000), .NET crashes (1026) and frozen programs (1002).
- **Crash dumps:** only the header of files in `C:\Windows\Minidump` (stop code and parameters). Reading them needs administrator rights; everything else works without.

## Privacy

WhyCrash works fully offline. It never connects to the internet, never changes your system and never collects data. A report is only saved when you press E.

## Questions

<details><summary><b>Is it safe to run?</b></summary>

Yes. WhyCrash only reads logs. It does not install drivers, change settings, clean the registry or connect to the internet.

</details>

<details><summary><b>Do I need administrator rights?</b></summary>

No. Without them WhyCrash still reads the event logs. With them it can also read crash dump files for extra detail.

</details>

<details><summary><b>Will it fix my PC?</b></summary>

It tells you what went wrong and what to do, step by step. You stay in control of every change.

</details>

<details><summary><b>Which languages are supported?</b></summary>

English, Türkçe, Deutsch, Español, Français, Português, Русский and 简体中文. WhyCrash follows your Windows language; press L to switch.

</details>

<details><summary><b>The window looks broken. What can I do?</b></summary>

Use Windows Terminal for the best result. On old consoles or fonts, start it with --ascii.

</details>

## Build from source

You need [Rust](https://rustup.rs) 1.88 or newer.

```sh
git clone https://github.com/hhasanguclu/whycrash
cd whycrash
cargo test
cargo run --release -- --demo
```

Tests and the demo run on any system; reading real logs needs Windows. `cargo install --git https://github.com/hhasanguclu/whycrash`

## Help translate

All texts live in one file per language in [`locales/`](locales). Copy `en.toml`, translate the values, add the language to `LANGS` in `src/i18n.rs` and run `cargo test`: the tests check that every key and placeholder is there.

## License

MIT. See [LICENSE](LICENSE).

<sub>WhyCrash is an independent project and is not affiliated with Microsoft.</sub>
