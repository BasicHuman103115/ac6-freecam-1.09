# Porting notes: AC6 1.09.0.0

Target build:

- `armoredcore6.exe` file version `1.9.0.0`
- size `111,413,272` bytes
- SHA-256 `E003771E5548BCA91882C1D7DFE2DF3DE97CEE05C2C989D0C0E34B036EA610D6`

The game has ASLR disabled, so the addresses are absolute VAs with image base
`0x140000000`. A game update will change them.

## Hooks

| Hook | 1.09 address | How it was found |
| --- | --- | --- |
| `CSFlipperImp::Update` | `0x1403BCAE0` | Real function body (same 1.04 prologue; `delta_time` at `+0x268`). `0x14175F2D0` is an Arxan jump thunk and is not called directly. |
| `CSScaleformStep::STEP_UpdateB` | `0x1415F7640` | Function paired with the `STEP_UpdateB` name in the registration table at `0x1401D40B0`. `0x1415F7300` is the next table entry. |
| `Game.IsEnableDebugCamera` getter | `0x1460589E5` | Thunk that loads the UTF-16 string at `0x143B5A2D8`. |
| `POINTER_SOME_RANDOM_BASE` | `0x144E139A8` | Global loaded by the function at `0x140AF9700` (same shape as 1.04). |
| Camera address intercept | `0x14151ECE6` | AOB `48 8B 46 28 48 8D 55 B7 0F 28 40 10 0F 29 45 B7`; `RAX = [RSI+0x28]` is the render camera struct. |
| Camera write intercept | `0x1406BFEF6` | AOB `0F 28 43 10 0F 29 47 10 ... 0F 29 4F 40`; `RDI` is the render camera struct. |

## Camera method

This is the method used by ghostinthecamera's IGCS AC6 camera
(`ghostinthecamera/IGCS-GITC`, `Cameras/Armored Core 6`).

Camera struct layout:

- `+0x10`: 4x4 view matrix (row-major, translation in row 3)
- `+0x40`: camera position (also row 3 of the matrix)
- `+0x58`: FoV

The mod installs two mid-function hooks:

1. At `0x14151ECE6`, capture the camera struct pointer from `RAX`.
2. At `0x1406BFEF6`, if freecam is active and `RDI` is the captured camera
   struct, skip the game's matrix writes and write the mod's matrix instead.
   Otherwise, execute the original writes.

The mod's matrix is double-buffered: the camera thread writes the inactive
buffer and flips an index; the render hook reads the active buffer. This
avoids tearing a matrix while the render thread reads it.

Free-camera input is implemented in the camera thread:

- `IJKL`: move forward/back/left/right
- `U` / `O`: down/up
- arrow keys: yaw/pitch

The movement speed is multiplied by `SetCameraSpeedMultiplier` (`C` = 1x,
`8` = 10x).

## Failed experiments

These were tried and are **not** used:

- `CSDebugCamPad` constructor (`0x1464A611A`): never called in a mission, so
  the game does not create the debug-camera input pad in 1.09.
- `b+0xC4` camera distance override: the game overwrites it every frame.
- The five camera-speed vtable slots (`0x1416FCC90`..): never called in 1.09,
  so the original vswarte camera-speed hooks do not work.
- The freecam flag at `[[base]+0x20]+0x134` still switches the game to the
  debug camera view, but the matrix override works independently of it.

## Loader notes

- me3 0.11.0 defers native DLL loading until after Arxan unpacking
  (`schedule_after_arxan` in its log). This is the tested loading path.
- ModEngine2 2.1.0 loads `external_dlls` earlier and silently ignores entries
  that do not end in `.dll`. Always use `ac6_freecam.dll`, not `ac6_freecam`.
- The hook byte checks assume the game is already unpacked. If the log contains
  `does not look like 1.09`, the loader injected the DLL too early or the game
  version is not 1.09.0.0.

## Build

```powershell
rustup toolchain install nightly-x86_64-pc-windows-gnu
$env:CARGO_TARGET_DIR='C:\cargo-target\ac6-freecam'
cargo build --release
```

`CARGO_TARGET_DIR` must be an ASCII path; the GNU linker cannot handle
non-ASCII paths.

Output: `target/release/ac6_freecam.dll`.

## Test controls

- `F`: toggle freecam
- `H`: toggle HUD
- `T` + `1`/`5`/`0`/`P`: time control
- `C`/`8`: camera speed
- `IJKL` + `U/O` + arrow keys: free camera
