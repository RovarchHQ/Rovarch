<div align="center">

<a href="https://github.com/RovarchHQ/Rovarch">
  <img src="assets/branding/rovarch-logo.png" width="160" alt="Rovarch" />
</a>

<p>&nbsp;</p>

**Linux Launcher for Roblox Player and Studio — Powered by Rovarch CORE**

[![Release](https://img.shields.io/github/v/release/RovarchHQ/Rovarch?style=flat&color=E5484D&label=Release)](https://github.com/RovarchHQ/Rovarch/releases/latest)
[![Rovarch CORE](https://img.shields.io/badge/Core-Rovarch_CORE-5865F2?style=flat)](https://github.com/RovarchHQ/rovarch-core)
[![Rust](https://img.shields.io/badge/Rust-GTK4_%26_libadwaita-1A2332?style=flat&logo=rust&logoColor=white)](./Cargo.toml)
[![License](https://img.shields.io/badge/License-GPL--3.0-1A2332?style=flat)](https://github.com/RovarchHQ/Rovarch/blob/main/LICENSE)

[Releases](https://github.com/RovarchHQ/Rovarch/releases) · [Repository](https://github.com/RovarchHQ/Rovarch) · [Rovarch CORE](https://github.com/RovarchHQ/rovarch-core)

</div>

---

## About

Rovarch is an independent Linux launcher designed to run Roblox Player and Studio natively on Linux through [Rovarch CORE](https://github.com/RovarchHQ/rovarch-core) (based on Rosemary).

Inside the launcher, the two products are presented as **Rovarch Play** (Roblox Player) and **Rovarch Studio** (Roblox Studio).

> [!NOTE]
> Rovarch is an independent, unofficial project. It is not affiliated with, endorsed by, or sponsored by Roblox Corporation.

## Install

Download `Rovarch-x86_64.AppImage` from the latest [release](https://github.com/RovarchHQ/Rovarch/releases), make it executable and run it:

```
chmod +x Rovarch-x86_64.AppImage
./Rovarch-x86_64.AppImage
```

Or install it to `~/.local/bin` and the app menu with:

```
curl -fsSL https://raw.githubusercontent.com/RovarchHQ/Rovarch/main/install.sh | bash
```

## Build from Source

Requirements: Git, Rust 1.85+, GTK4, gtk4-layer-shell, libadwaita, and clang (optional, for VR support).

```
git clone https://github.com/RovarchHQ/Rovarch.git
cd Rovarch
cargo build
```

## License

Rovarch is distributed under the [GNU General Public License v3.0](LICENSE).

---

<p align="center">
  © 2026 <a href="https://github.com/dratiux">Abdullah K.</a> • Released under the GPL-3.0 License
</p>
