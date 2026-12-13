# aniworld-rs wiki

A native downloader for aniworld.to and serienstream.to. One static binary on
Linux and Windows, with a terminal dashboard and a web UI for the phone.

This is a real session. Season 1 of Goblin Slayer is open in the browser panel,
one episode downloads at 15 percent and 3.0 MiB/s, and the system panel shows
CPU, memory and network.

![Terminal dashboard during a download](../screenshots/04-download.png)

## Pages

| Page | What it covers |
| --- | --- |
| [Install](Install.md) | Linux, Windows, npm, container, ffmpeg |
| [Command line](Usage.md) | Commands, flags and real captures |
| [Web UI](Web-UI.md) | Search, series, queue, library, settings, phone |
| [Configuration](Configuration.md) | Environment variables and file names |
| [FAQ](FAQ.md) | Short answers about speed, Python, ffmpeg, Windows |

## Facts

| Item | Value |
| --- | --- |
| Latest release | 0.1.3 |
| License | MIT |
| Platforms | Linux x86_64, Windows x86_64 |
| Container | `ghcr.io/lunoriy/aniworld-rs:latest` |
| Source | [github.com/Lunoriy/aniworld-rs](https://github.com/Lunoriy/aniworld-rs) |

The tool starts fast and uses little memory. It is not better everywhere: the
original covers ten more sites, manga and a Discord bot. Downloads run at the
same speed, because both tools fetch segments in parallel. The full table is in
the [README](https://github.com/Lunoriy/aniworld-rs#compared-with-the-original).
