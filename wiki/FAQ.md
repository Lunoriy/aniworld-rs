# FAQ

### Is it faster than the original?

It starts faster, uses less memory and needs less space. A download runs at the
same speed, because both tools fetch segments in parallel. The numbers are in
the [README](https://github.com/Lunoriy/aniworld-rs#compared-with-the-original).

### Do I need Python?

No. The tool is a single static binary. The Linux build runs on any
distribution, and the Windows build needs no Visual C++ runtime.

### Do I need ffmpeg?

No. Without ffmpeg the episode stays a raw stream file. Install ffmpeg to get
`.mp4` or `.mkv`.

### Does it run on Windows?

Yes. Downloads, the TUI and the web UI work the same. The TUI system panel
reads `/proc`, so on Windows its CPU, memory and network figures stay at zero.

### How do I use it from my phone?

Start `aniworld web --host 0.0.0.0` and open the printed address on the phone.
Use this only in a network you trust.

### Where do the files go?

`~/Downloads` by default. Change it with `-o` or `ANIWORLD_DOWNLOAD_PATH`.
Names follow the Jellyfin template.

### What happens after Ctrl+C?

The finished segments stay on disk. Start the same command again to continue at
the last saved segment.

### Which sites are covered?

aniworld.to and serienstream.to, along the whole video path: search, seasons,
languages, hoster extraction, download, muxing, TUI and web UI.

### What is not ported?

The other ten sites, the Discord bot, manga, multi-user or SSO and API keys.
The original covers those.

### Can I use it in a container?

Yes. The image has ffmpeg inside and serves the web UI on port 8080. See
[Install](Install.md).

---

Back to [Home](Home.md)
