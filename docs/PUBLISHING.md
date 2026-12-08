# Publishing to GitHub

This repository is ready to publish, but it is not initialized as a Git
repository yet (Git was not installed when the files were prepared).

## 1. Install Git

```powershell
winget install --id Git.Git -e --source winget
```

Open a new terminal afterwards so `git` is on `PATH`.

## 2. Create the local repository

Run from the project root:

```powershell
git init -b main
git add .
git commit -m "Port AC6 freecam to 1.09.0.0"
```

`dist/`, `target/` and log files are ignored by `.gitignore`.

## 3. Create the GitHub repository

Create an empty repository on GitHub (do not add a README, license or
`.gitignore`), then:

```powershell
git remote add origin https://github.com/<your-user>/<your-repo>.git
git push -u origin main
```

## 4. Publish a release

```powershell
git tag v0.1.0
git push origin v0.1.0
```

The `build` workflow will:

1. build `ac6_freecam.dll` with the nightly GNU toolchain,
2. upload the DLL and a ready-to-use zip as workflow artifacts,
3. create a GitHub release containing `ac6-freecam-1.09.zip` for `v*` tags.

## Licensing note

The upstream `vswarte/ac6-freecam` repository is archived and has no license
file. Before making the repository public, decide whether you have permission
to redistribute the upstream code. See `NOTICE.md`. If you do not, keep the
repository private or publish only the port's original code with a clear
notice.
