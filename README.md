# ARMORED CORE™ VI FIRES OF RUBICON™ free-cam (1.09 port)

[![build](https://github.com/BasicHuman103115/ac6-freecam-1.09/actions/workflows/rust.yml/badge.svg)](https://github.com/BasicHuman103115/ac6-freecam-1.09/actions/workflows/rust.yml)

A port of [vswarte/ac6-freecam](https://github.com/vswarte/ac6-freecam)
v0.0.3 (AC6 1.06.1) to **ARMORED CORE VI FIRES OF RUBICON 1.09.0.0** on
PC / Steam.

It re-enables the game's developer free camera, adds HUD and time-control
hotkeys, and implements free-camera movement through the game's render camera
struct — the same technique used by ghostinthecamera's IGCS AC6 camera.

> **Offline only.** Disable EAC and never use this online. The mod is
> version-specific: a game update will break the hardcoded addresses.

## Features

- Free camera: `I/J/K/L` move, `U/O` down/up, arrow keys rotate.
- HUD toggle.
- Time control (slow down, speed up, near-stop).
- Free camera movement/rotation speed multiplier.

## Requirements

- ARMORED CORE VI 1.09.0.0 (PC / Steam).
- EAC disabled and offline play only.
- A mod loader: me3 (recommended) or ModEngine2.

## Download

Download the latest `ac6-freecam-1.09.zip` from the
[releases page](https://github.com/BasicHuman103115/ac6-freecam-1.09/releases/latest).
The zip contains the DLL, `freecam.toml`, the launcher and the documentation.

## Installation

### me3 / ModEngine3 (recommended)

me3 defers native DLL loading until after Arxan unpacking, which is the tested
loading path.

1. Copy `ac6_freecam.dll` to a folder of your choice.
2. Copy `freecam.toml` to the game directory (the folder containing
   `armoredcore6.exe`).
3. Launch the game:

   ```bat
   me3.exe launch -g armoredcore6 -n "C:\path\to\ac6_freecam.dll" --online false
   ```

   A ready-to-use launcher is included in the release zip as
   `launch-me3.bat`.

### ModEngine2

1. Put `ac6_freecam.dll` in the folder that contains
   `config_armoredcore6.toml`.
2. Add it to `external_dlls` **with the `.dll` extension**:

   ```toml
   external_dlls = ["ac6_freecam.dll"]
   ```

   ModEngine2 2.1.0 silently skips entries that do not end in `.dll`.
3. Copy `freecam.toml` to the game directory. If your launcher starts the game
   with a different working directory, put a copy there too.
4. Launch `launchmod_armoredcore6.bat`.

## Hotkeys

The hotkeys are configured in `freecam.toml`:

| Key | Command |
| --- | --- |
| `F` | Toggle free camera |
| `H` | Toggle HUD |
| `T` | Toggle time control |
| `1` / `5` / `0` / `P` | Time multiplier (10% / 50% / 100% / 0.001%) |
| `C` / `8` | Free camera speed (1x / 10x) |

The free camera itself is controlled by fixed keys:

| Key | Action |
| --- | --- |
| `I` / `K` | Forward / backward |
| `J` / `L` | Left / right |
| `O` / `U` | Up / down |
| `←` / `→` | Yaw left / right |
| `↑` / `↓` | Pitch up / down |

## Configuration

The mod reads `./freecam.toml` relative to the game process working directory.
With me3 and ModEngine2 this is normally the game directory
(`...\ARMORED CORE VI FIRES OF RUBICON\Game`).

Each entry maps a key name to a command:

```toml
[[keybinds]]
key = "F"
[keybinds.command]
command = "ToggleFreecam"
```

Valid key names are listed in [`docs/KEY-NAMES.txt`](docs/KEY-NAMES.txt).
Invalid names make keybind setup fail; use the exact names from the list.

## Troubleshooting

- **`F` does nothing and there is no log.** Check
  `logs/ac6_freecam.log`. If the file does not exist, the DLL was not loaded.
  Under ModEngine2, make sure the `external_dlls` entry ends in `.dll`.
- **`does not look like 1.09` in the log.** The game is not 1.09.0.0, or the
  DLL was loaded before Arxan unpacking. me3 defers loading until after
  unpacking; use me3 if ModEngine2 fails here.
- **Freecam toggles but the camera does not move.** The log should contain
  `camera override enabled`. Use `IJKL` and `U/O` (not WASD), and press `F`
  while in-game rather than in a menu.
- **HUD or time-control hotkey does nothing.** Check the `freecam.toml` in the
  working directory and the log for configuration errors.
- **Never use this online.** EAC must be disabled.

## Building

The mod uses `retour`'s static detours, which require nightly Rust. The tested
build uses the GNU toolchain.

```powershell
rustup toolchain install nightly-x86_64-pc-windows-gnu
cargo build --release
```

The repository's `rust-toolchain.toml` selects
`nightly-x86_64-pc-windows-gnu`, and `Cargo.lock` is committed for
reproducible builds.

`CARGO_TARGET_DIR` must be an ASCII path; the GNU linker cannot handle
non-ASCII paths (for example a Chinese desktop path):

```powershell
$env:CARGO_TARGET_DIR='C:\cargo-target\ac6-freecam'
cargo build --release
```

Output: `target\release\ac6_freecam.dll`.

GitHub Actions builds the DLL on every push and uploads it as the
`ac6_freecam.dll` artifact. A tag such as `v0.1.0` also publishes a release zip
containing the DLL, `freecam.toml`, the launcher and the notices.

## Repository layout

```text
src/
  lib.rs                  hooks and free-camera input
  game.rs                 1.09 addresses and the camera struct
  config.rs               freecam.toml parsing
  input.rs                key names and Win32 key state
  util.rs
docs/
  PORTING-1.09.md         addresses, AOBs, camera layout, failed experiments
  KEY-NAMES.txt           valid names for freecam.toml
  PUBLISHING.md           GitHub init/push/release checklist
packaging/
  launch-me3.bat          example me3 launcher
  README.txt              distribution readme
freecam.toml              default hotkeys
.github/workflows/rust.yml
Cargo.toml / Cargo.lock
dist/                     local-only ready-to-use folder (git-ignored)
```

## Version support

Only **1.09.0.0** is supported. The mod uses hardcoded addresses and byte
checks; a game update requires re-porting. See
[`docs/PORTING-1.09.md`](docs/PORTING-1.09.md) for the technical details.

## Credits

- Original mod: [vswarte/ac6-freecam](https://github.com/vswarte/ac6-freecam)
  (v0.0.3, AC6 1.06.1).
- Camera movement method:
  [ghostinthecamera/IGCS-GITC](https://github.com/ghostinthecamera/IGCS-GITC),
  `Cameras/Armored Core 6`.
- IGCS framework: Frans Bouma,
  [InjectableGenericCameraSystem](https://github.com/FransBouma/InjectableGenericCameraSystem)
  (BSD-2-Clause).

See [`NOTICE.md`](NOTICE.md) for details.

## License status

The upstream `ac6-freecam` repository is archived and does not contain a
license file. This port preserves the upstream attribution but does not grant
a license for the upstream code. The IGCS-derived camera method is
BSD-2-Clause. Do not redistribute this port commercially without checking the
terms of the original projects.
