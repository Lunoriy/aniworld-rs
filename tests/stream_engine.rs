//! End-to-end exercise of the segment engine against a local HTTP server:
//! ordering, concurrency and resume, with no access to the real sites.

use std::sync::Arc;

use aniworld_rs::config::Config;
use aniworld_rs::download::{temp_prefix, Engine};
use aniworld_rs::mux::Fetched;
use aniworld_rs::net::Http;
use aniworld_rs::scrape::Scraper;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;

fn segment(index: usize) -> Vec<u8> {
    let body = format!("SEG{index:03}-{}", "x".repeat(700));
    body.into_bytes()
}

async fn serve(segments: Vec<Vec<u8>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let segments = segments.clone();
            tokio::spawn(async move {
                let mut buffer = vec![0u8; 8192];
                let read = socket.read(&mut buffer).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buffer[..read]).to_string();
                let path = request
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("/")
                    .to_string();

                let body: Vec<u8> = match path.as_str() {
                    "/master.m3u8" => {
                        "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=4000000\nv.m3u8\n".into()
                    }
                    "/v.m3u8" => {
                        let mut text = String::from("#EXTM3U\n#EXT-X-VERSION:3\n");
                        for index in 0..segments.len() {
                            text.push_str("#EXTINF:4.0,\n");
                            text.push_str(&format!("seg{index}.ts\n"));
                        }
                        text.push_str("#EXT-X-ENDLIST\n");
                        text.into_bytes()
                    }
                    other if other.starts_with("/seg") => {
                        let index: usize = other
                            .trim_start_matches("/seg")
                            .trim_end_matches(".ts")
                            .parse()
                            .unwrap_or(0);
                        segments.get(index).cloned().unwrap_or_default()
                    }
                    _ => Vec::new(),
                };

                let status = if body.is_empty() { "404 Not Found" } else { "200 OK" };
                let header = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(header.as_bytes()).await;
                let _ = socket.write_all(&body).await;
                let _ = socket.shutdown().await;
            });
        }
    });

    format!("http://{addr}")
}

fn engine(concurrency: usize) -> Engine {
    let cfg = Arc::new(Config {
        concurrency,
        retries: 2,
        resume: true,
        ..Config::default()
    });
    let http = Arc::new(Http::new(&cfg.user_agent, cfg.retries).unwrap());
    let scraper = Arc::new(Scraper::new((*http).clone()));
    let (events, _rx) = mpsc::channel(256);
    Engine::new(cfg, http, scraper, events)
}

#[tokio::test]
async fn fetches_every_segment_in_playlist_order() {
    let segments: Vec<Vec<u8>> = (0..24).map(segment).collect();
    let base = serve(segments.clone()).await;
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("Episode S01E001.mkv");

    let fetched = engine(8)
        .download_stream(1, "S01E001", &format!("{base}/master.m3u8"), &dest, None)
        .await
        .unwrap();

    let Fetched::Playlists { video, audio } = fetched else {
        panic!("expected playlist output");
    };
    assert!(audio.is_none());
    let data = tokio::fs::read(&video).await.unwrap();
    let expected: Vec<u8> = segments.concat();
    assert_eq!(data.len(), expected.len());
    assert!(data == expected, "segments were not written in order");
}

#[tokio::test]
async fn resumes_from_a_saved_partial_download() {
    let segments: Vec<Vec<u8>> = (0..16).map(segment).collect();
    let base = serve(segments.clone()).await;
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("Episode S01E002.mkv");
    let stream_url = format!("{base}/master.m3u8");

    let (temp_dir, prefix) = temp_prefix(&dest, &stream_url);
    tokio::fs::create_dir_all(&temp_dir).await.unwrap();
    let video = temp_dir.join(format!("{prefix}.video.ts"));

    let already: Vec<u8> = segments[..6].concat();
    tokio::fs::write(&video, &already).await.unwrap();
    let state = serde_json::json!({
        "url": format!("{base}/v.m3u8"),
        "segments_done": 6,
        "bytes": already.len(),
        "total": 16,
    });
    tokio::fs::write(
        temp_dir.join(format!("{prefix}.video.ts.part.json")),
        serde_json::to_vec(&state).unwrap(),
    )
    .await
    .unwrap();

    let fetched = engine(4)
        .download_stream(2, "S01E002", &stream_url, &dest, None)
        .await
        .unwrap();
    let Fetched::Playlists { video, .. } = fetched else {
        panic!("expected playlist output");
    };
    let data = tokio::fs::read(&video).await.unwrap();
    assert_eq!(data, segments.concat());
}

mod pipeline {
    use super::*;
    use axum::{routing::get, Router};
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::time::Duration;
    use tokio::sync::Notify;

    async fn start(app: Router) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn direct_file_uses_a_single_get_and_keeps_the_probe_bytes() {
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let body = [0xff, 0x00, 0x80, 0x01].repeat(150_000);
        let payload = body.clone();
        let url = start(Router::new().route(
            "/",
            get(move || async move {
                count.fetch_add(1, SeqCst);
                payload
            }),
        ))
        .await;
        let dir = tempfile::tempdir().unwrap();
        let result = engine(2)
            .download_stream(1, "test", &url, &dir.path().join("e.mp4"), None)
            .await
            .unwrap();
        let Fetched::Direct(path) = result else {
            panic!("expected direct file")
        };
        assert_eq!(calls.load(SeqCst), 1);
        assert_eq!(std::fs::read(path).unwrap(), body);
    }

