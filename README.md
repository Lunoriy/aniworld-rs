# aniworld-rs

A native Rust rewrite of [AniWorld Downloader](https://github.com/phoenixthrush/AniWorld-Downloader).
It downloads series from aniworld.to and serienstream.to with parallel HLS
segments. It ships a terminal dashboard, a command line and a small web UI for
the phone. One binary, no Python, on Linux and Windows.

New to the project? Start with the [wiki](wiki/Home.md): install, command line,
web UI, configuration, FAQ. The pages use real captures.

![Terminal dashboard](screenshots/04-download.png)

![Web UI](screenshots/web-01-home.png)

## Features

- Parallel HLS segments with resume, retries and an optional bandwidth limit
- Language tracks (German and English, dub and sub), VOE extraction, hoster fallback
- Terminal dashboard (`tui`): browse, queue, live progress, system panel
- Web UI (`web`): search, live queue, library playback, autosync, settings
- AniWorld login to show your watchlist
- Jellyfin-style naming and ffmpeg muxing (without ffmpeg the raw stream is kept)
- Phone layout: one column, large tap targets, tables as cards, full screen player

## Compared with the original

This rewrite starts faster, uses less memory and takes less space. It is not
better everywhere: the original covers ten more sites, manga and a Discord bot
(see [Scope](#scope)).

| Measure | aniworld-rs 0.1.3 | AniWorld Downloader 5.8.2 |
| --- | --- | --- |
| `--version` to exit, median of 20 runs | 1 ms | 1.1 s |
| Web UI answers `GET /` after a start | 25–110 ms | 1–3 s |
| Running web UI memory | 7 MB | 72 MB |
| Install size | 4.5 MB archive, 11 MB unpacked | 260 MB Python env, needs Python 3.11 |
| Container image download, amd64, with ffmpeg | 208 MB | 476 MB |
| Resume after cancel or crash | from the last saved segment | restarts the episode |

Both tools fetch HLS segments in parallel and write them in order, so expect
the same download speed on the same line. The numbers above are startup, memory
and size, not network throughput. They were measured on Linux x86_64, and the
images come from `ghcr.io`.

Python must start an interpreter and load its packages before it shows
anything. The Rust binary is static and starts at once. On Windows it is one
`aniworld.exe` with no Python and no Visual C++ runtime.

## Install

Download the archive for your system from the releases page and unpack it.

Linux, installs `aniworld` and `aniworld-w` into `/usr/local/bin`:

```bash
tar xf aniworld-rs-*-linux-x86_64.tar.gz
cd aniworld-rs-*-linux-x86_64
sudo ./install.sh
```

Windows x86_64: right-click the `.zip` in Explorer, choose "Extract All", open
the new folder and run `install.cmd`:

```powershell
.\install.cmd
```

It installs `aniworld.exe` and `aniworld-w.cmd` into
`%LOCALAPPDATA%\Programs\aniworld` and adds that folder to your user `PATH`.
`install.cmd` starts `install.ps1` with the script policy bypassed, so the
default Windows setting does not block it.

From source, with Rust 1.78 or newer:

```bash
cargo build --release
```

`ffmpeg` is optional. Install it to get `.mp4` or `.mkv` files; without it the
episode stays a raw stream file. On Windows: `winget install Gyan.FFmpeg`, then
open a new terminal.

## Packages

A tag `v*` starts the `packages` workflow. It builds the static archive, adds
it to the release, publishes the npm wrapper and pushes the container image.

The npm package wraps the release binary for Linux x86_64 and Windows x86_64:

```bash
npm config set @lunoriy:registry https://npm.pkg.github.com
npm config set //npm.pkg.github.com/:_authToken "$GITHUB_TOKEN"
npm install -g @lunoriy/aniworld-rs
```

The container image has ffmpeg inside and serves the web UI on port 8080:

```bash
docker run --rm -p 8080:8080 -v "$PWD/downloads:/downloads" ghcr.io/lunoriy/aniworld-rs:latest
```

GitHub Packages also supports Maven, NuGet and RubyGems. These registries match
libraries for Java, .NET and Ruby. A Rust binary has no use for them, so this
project does not publish there.

## Quick start

```bash
aniworld "https://aniworld.to/anime/stream/goblin-slayer"    # whole series
aniworld download -l "English Sub" --season 1 --episodes 1-3 <URL>
aniworld download --limit 20M -j 16 -o ~/Videos <URL>
aniworld search "goblin slayer"
aniworld info <URL>
aniworld tui
aniworld web --port 8080        # http://127.0.0.1:8080
aniworld web --host 0.0.0.0     # also reachable from other devices
```

A bare URL is treated as `download`. `aniworld-w` is the same as `aniworld web`.

## Web UI

`aniworld web --host 0.0.0.0` prints its network address, for example
`http://192.168.1.20:8080`. Open that address on the phone in the same network.
The layout is built for narrow screens, so it works in Safari and in a
home-screen web app.

The UI has no login. It listens on `127.0.0.1` by default. Use `--host 0.0.0.0`
only in a network you trust. To reach it from outside your network, put it
behind your own tunnel or reverse proxy with access control.

The library page packs every file, or every filtered file, into one ZIP. On iOS
use Safari; a home-screen web app cannot save downloads.

## Configuration

Command line flags override these environment variables. The web UI stores its
own settings on top of them.

| Variable | Default | Meaning |
| --- | --- | --- |
| `ANIWORLD_DOWNLOAD_PATH` | `~/Downloads` | download directory |
| `ANIWORLD_LANGUAGE` | `German Dub` | `German Dub`, `English Sub`, `German Sub`, `English Dub` |
| `ANIWORLD_PROVIDER` | `VOE` | preferred hoster |
| `ANIWORLD_HLS_CONCURRENCY` | cores × 2, clamped 4–16 | parallel segments per episode |
| `ANIWORLD_RETRIES` | `4` | HTTP attempts per request |
| `ANIWORLD_BANDWIDTH_LIMIT` | unlimited | `20M`, `512k`, `off` |
| `ANIWORLD_NAMING_TEMPLATE` | Jellyfin template | `{title}`, `{year}`, `{imdbid}`, `{season}`, `{episode}`, `{language}`, `{resolution}` |
| `ANIWORLD_FFMPEG` | `ffmpeg` | ffmpeg binary |
| `ANIWORLD_JOBS` | `2` | episodes downloaded at once |
| `ANIWORLD_RESUME` | `1` | reuse partial downloads |
| `ANIWORLD_SEASON_EPISODE_NUMBERS` | `0` | keep the site's seasonal index instead of the absolute number |
| `ANIWORLD_WEB_STATE` | `~/.config/aniworld-rs/web.json` | settings, queue and watchlist file |

## Build targets

Linux, static binary that runs on any distribution:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

Windows, native with the MSVC toolchain the Rust installer sets up:

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Windows, cross-compiled from Linux with mingw-w64:

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The TUI system panel reads `/proc`, so on Windows its CPU, memory and network
figures stay at zero. Downloads, the TUI and the web UI work the same.

## Scope

AniWorld and SerienStream are ported along the whole video path: search, seasons,
languages, hoster extraction, parallel download, resume, muxing, TUI and web UI.
Not ported: the other ten sites, Discord bot, manga, multi-user or SSO, API keys.

## Disclaimer

This is a client-side downloader. You are responsible for how you use it and for
the terms of the services involved. MIT licensed.
