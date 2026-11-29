<div align="center">

# 👻 SOKHO Phantom

**A harmless Windows prank / terminal show — "hacker movie" effects on your desktop.**

[![Rust](https://img.shields.io/badge/Rust-2024-ed6b3a?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/platform-Windows-0078d4?logo=windows&logoColor=white)](#-usage)
[![Version](https://img.shields.io/badge/version-2.0.0-2ea043)](#)
[![No network](https://img.shields.io/badge/network-none-8957e5)](#-safety)

[English](README.md) · [فارسی](README.fa.md)

</div>

---

> ⚠️ **This is a simulation, not malware.** It does not touch files, read data, open
> network connections, or run anything on your behalf. It only opens a green-on-black
> console that types fake "hacking" lines. The text itself says
> *"No actual system changes made."*

## ✨ What it does

- 🖥️ Spawns a separate PowerShell console with a green-on-black theme
- ⌨️ Types a cinematic message sequence character by character
- 🔁 Optionally re-runs every 15 minutes in the background
- 🚀 Optionally starts with Windows (per-user `HKCU\...\Run`)
- 🧹 One-command clean uninstall

## 🚀 Usage

```powershell
# one-shot show (does not install anything)
.\sokho-phantom.exe --run

# install: copy to %LOCALAPPDATA%\SOKHO-Phantom + add to startup
.\sokho-phantom.exe --install

# background loop (every 15 minutes)
.\sokho-phantom.exe --background

# remove everything: registry entry, files, startup script
.\sokho-phantom.exe --uninstall
```

Build from source:

```bash
cargo build --release
```

## 🧠 How it works

| Step | Detail |
|---|---|
| **Install** | Copies the exe to `%LOCALAPPDATA%\SOKHO-Phantom\` |
| **Launcher** | Writes `startup.vbs` so the console starts hidden |
| **Autostart** | Adds `SOKHOPhantom` to `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` |
| **Show** | Runs a PowerShell script that types 12 lines with random delays |
| **Loop** | `--background` sleeps 900 s and repeats |

No external dependencies — the crate is `std`-only.

## 🗂 Project layout

```
sokho-phantom/
├── src/main.rs     # install / uninstall / run / background
└── Cargo.toml
```

## 🛡 Safety

- **No network access** — the code never opens a socket.
- **No file access** outside its own `%LOCALAPPDATA%` folder.
- **No credential access, no keylogging, no screen capture.**
- **Fully reversible** — `--uninstall` deletes the registry value and the install folder.
- Some antivirus engines flag *any* program that writes a `Run` key. That is expected here;
  the source is 190 lines and readable in two minutes.

If you are not comfortable with a program that auto-starts, use `--run` only.

## 📄 License

No license file yet — consider adding one (MIT or Apache-2.0 are good defaults).
