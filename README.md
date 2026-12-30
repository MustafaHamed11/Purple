<p align="center"><img src="docs/images/banner.svg" width="100%" alt="Purple: floating purple islands with clock, prayer times, apps and system meters"></p>

<h1 align="center">Purple</h1>

<p align="center"><b>A floating glass shell for Windows 11 — deep purple, widgets on screen, prayer times by location.</b></p>

<p align="center">
  <a href="https://github.com/MustafaHamed11/Purple/releases/latest"><b>Download</b></a> ·
  <a href="CHANGELOG.md">What's new</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

---

Purple replaces the Windows 11 taskbar with separated floating islands of dark purple glass:
your apps and a living centre pill, a clock-and-date widget, system meters, and a prayer-times
widget that finds where the computer is by itself. One file of about 4 MB, no installer needed,
no telemetry, and it does next to nothing while nothing happens.

## Highlights

- **Floating island bar** — taller chips with real gaps between them, squarer corners, deep
  purple glass (`#8b5cf6`) throughout, round app icons with badges and progress.
- **Widgets on screen by default**
  - Clock and date, two lines with seconds, calendar and weather on click.
  - **Prayer times** — next prayer and countdown on the bar, all six times (English and
    Arabic) on click. Location is automatic from Windows; times are calculated in the
    program (Umm al-Qura method), so they work offline.
  - CPU, memory, GPU and network meters with live curves.
  - Screen time, tray icons, virtual desktops and a show-desktop corner.
- **A pill that tells you things** — music, downloads, notifications, timers, clipboard codes,
  what your AI tools have left.
- **Start, search and Alt+Tab** rebuilt: folders, letters, fuzzy search over apps, files,
  settings and the web; window previews you can act on.
- **Quick settings, clipboard history (encrypted on disk), notification centre, calendar
  with a second (lunar) calendar, weather hour by hour.**
- **40 languages**, Arabic and Persian laid out right to left.
- **Your settings are yours** — they live in `%LOCALAPPDATA%\Purple`, survive every update
  (a `config.backup.toml` copy is kept), and can be exported to a file for another PC.
  Editing `config.toml` by hand is picked up at once.

## Install

1. Download `purple.exe` from the [latest release](https://github.com/MustafaHamed11/Purple/releases/latest).
2. Run it. Windows SmartScreen may warn because the file is unsigned — **More info → Run anyway**.
3. To keep it: **Settings → General → Install**. It lands in your programs, in Start and under
   Installed apps, and updates itself from this repository.

Try it safely first with `purple.exe --try`: it runs beside the Windows taskbar, hides nothing
and takes no keys. `purple.exe --restore` brings the Windows taskbar back at any time.

| Option | What it does |
| --- | --- |
| `--try` | Run beside the taskbar, change nothing |
| `--install` | Install to your programs with a shortcut |
| `--uninstall` | Remove Purple (settings only if you say so) |
| `--restore` | Bring back the Windows taskbar |
| `--quit` | Ask the running copy to leave |
| `--version` | Print the version |

Needs Windows 11, x64 or ARM64.

## Prayer times

<p align="center"><img src="docs/images/prayer.svg" width="420" alt="Prayer times panel: all six times in English and Arabic, next prayer highlighted"></p>

The prayer island asks Windows where the computer is (allow location access for desktop apps
the first time) and calculates Fajr, Sunrise, Dhuhr, Asr, Maghrib and Isha for that place —
Umm al-Qura reckoning: Fajr at 18.5°, Isha ninety minutes after Maghrib. No network, no
account, no city to type. Take the island off the bar in Settings and it stays off.

## Build from source

```powershell
cargo build --release -p purple-shell
cargo test --workspace
```

Rust stable, Windows 11. The result is a single `purple.exe` with no Visual C++ runtime
dependency.

## Credits and licence

Purple is built on [Smooth](https://github.com/fursonek/smooth) by fursonek and its
contributors, rebranded and rethemed with a new interface and the prayer-times widget.
Thank you to everyone who built the original.

Licensed under the [GNU General Public License v3.0](LICENSE), like the project it is based on.
