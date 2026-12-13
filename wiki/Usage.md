# Command line

A URL alone means `download`. Flags beat environment variables.

## The dashboard

<p align="center">
  <img src="https://aniworld-rs-wiki-bo0zvt-preview.freebuff.site/tui-demo.gif" alt="Real TUI session: search, open a series, download an episode" width="980">
</p>

<p align="center"><sub>Search, open a series, queue an episode. Progress, speed and the system panel update live.</sub></p>

`aniworld tui` opens the dashboard. Enter queues an episode, `a` queues the
whole season, `/` starts a search and `tab` moves the focus.

## Commands

| Command | What it does |
| --- | --- |
| `aniworld <URL>` | Download the series, season or episode in the URL |
| `download <URL...>` | The same, with flags and more than one URL |
| `info <URL>` | Print title, seasons and episodes. `--json` for machines |
| `search <text>` | Find a series. `--site sto` searches serienstream.to |
| `tui` | Terminal dashboard: browse, queue, live progress |
| `web` | Web UI. `serve` is an alias |

## Download flags

| Flag | Use |
| --- | --- |
| `-l`, `--language` | German Dub, English Sub, German Sub, English Dub |
| `-p`, `--provider` | Preferred hoster. Falls back to the others |
| `-o`, `--output` | Download folder |
| `-j`, `--concurrency` | Parallel segments per episode |
| `--jobs` | Episodes at the same time. Default 2 |
| `--limit` | Bandwidth ceiling: `20M`, `512k`, `off` |
| `--retries` | HTTP tries per request. Default 4 |
| `--season` | Only these seasons: `1` or `1,2` |
| `--episodes` | Only these episodes: `1-3,7` |
| `--naming` | Naming template |
| `--dry-run` | Show the plan and download nothing |

## Screens

A search shows each match with its year and language tags:

![TUI search with one result](../screenshots/02-search.png)

Enter loads the series, Enter again queues the selected episode. `a` queues the
whole season:

![TUI browse panel with the episode list](../screenshots/03-browse.png)

## Info without a download

`aniworld info` prints the title, the metadata and every season with its
languages. `--json` gives the same data for scripts:

![CLI info output for Goblin Slayer](../screenshots/06-cli-info.png)

## Plan a download

`--dry-run` prints the file names and downloads nothing. This capture shows
One Piece season 21 with episode numbers 892 to 894:

![Dry run on One Piece season 21](../screenshots/07-cli-numbering.png)

## More examples

```bash
# first season, English sub, three episodes
aniworld download -l "English Sub" --season 1 --episodes 1-3 "https://aniworld.to/anime/goblin-slayer"

# other folder, 16 segments, 20 MB/s ceiling
aniworld download --limit 20M -j 16 -o ~/Videos "https://aniworld.to/anime/goblin-slayer"

# other site
aniworld search --site sto "dark"
```

---

Next: [Web UI](Web-UI.md) · [Configuration](Configuration.md)
