<div align="center">

# aniworld-rs

**Native Rust. Parallel downloads. One shared engine.**

A lightweight desktop and server-side media downloader for AniWorld and SerienStream.
Control downloads from the terminal, the command line, or a browser on your phone.

[Install](#installation) · [Quick start](#quick-start) · [Performance](#performance) · [Documentation](wiki/Home.md) · [Releases](https://github.com/Lunoriy/aniworld-rs/releases)

**Rust · Linux / Windows · MIT**

</div>

![aniworld-rs terminal dashboard](screenshots/04-download.png)

## Overview

`aniworld-rs` is a native Rust rewrite of [AniWorld Downloader](https://github.com/phoenixthrush/AniWorld-Downloader), with a focus on download latency, low resource usage, and reliable file handling. The CLI, terminal dashboard, and embedded web application share the same download engine. No Python or Node.js runtime is required to run the binary.

| Interface | What you can do |
| :--- | :--- |
| **CLI** | Search, inspect metadata, download individual episodes or selected seasons, and automate tasks. |
| **TUI** | Browse series, queue episodes, follow live progress, and monitor system resources. |
| **Web** | Manage downloads, browse and play your library, export ZIP archives, configure settings, and autosync watched series from desktop or mobile. |

## Performance

The current development version includes the [download engine upgrade](https://github.com/Lunoriy/aniworld-rs/pull/1), designed to reduce the time between resolving a stream and saving the finished media file.

| Benchmark scenario | Previous engine | Current engine | Time saved |
| :--- | ---: | ---: | ---: |
| Direct MP4 (8.6 MiB) | 201 ms | **46 ms** | **77.1%** |
| Single-track HLS | 383 ms | 374 ms | 2.3% |
| Single-track HLS, delayed segments | 769 ms | **513 ms** | **33.3%** |
| Separate HLS video and audio | 617 ms | 600 ms | 2.8% |
| Separate HLS video and audio, delayed segments | 997 ms | **650 ms** | **34.8%** |

Direct MP4 downloads went from two full HTTP transfers to one. In the same local experiment, median peak resident memory fell from 28.6 MiB to 6.7 MiB.

<details>
<summary>Benchmark methodology and limitations</summary>

- Baseline: commit [`7c7980f`](https://github.com/Lunoriy/aniworld-rs/commit/7c7980f1eb9c2164fa0b0eaaf249b573b08fcc63); optimized engine: [`195696c`](https://github.com/Lunoriy/aniworld-rs/commit/195696c97a17391975520158cf3d12672cd41814).
- Linux, optimized Rust builds with LTO disabled and 16 codegen units for both versions.
- Synthetic 48-second H.264/AAC video served locally over HTTP/1.1; eight segment slots and approximately one-second segments.
- A 25 ms delay per HTTP request, plus 120 ms for three selected video segments in the delayed scenarios.
- Seven runs per version per scenario, 70 runs overall. Values are median elapsed times through the final output file, including FFmpeg remuxing for HLS.
- Direct files matched byte-for-byte; video and audio stream hashes matched across all runs.
- The small differences on uniform HLS streams are within run-to-run variation. The delayed two-track scenario also used more CPU time in the optimized build (249 ms to 294 ms median).

These are controlled local measurements, not guaranteed internet download speeds. Actual performance depends on server behavior, available bandwidth, segment sizes, and hardware.

</details>

### Download architecture

```mermaid
flowchart TD
    CLI[CLI] --> Engine[Download engine]
    TUI[Ratatui] --> Engine
    Web[Axum web UI] --> Engine
    Engine --> HTTP[Shared HTTP client]
    HTTP --> Direct[Direct stream]
    HTTP --> HLS[HLS scheduler]
    HLS --> Video[Ordered video segments]
    HLS --> Audio[Ordered audio segments]
    Video --> Mux[FFmpeg stream copy]
    Audio --> Mux
    Direct --> Output[Final media file]
    Mux --> Output
```

- **Single-pass direct downloads.** Stream the original HTTP response to disk and reuse already-fetched root media playlists.
- **Concurrent HLS tracks.** Schedule audio and video within a shared per-episode request budget.
- **Bounded lookahead.** Continue fetching around delayed segments while preserving each track's playback order.
- **Adaptive concurrency.** Reduce parallelism when the server reports overload and gradually recover up to the configured cap.
- **Efficient buffering.** Reuse unencrypted segment buffers and overlap network processing with disk writes. An out-of-order backlog threshold limits further scheduling; in-flight requests may still complete.
- **Fault recovery.** Retry interrupted segment bodies and resume HLS from previously flushed checkpoints.
- **Original quality.** Select the preferred stream variant and remux with FFmpeg stream copy, without re-encoding.

## Interfaces

### Terminal dashboard

![Interactive terminal browser](screenshots/03-browse.png)

Browse results, seasons, and episodes directly in a terminal. The download queue provides live progress, transfer rates, and remaining-time estimates. System monitoring is available on Linux through procfs.

### Web application

![Desktop web interface](screenshots/web-01-home.png)

The embedded Axum server exposes a responsive interface with search, episode selection, a live queue, library playback, settings, watchlist integration, and automatic checks for new episodes.

| Library | Mobile |
| :---: | :---: |
| <img src="screenshots/web-04-library.png" alt="Web library" width="500"> | <img src="screenshots/web-phone-live.png" alt="Mobile interface" width="250"> |

No separate frontend build is required.

## Installation

### Linux (x86-64)

Download and unpack the Linux archive from [GitHub Releases](https://github.com/Lunoriy/aniworld-rs/releases). Open the extracted directory in a terminal:

```bash
sudo ./install.sh
aniworld --version
```

The installer places `aniworld` and `aniworld-w` in `/usr/local/bin`.

### Windows (x86-64)

Extract the Windows ZIP from [GitHub Releases](https://github.com/Lunoriy/aniworld-rs/releases) and run:

```powershell
.\install.cmd
```

The installer adds the commands to your user PATH under `%LOCALAPPDATA%\Programs\aniworld`. Open a new terminal afterward.

FFmpeg is optional but recommended for MP4/MKV output. Install it through your package manager, or on Windows with:

```powershell
winget install Gyan.FFmpeg
```

Without FFmpeg, the downloader keeps the raw video payload when remuxing fails.

### Docker

```bash
docker run --rm -p 8080:8080 \
  -v "$PWD/downloads:/downloads" \
  ghcr.io/lunoriy/aniworld-rs:latest
```

The container includes FFmpeg and serves the web interface on port 8080. Publish the port only on trusted networks.

### npm wrapper

The GitHub Packages npm wrapper downloads the native release binary for Linux or Windows x86-64.

```bash
npm config set @lunoriy:registry https://npm.pkg.github.com
npm config set //npm.pkg.github.com/:_authToken "$GITHUB_TOKEN"
npm install -g @lunoriy/aniworld-rs
```

### From source

Clone the repository and build with the current stable Rust toolchain:

```bash
git clone https://github.com/Lunoriy/aniworld-rs.git
cd aniworld-rs
cargo build --release
```

The source build produces `target/release/aniworld-rs` (or `aniworld-rs.exe` on Windows). The packaged executable uses the shorter name `aniworld`.

## Quick start

```bash
# Interactive terminal dashboard
aniworld tui

# Start the local web interface
aniworld web --port 8080

# Search or inspect metadata
aniworld search "series title"
aniworld info "$URL"

# Preview a download plan
aniworld download --dry-run "$URL"

# Choose a season, episodes and language
aniworld download -l "English Sub" --season 1 --episodes 1-3 "$URL"

# Configure segment concurrency, episode jobs and output location
aniworld download -j 8 --jobs 2 -o ~/Videos "$URL"
```

Set `URL` to a supported series, season, or episode URL for content you are authorized to download. Passing the URL directly is shorthand for the `download` subcommand.

Use `aniworld --help` or `aniworld download --help` to see all available options. `aniworld-w` is shorthand for the web application.

### Connect from a phone

```bash
aniworld web --host 0.0.0.0 --port 8080
```

Open the LAN address printed in the terminal from a browser on the same network. The interface adapts to narrow screens and supports full-screen library playback.

**Security:** The local web interface has no application-level login. Bind to loopback (the default) for local-only use, and use an authenticated reverse proxy or tunnel for remote access. The AniWorld account integration is separate from authentication for the local web UI.

## Configuration

Environment variables provide the initial settings. CLI flags override their corresponding settings, and the web interface has its own saved configuration.

| Environment variable | Default | Description |
| :--- | :--- | :--- |
| `ANIWORLD_DOWNLOAD_PATH` | `~/Downloads` | Output directory |
| `ANIWORLD_LANGUAGE` | `German Dub` | German Dub, English Sub, German Sub or English Dub |
| `ANIWORLD_PROVIDER` | `VOE` | Preferred provider, with fallback |
| `ANIWORLD_HLS_CONCURRENCY` | CPU cores × 2 (4–16) | Maximum simultaneous HLS segment fetches per episode |
| `ANIWORLD_RETRIES` | `4` | HTTP attempts |
| `ANIWORLD_BANDWIDTH_LIMIT` | Unlimited | Optional ceiling, e.g. `20M`, `512k` or `off` |
| `ANIWORLD_JOBS` | `2` | Episode concurrency in dashboard modes; use `--jobs` in the CLI |
| `ANIWORLD_RESUME` | `1` | Reuse partial HLS downloads |
| `ANIWORLD_FFMPEG` | `ffmpeg` | Path to FFmpeg executable |
| `ANIWORLD_NAMING_TEMPLATE` | Jellyfin-style | Custom library path template |
| `ANIWORLD_SEASON_EPISODE_NUMBERS` | `0` | Preserve seasonal episode numbering when enabled |
| `ANIWORLD_WEB_STATE` | `~/.config/aniworld-rs/web.json` | Persisted web settings and autosync watchlist |

Naming templates support `{title}`, `{year}`, `{imdbid}`, `{season}`, `{episode}`, `{language}` and `{resolution}`.

See the [configuration guide](wiki/Configuration.md) for additional details.

## Engineering

| Component | Implementation |
| :--- | :--- |
| Async runtime | Tokio |
| HTTP | reqwest + rustls |
| HLS | Native playlist parser and bounded segment scheduler |
| Terminal UI | Ratatui + crossterm |
| Web application | Axum with embedded HTML/CSS/JavaScript |
| Remuxing | FFmpeg stream copy (optional) |
| Testing | Rust unit tests and local HTTP integration tests |

Run the test suite:

```bash
cargo test
cargo clippy --all-targets
```

The download engine's regression tests use local HTTP servers. They cover ordered HLS output, resume, direct streaming, delayed segments, parallel tracks, and interrupted segment bodies.

<details>
<summary>Cross-platform build targets</summary>

Linux static build:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

Windows native build:

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Windows cross-build from Linux, with MinGW-w64 installed:

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The terminal system panel relies on Linux procfs. On Windows, its system resource figures remain unavailable.

A version tag matching `v*` starts the packaging workflow for release archives, the npm wrapper, and the container image.

</details>

## Project scope

This project implements the AniWorld and SerienStream video workflows. It includes language selection, provider fallback, library naming, resuming HLS downloads, and three user interfaces. Additional sites, manga, Discord integration, multi-user authentication, and API keys from the broader Python project are outside its current scope.

## Documentation

- [Installation](wiki/Install.md)
- [Command-line usage](wiki/Usage.md)
- [Web application](wiki/Web-UI.md)
- [Configuration](wiki/Configuration.md)
- [Architecture](wiki/Architecture.md)
- [FAQ](wiki/FAQ.md)

## License

[MIT](LICENSE). Use the software only with content you are authorized to access and download, and respect applicable laws and service terms.

Inspired by and credited to the original [AniWorld Downloader](https://github.com/phoenixthrush/AniWorld-Downloader).