    #[tokio::test]
    async fn stalled_head_allows_lookahead_and_root_is_fetched_once() {
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let wait = Arc::new(Notify::new());
        let release = wait.clone();
        let app = Router::new()
            .route(
                "/",
                get(move || async move {
                    count.fetch_add(1, SeqCst);
                    "#EXTM3U\n0.ts\n1.ts\n2.ts\n#EXT-X-ENDLIST\n"
                }),
            )
            .route(
                "/0.ts",
                get(move || async move {
                    wait.notified().await;
                    "a"
                }),
            )
            .route("/1.ts", get(|| async { "b" }))
            .route(
                "/2.ts",
                get(move || async move {
                    release.notify_one();
                    "c"
                }),
            );
        let url = start(app).await;
        let dir = tempfile::tempdir().unwrap();
        let result = tokio::time::timeout(
            Duration::from_secs(5),
            engine(2).download_stream(1, "test", &url, &dir.path().join("e.mkv"), None),
        )
        .await
        .expect("third segment must start while the first is stalled")
        .unwrap();
        let Fetched::Playlists { video, .. } = result else {
            panic!("expected HLS")
        };
        assert_eq!(calls.load(SeqCst), 1);
        assert_eq!(std::fs::read(video).unwrap(), b"abc");
    }

    #[tokio::test]
    async fn tracks_overlap_under_one_request_budget() {
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let seen = peak.clone();
        let barrier = Arc::new(tokio::sync::Barrier::new(2));
        let app = Router::new()
            .route("/", get(|| async {
                "#EXTM3U\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"s\",NAME=\"de\",URI=\"audio\"\n#EXT-X-STREAM-INF:BANDWIDTH=4000000,AUDIO=\"s\"\nvideo\n"
            }))
            .route("/video", get(|| async { "#EXTM3U\nv0\nv1\nv2\n#EXT-X-ENDLIST\n" }))
            .route("/audio", get(|| async { "#EXTM3U\na0\na1\na2\n#EXT-X-ENDLIST\n" }))
            .fallback(move |uri: axum::http::Uri| async move {
                let n = active.fetch_add(1, SeqCst)+1;
                seen.fetch_max(n, SeqCst);
                if uri.path().ends_with('0') { barrier.wait().await; }
                tokio::time::sleep(Duration::from_millis(10)).await;
                active.fetch_sub(1, SeqCst);
                uri.path().to_string()
            });
        let dir = tempfile::tempdir().unwrap();
        let url = start(app).await;
        let result = tokio::time::timeout(
            Duration::from_secs(5),
            engine(2).download_stream(1, "test", &url, &dir.path().join("e.mkv"), None),
        )
        .await
        .expect("audio and video must progress together")
        .unwrap();
        let Fetched::Playlists { video, audio } = result else {
            panic!("expected HLS")
        };
        assert_eq!(peak.load(SeqCst), 2);
        assert_eq!(std::fs::read(video).unwrap(), b"/v0/v1/v2");
        assert_eq!(std::fs::read(audio.unwrap()).unwrap(), b"/a0/a1/a2");
    }

    #[tokio::test]
    async fn retries_a_truncated_segment_body_without_appending_the_partial_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/seg", listener.local_addr().unwrap());
        tokio::spawn(async move {
            for body in ["ab", "abcd"] {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut line = Vec::new();
                while !line.ends_with(b"\r\n\r\n") {
                    line.push(socket.read_u8().await.unwrap());
                }
                socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\n{body}").as_bytes()).await.unwrap();
                socket.shutdown().await.unwrap();
            }
        });
        let http = Http::new("test", 2).unwrap();
        assert_eq!(&http.bytes(&url, &[]).await.unwrap()[..], b"abcd");
    }

    #[tokio::test]
    async fn failed_transfer_reuses_only_the_flushed_prefix() {
        use axum::http::StatusCode;
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let failures = Arc::new(AtomicUsize::new(0));
        let app = Router::new()
            .route(
                "/",
                get(|| async { "#EXTM3U\n0.ts\n1.ts\n#EXT-X-ENDLIST\n" }),
            )
            .route(
                "/0.ts",
                get(move || async move {
                    count.fetch_add(1, SeqCst);
                    "first"
                }),
            )
            .route(
                "/1.ts",
                get(move || async move {
                    if failures.fetch_add(1, SeqCst) == 0 {
                        (StatusCode::NOT_FOUND, "missing")
                    } else {
                        (StatusCode::OK, "second")
                    }
                }),
            );
        let dir = tempfile::tempdir().unwrap();
        let url = start(app).await;
        let dest = dir.path().join("e.mkv");
        let engine = engine(1);
        assert!(engine
            .download_stream(1, "test", &url, &dest, None)
            .await
            .is_err());
        let result = engine
            .download_stream(2, "test", &url, &dest, None)
            .await
            .unwrap();
        let Fetched::Playlists { video, .. } = result else {
            panic!("expected HLS")
        };
        assert_eq!(calls.load(SeqCst), 1);
        assert_eq!(std::fs::read(video).unwrap(), b"firstsecond");
    }
}
