AC6 freecam 1.09 - ready-to-use package
=======================================

1. ac6_freecam.dll
   The mod DLL.

2. freecam.toml
   Hotkey configuration. Copy this next to armoredcore6.exe (the game's
   working directory).

3. launch-me3.bat
   Example launcher for me3 / ModEngine3. It uses the default me3 install
   path when present, otherwise me3.exe from PATH. It launches offline.

Install with me3:

  me3.exe launch -g armoredcore6 -n "<this folder>\ac6_freecam.dll" --online false

Install with ModEngine2:

  Put ac6_freecam.dll in the ModEngine2 folder and add it to external_dlls
  in config_armoredcore6.toml, including the .dll extension:

  external_dlls = ["ac6_freecam.dll"]

  ModEngine2 2.1.0 silently ignores entries without .dll.

Hotkeys (freecam.toml):
  F       toggle freecam
  H       toggle HUD
  T       toggle time control
  1/5/0/P time multipliers
  C/8     free camera speed 1x/10x

Free camera controls:
  IJKL    move
  U/O     down/up
  arrows  rotate

Offline only. Do not use with EAC/online.
See README.md and NOTICE.md for details.
