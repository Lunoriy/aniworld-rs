# Install

Take the archive for your system from the
[releases page](https://github.com/Lunoriy/aniworld-rs/releases/latest). There
is nothing else to install.

## Linux

The archive holds `aniworld`, the `aniworld-w` web starter, a README, the
license and an install script. The commands below use the 0.1.3 archive; change
the version for a newer release.

```bash
sha256sum -c aniworld-rs-0.1.3-linux-x86_64.tar.gz.sha256
tar xf aniworld-rs-0.1.3-linux-x86_64.tar.gz
cd aniworld-rs-0.1.3-linux-x86_64
sudo ./install.sh
```

`install.sh` copies both commands into `/usr/local/bin`. The binary is static,
so it runs on any distribution.

## Windows

Right-click the `.zip` in Explorer, choose **Extract All**, open the new folder
and run `install.cmd`:

```powershell
.\install.cmd
```

The script puts `aniworld.exe` and `aniworld-w.cmd` into
`%LOCALAPPDATA%\Programs\aniworld` and adds that folder to your user `PATH`.
Open a new terminal after the install.

The exe is built with a static C runtime. It needs no Python and no Visual C++
redistributable. `install.cmd` starts `install.ps1` with the script policy
bypassed, so the default Windows setting does not block it.

## npm

The npm package wraps the same release binary for Linux x86_64 and Windows
x86_64. GitHub Packages asks for a token with `read:packages`.

```bash
npm config set @lunoriy:registry https://npm.pkg.github.com
npm config set //npm.pkg.github.com/:_authToken "$GITHUB_TOKEN"
npm install -g @lunoriy/aniworld-rs
```

## Container

The image has ffmpeg inside and serves the web UI on port 8080.

```bash
docker run --rm -p 8080:8080 \
  -v "$PWD/downloads:/downloads" \
  -v "$PWD/config:/config" \
  ghcr.io/lunoriy/aniworld-rs:latest
```

The image downloads with `web --host 0.0.0.0`. The web state lives in
`/config`.

## ffmpeg

ffmpeg is optional. With it you get `.mp4` or `.mkv` files. Without it the
episode stays a raw stream file.

```bash
# Debian, Ubuntu
sudo apt install ffmpeg

# Windows
winget install Gyan.FFmpeg
```

Open a new terminal after the Windows install, so the new `PATH` is active.

## From source

Rust 1.78 or newer:

```bash
cargo build --release
```

The binary is at `target/release/aniworld-rs`. Cross-compile for Windows with
the `x86_64-pc-windows-msvc` or `x86_64-pc-windows-gnu` target.

---

Next: [Command line](Usage.md) · [Web UI](Web-UI.md)
