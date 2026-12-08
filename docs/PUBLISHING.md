# Publishing and releases

This repository is published at
<https://github.com/BasicHuman103115/ac6-freecam-1.09>.

## CI

The `build` workflow runs on every push and pull request:

1. installs `nightly-x86_64-pc-windows-gnu`,
2. installs MinGW-w64 GCC through MSYS2,
3. runs `cargo build --release --locked`,
4. uploads `ac6_freecam.dll` and `ac6-freecam-1.09.zip` as workflow artifacts.

## Publishing a release

The release job runs for tags beginning with `v`:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

It downloads the packaged zip from the build job and publishes it as a GitHub
release with generated notes.

## Local repository (fresh copy)

```powershell
git init -b main
git add .
git commit -m "Port AC6 freecam to 1.09.0.0"
git remote add origin https://github.com/<your-user>/<your-repo>.git
git push -u origin main
```

`dist/`, `target/` and log files are ignored by `.gitignore`.

## Licensing note

The upstream `vswarte/ac6-freecam` repository is archived and has no license
file. Before redistributing the upstream code, decide whether you have
permission to do so. See `NOTICE.md`. If you do not, keep the repository
private or publish only the port's original code with a clear notice.
