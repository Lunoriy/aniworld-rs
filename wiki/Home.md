<p align="center">
  <img src="https://aniworld-rs-wiki-bo0zvt-preview.freebuff.site/tui-demo.gif" alt="Real TUI session: search, open a series, download an episode" width="980">
</p>

<p align="center"><sub>A real session: search, open Frieren, download the first episode.</sub></p>

A native downloader for **aniworld.to** and **serienstream.to**. One static
binary on Linux and Windows, with a terminal dashboard, a command line and a
web UI for the phone.

## Start here

| Page | What it covers |
| --- | --- |
| [Install](Install) | Linux, Windows, npm, container, ffmpeg |
| [Command line](Usage) | Commands, flags, the dashboard in motion |
| [Architecture](Architecture) | Module map and the path of one download |
| [Web UI](Web-UI) | Search, series, queue, library, settings, phone |
| [Configuration](Configuration) | Environment variables and file names |
| [FAQ](FAQ) | Short answers about speed, Python, ffmpeg, Windows |

## At a glance

| Fact | Value |
| --- | --- |
| Latest release | 0.1.3 |
| License | MIT |
| Platforms | Linux x86_64, Windows x86_64 |
| Container | `ghcr.io/lunoriy/aniworld-rs:latest` |
| Source | [github.com/Lunoriy/aniworld-rs](https://github.com/Lunoriy/aniworld-rs) |

It starts fast and uses little memory. It is not better everywhere: the
original covers ten more sites, manga and a Discord bot. Downloads run at the
same speed, because both tools fetch segments in parallel. The full table is in
the [README](https://github.com/Lunoriy/aniworld-rs#compared-with-the-original).
