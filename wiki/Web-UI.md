# Web UI

A small interface for the phone. Search, queue, library and playback. It runs
from the same binary.

```bash
aniworld web --port 8080        # http://127.0.0.1:8080
aniworld web --host 0.0.0.0     # also reachable from other devices
```

With `--host 0.0.0.0` the tool prints its network address, for example
`http://192.168.1.20:8080`. Open that address on the phone in the same network.

> **No login.** It listens on `127.0.0.1` by default. Use `0.0.0.0` only in a
> network you trust. For access from outside, put it behind your own tunnel or
> reverse proxy with access control.

## Search

Both sites in one search. The sidebar shows the queue count, and the footer
shows the current speed:

![Web UI search with 21 results](../screenshots/web-01-home.png)

## Series

Season tabs, language and hoster for the whole download, and the language tag
of each episode:

![Web UI series page with episode table](../screenshots/web-02-series.png)

## Queue

Live state, speed and ETA for each episode. Cancel stops one item, Remove takes
it out of the list:

![Web UI queue with one running and two queued episodes](../screenshots/web-03-queue.png)

## Library

Every finished file, with Play, Save and Delete. The filter box narrows a long
list:

![Web UI library with two files](../screenshots/web-04-library.png)

## Settings

The settings page holds the download folder, language, hoster, naming
template, episodes at once, segments per episode, retries, bandwidth ceiling,
the ffmpeg binary and the resume switch:

![Web UI settings page](../screenshots/web-05-settings.png)

## Autosync

A watchlist checks the newest season of each series and queues what is missing:

![Web UI autosync page with one watched series](../screenshots/web-06-autosync.png)

## Phone

The same UI on a narrow screen. The nav scrolls, the content stays one column:

<p align="center">
  <img src="../screenshots/web-phone.png" alt="Web UI on a phone" width="360">
</p>

The library page packs every file, or every filtered file, into one ZIP. On iOS
use Safari: a home-screen web app cannot save downloads.

The settings, the queue and the watchlist live in
`~/.config/aniworld-rs/web.json`.

*The web captures come from build v0.1.0. The current release is 0.1.3.*

---

Next: [Configuration](Configuration.md) · [FAQ](FAQ.md)
