This page shows how the code is organised. The diagram comes from
[GitDiagram](https://gitdiagram.com/lunoriy/aniworld-rs), which reads the file
tree, the README and a sample of the source files. It is an AI-made overview,
so check the details in the source. On GitHub the diagram is interactive: zoom,
pan and open it in a larger view.

```mermaid
flowchart TD

subgraph group_entry["User interfaces"]
  node_cli["CLI<br/>[cli.rs]"]
  node_tui["Terminal dashboard<br/>[mod.rs]"]
end

subgraph group_discovery["Site discovery"]
  node_scraper["Site scraper<br/>[scrape.rs]"]
end

subgraph group_engine["Download engine"]
  node_extract["Hoster extraction<br/>[extract.rs]"]
  node_download["Download engine<br/>[download.rs]"]
  node_hls["HLS processing<br/>[hls.rs]"]
  node_mux["Media muxing<br/>[mux.rs]"]
end

subgraph group_web["Web application"]
  node_webserver["Web server<br/>[mod.rs]"]
  node_pages["Web pages<br/>[pages.rs]"]
  node_webapi["JSON API<br/>[api.rs]"]
  node_webstate[("Queue and settings<br/>[state.rs]")]
  node_account["Account and watchlist<br/>[account.rs]"]
  node_library["Library browser<br/>[library.rs]"]
  node_zip["ZIP export<br/>[zip.rs]"]
end

subgraph group_shared["Shared runtime"]
  node_model["Series and episode model<br/>[model.rs]"]
  node_naming["Library naming<br/>[naming.rs]"]
  node_config["Runtime configuration<br/>[config.rs]"]
  node_net["HTTP client<br/>[net.rs]"]
  node_metrics["Progress metrics<br/>[metrics.rs]"]
  node_numbering["Episode numbering<br/>[numbering.rs]"]
end

node_user(("User"))

node_user -->|"runs commands"| node_cli
node_user -->|"browses and queues"| node_tui
node_user -->|"uses web UI"| node_webserver
node_cli -->|"searches and loads"| node_scraper
node_cli -->|"starts downloads"| node_download
node_cli -->|"launches dashboard"| node_tui
node_cli -->|"launches server"| node_webserver
node_tui -->|"loads series"| node_scraper
node_scraper -->|"fetches site data"| node_net
node_scraper -->|"builds domain data"| node_model
node_download -->|"loads hoster list"| node_scraper
node_download -->|"resolves stream URL"| node_extract
node_download -->|"processes playlists"| node_hls
node_download -->|"remuxes media"| node_mux
node_download -->|"builds destination"| node_naming
node_download -->|"fetches stream data"| node_net
node_download -->|"uses download settings"| node_config
node_download -->|"reads episode data"| node_model
node_webserver -->|"routes pages"| node_pages
node_webserver -->|"routes API"| node_webapi
node_webserver -->|"updates from events"| node_webstate
node_webapi -->|"searches and loads"| node_scraper
node_webapi -->|"manages queue and settings"| node_webstate
node_webapi -->|"handles login"| node_account
node_webapi -->|"lists and deletes files"| node_library
node_webapi -->|"serves archive"| node_zip
node_webstate -->|"runs queued episodes"| node_download
node_webstate -->|"loads autosync series"| node_scraper
node_webstate -->|"uses watchlist"| node_account
node_library -->|"uses library settings"| node_config
node_library -->|"reads web settings"| node_webstate
node_model -->|"computes episode numbers"| node_numbering
node_cli -->|"formats progress"| node_metrics

classDef toneNeutral fill:#f8fafc,stroke:#334155,stroke-width:1.5px,color:#0f172a
classDef toneBlue fill:#dbeafe,stroke:#2563eb,stroke-width:1.5px,color:#172554
classDef toneAmber fill:#fef3c7,stroke:#d97706,stroke-width:1.5px,color:#78350f
classDef toneMint fill:#dcfce7,stroke:#16a34a,stroke-width:1.5px,color:#14532d
classDef toneRose fill:#ffe4e6,stroke:#e11d48,stroke-width:1.5px,color:#881337
classDef toneIndigo fill:#e0e7ff,stroke:#4f46e5,stroke-width:1.5px,color:#312e81
classDef toneTeal fill:#ccfbf1,stroke:#0f766e,stroke-width:1.5px,color:#134e4a
class node_cli,node_tui,node_user toneBlue
class node_scraper toneAmber
class node_extract,node_download,node_hls,node_mux toneMint
class node_webserver,node_pages,node_webapi,node_webstate,node_account,node_library,node_zip toneRose
class node_model,node_naming,node_config,node_net,node_metrics,node_numbering toneIndigo

style group_entry fill:#e8f0fe,stroke:#b9cdf0,stroke-width:1px
style group_discovery fill:#fdf6e3,stroke:#eadfb4,stroke-width:1px
style group_engine fill:#e9f7e9,stroke:#c3e6c3,stroke-width:1px
style group_web fill:#fdecec,stroke:#f2c9c9,stroke-width:1px
style group_shared fill:#ede9fe,stroke:#cfc6f2,stroke-width:1px
```

The diagram has five groups. Each group has one job:

| Group | Contains | Job |
| --- | --- | --- |
| User interfaces | CLI, terminal dashboard | Take the user's commands and show the progress |
| Web application | Server, pages, JSON API, queue, account, library, ZIP | The phone UI and its state |
| Download engine | Engine, hoster extraction, HLS, muxing | Turn an episode into a file |
| Site discovery | Site scraper | Read the site: search, seasons, episodes, hoster list |
| Shared runtime | Model, naming, config, HTTP, metrics, numbering | The parts that every other group uses |

## One download, step by step

1. The user starts a command in the CLI, or opens the terminal dashboard.
2. The CLI or the dashboard asks the **site scraper** for the series. The
   scraper fetches the pages through the **HTTP client** and fills the
   **series and episode model**.
3. The user picks language, hoster and episodes. The **download engine** gets
   the job.
4. The engine asks the scraper for the episode page, and the **hoster
   extraction** for the stream URL.
5. **HLS processing** downloads the segments in parallel. The **progress
   metrics** feed the speed and the ETA.
6. **Media muxing** calls ffmpeg when it is installed. Without ffmpeg the raw
   stream file stays.
7. **Library naming** and **runtime configuration** decide the file name and the
   folder.

## The web path

The web server serves the pages and the JSON API. The API uses the same scraper
as the CLI. The API also talks to the queue and settings, the account and
watchlist, the library and the ZIP export. The queue starts the same download
engine. Autosync asks the scraper for the newest season of a watched series and
queues what is missing.

The web UI adds one loop the CLI does not have: the page gets events from the
server, and the server updates the queue state. That is the edge "updates from
events" in the diagram.

## Where the code is

GitHub turns off the click links inside the diagram. This table has the same
links:

| Component | File | Group |
| --- | --- | --- |
| CLI | [`src/cli.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/cli.rs) | User interfaces |
| Terminal dashboard | [`src/tui/mod.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/tui/mod.rs) | User interfaces |
| Web server | [`src/web/mod.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/web/mod.rs) | Web application |
| Web pages | [`src/web/pages.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/web/pages.rs) | Web application |
| JSON API | [`src/web/api.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/web/api.rs) | Web application |
| Queue and settings | [`src/web/state.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/web/state.rs) | Web application |
| Account and watchlist | [`src/web/account.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/web/account.rs) | Web application |
| Library browser | [`src/web/library.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/web/library.rs) | Web application |
| ZIP export | [`src/web/zip.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/web/zip.rs) | Web application |
| Site scraper | [`src/scrape.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/scrape.rs) | Site discovery |
| Download engine | [`src/download.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/download.rs) | Download engine |
| Hoster extraction | [`src/extract.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/extract.rs) | Download engine |
| HLS processing | [`src/hls.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/hls.rs) | Download engine |
| Media muxing | [`src/mux.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/mux.rs) | Download engine |
| Series and episode model | [`src/model.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/model.rs) | Shared runtime |
| Library naming | [`src/naming.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/naming.rs) | Shared runtime |
| Runtime configuration | [`src/config.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/config.rs) | Shared runtime |
| HTTP client | [`src/net.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/net.rs) | Shared runtime |
| Progress metrics | [`src/metrics.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/metrics.rs) | Shared runtime |
| Episode numbering | [`src/numbering.rs`](https://github.com/Lunoriy/aniworld-rs/blob/main/src/numbering.rs) | Shared runtime |

## About this diagram

- It was made on 2026-12-13 from the file tree, the README and a sample of the
  source files. An AI model drew it, so treat it as a map and not as a promise.
- The Mermaid source is the block on this page. To change the diagram, edit the
  block and save the page.
- The [interactive version](https://gitdiagram.com/lunoriy/aniworld-rs) has the
  same graph and the explanation from the model.
- The diagram is not part of a release. If a module moves, the diagram can be
  out of date. The file links above always show the current code.

---

Next: [Command line](Usage.md) · [Configuration](Configuration.md)
