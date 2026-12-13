# Configuration

Flags first, then environment variables, then the settings from the web UI.

## Environment variables

| Variable | Default | Meaning |
| --- | --- | --- |
| `ANIWORLD_DOWNLOAD_PATH` | `~/Downloads` | Download folder |
| `ANIWORLD_LANGUAGE` | `German Dub` | `German Dub`, `English Sub`, `German Sub`, `English Dub` |
| `ANIWORLD_PROVIDER` | `VOE` | Preferred hoster |
| `ANIWORLD_HLS_CONCURRENCY` | cores × 2, clamped 4–16 | Parallel segments per episode |
| `ANIWORLD_RETRIES` | `4` | HTTP tries per request |
| `ANIWORLD_BANDWIDTH_LIMIT` | unlimited | `20M`, `512k`, `off` |
| `ANIWORLD_NAMING_TEMPLATE` | Jellyfin template | `{title}`, `{season}`, `{episode}`, `{language}`, `{resolution}` and more |
| `ANIWORLD_FFMPEG` | `ffmpeg` | Path to the ffmpeg binary |
| `ANIWORLD_JOBS` | `2` | Episodes at the same time |
| `ANIWORLD_RESUME` | `1` | Reuse partial downloads |
| `ANIWORLD_SEASON_EPISODE_NUMBERS` | `0` | Keep the site's seasonal index instead of the absolute number |
| `ANIWORLD_WEB_STATE` | `~/.config/aniworld-rs/web.json` | Settings, queue and watchlist file |

## Example

```bash
export ANIWORLD_LANGUAGE="English Sub"
export ANIWORLD_HLS_CONCURRENCY=12
export ANIWORLD_BANDWIDTH_LIMIT=25M
aniworld "https://aniworld.to/anime/stream/goblin-slayer"
```

The same values on the command line, without exports:

```bash
aniworld -l "English Sub" -j 12 --limit 25M "https://aniworld.to/anime/stream/goblin-slayer"
```

## In the web UI

The same settings are on the Settings page. A change applies to new queue
items. A running download keeps the settings it started with:

![Web UI settings page](../screenshots/web-05-settings.png)

## Naming

The default template gives Jellyfin and similar servers the names they expect.
A custom template is one string:

```bash
aniworld --naming "{title}/Season {season}/{title} S{season}E{episode} [{language}]" "https://aniworld.to/anime/stream/goblin-slayer"
```

Available fields: `{title}`, `{year}`, `{imdbid}`, `{season}`, `{episode}`,
`{language}`, `{resolution}`.

---

Next: [FAQ](FAQ.md)
