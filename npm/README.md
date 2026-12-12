# @lunoriy/aniworld-rs

Download series from aniworld.to and serienstream.to.

This package wraps the release binary from the
[release page](https://github.com/Lunoriy/aniworld-rs/releases) for Linux x86_64
and Windows x86_64. It runs `install.js` after install, which downloads the
archive, checks its SHA256 and unpacks the binary into `vendor/`. On Windows the
zip is unpacked with PowerShell's `Expand-Archive`.

## Install

The package lives on the GitHub registry, so point npm at it first:

```bash
npm config set @lunoriy:registry https://npm.pkg.github.com
npm install -g @lunoriy/aniworld-rs
```

GitHub needs a token with `read:packages` for the install:

```bash
npm config set //npm.pkg.github.com/:_authToken "$GITHUB_TOKEN"
```

## Use

```bash
aniworld "https://aniworld.to/anime/goblin-slayer"
aniworld web --host 0.0.0.0 --port 8080
aniworld tui
```

Install `ffmpeg` for `.mp4` and `.mkv` output. Without it the episode stays a
raw stream file.

## Limits

- Linux x86_64 and Windows x86_64 only, because those are the archives on the
  release page.
- `ANIWORLD_BINARY_URL` installs the binary from another URL.
- `ANIWORLD_SKIP_DOWNLOAD=1` skips the download step.
- Documents the same settings as the main project. See the
  [repository README](https://github.com/Lunoriy/aniworld-rs#readme).
