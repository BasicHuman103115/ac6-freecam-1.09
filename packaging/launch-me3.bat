@echo off
setlocal
rem Example me3 launcher. Uses the default me3 install path when present,
rem otherwise falls back to me3.exe from PATH.
set "ME3=me3.exe"
if exist "%LOCALAPPDATA%\Programs\garyttierney\me3\bin\me3.exe" (
    set "ME3=%LOCALAPPDATA%\Programs\garyttierney\me3\bin\me3.exe"
)

"%ME3%" launch -g armoredcore6 -n "%~dp0ac6_freecam.dll" --online false
pause
