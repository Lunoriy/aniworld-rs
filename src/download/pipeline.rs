//! One request budget across tracks, independent ordering per track.
use std::collections::BTreeMap;
use std::time::Duration;

use futures::{stream::FuturesUnordered, StreamExt};

use super::*;

struct Output {
    path: PathBuf,
    file: BufWriter<File>,
    state: PartState,
}

impl Output {
    async fn checkpoint(&mut self) -> Result<()> {
        // Never record bytes that are still buffered in this process.
        self.file.flush().await?;
        if self.state.segments_done > 0 {
            self.state.save(&self.path).await?;
        }
        Ok(())
    }
}

struct Source {
    segments: std::vec::IntoIter<hls::Segment>,
    submitted: usize,
    next: usize,
    ready: BTreeMap<usize, Bytes>,
    ready_bytes: usize,
}

impl Engine {
    pub(super) async fn download_tracks(
        &self,
        id: u64,
        label: &str,
        tracks: Vec<(String, PathBuf, hls::MediaPlaylist)>,
        headers: &[(&str, &str)],
    ) -> Result<mux::Fetched> {
        let mut sources = Vec::new();
        let mut outputs = Vec::new();
        for (url, base, playlist) in tracks {
            let path = PathBuf::from(format!("{}{}", base.display(), playlist.container));
            let total = playlist.segments.len() as u64;
            let mut state = PartState {
                url,
                total,
                ..Default::default()
            };
            if self.cfg.resume {
                if let Some(saved) = PartState::load(&path) {
                    if saved.url == state.url
                        && saved.total == total
                        && saved.segments_done > 0
                        && saved.segments_done <= total
                        && saved.bytes > 0
                        && path.metadata().is_ok_and(|m| m.len() >= saved.bytes)
                    {
                        state = saved;
                        self.stage(
                            id,
                            &format!("resuming at segment {}/{total}", state.segments_done),
                        );
                    }
                }
            }
            if state.segments_done == 0 {
                PartState::remove(&path);
            }
            let mut file = open_for_append(&path, state.bytes).await?;
            if state.segments_done == 0 {
                if let Some(init) = &playlist.init {
                    let data = self
                        .http
                        .bytes(init, headers)
                        .await
                        .context("init segment")?;
                    file.write_all(&data).await?;
                    state.bytes += data.len() as u64;
                }
            }
            let mut segments = playlist.segments.into_iter();
            if state.segments_done > 0 {
                segments.nth(state.segments_done as usize - 1);
            }
            sources.push(Source {
                segments,
                submitted: 0,
                next: 0,
                ready: BTreeMap::new(),
                ready_bytes: 0,
            });
            outputs.push(Output { path, file, state });
        }

        let fetcher = SegmentFetcher {
            http: self.http.clone(),
            keys: Mutex::new(HashMap::new()),
            limiter: self.limiter.clone(),
            cancel: self.cancel.clone(),
            congested: AtomicBool::new(false),
        };
        // Bounded handoff keeps the network active while the writer awaits disk.
        // On a failed request, drain the contiguous prefix before saving it.
        let (tx, rx) = mpsc::channel(2);
        let (network, disk) = tokio::join!(
            fetcher.run(sources, self.cfg.concurrency.max(1), headers, tx),
            self.write_tracks(id, label, &mut outputs, rx),
        );
        disk?;
        network?;
        for output in &outputs {
            PartState::remove(&output.path);
        }
        Ok(mux::Fetched::Playlists {
            video: outputs[0].path.clone(),
            audio: outputs.get(1).map(|o| o.path.clone()),
        })
    }

    async fn write_tracks(
        &self,
        id: u64,
        label: &str,
        outputs: &mut [Output],
        mut rx: mpsc::Receiver<(usize, Bytes)>,
    ) -> Result<()> {
        let total: u64 = outputs.iter().map(|o| o.state.total).sum();
        let mut done: u64 = outputs.iter().map(|o| o.state.segments_done).sum();
        let mut bytes: u64 = outputs.iter().map(|o| o.state.bytes).sum();
        let mut last_tick = Instant::now();
        let mut last_bytes = bytes;
        let mut speed = 0.0;
        while let Some((track, data)) = rx.recv().await {
            let out = &mut outputs[track];
            out.file.write_all(&data).await?;
            out.state.bytes += data.len() as u64;
            out.state.segments_done += 1;
            bytes += data.len() as u64;
            done += 1;
            let elapsed = last_tick.elapsed().as_secs_f64();
            if elapsed >= 0.4 {
                speed = (bytes - last_bytes) as f64 / elapsed;
                last_bytes = bytes;
                last_tick = Instant::now();
            }
            self.progress(id, label, done, total, bytes, speed);
            if out.state.segments_done % 32 == 0 && out.state.segments_done < out.state.total {
                out.checkpoint().await?;
            }
        }
        for out in outputs {
            if done == total {
                out.file.flush().await?;
            } else {
                out.checkpoint().await?;
            }
        }
        Ok(())
    }
}

impl SegmentFetcher {
    async fn run(
        &self,
        mut sources: Vec<Source>,
        cap: usize,
        headers: &[(&str, &str)],
        tx: mpsc::Sender<(usize, Bytes)>,
    ) -> Result<()> {
        let mut active = FuturesUnordered::new();
        let mut cursor = 0;
        let mut limit = cap;
        let mut sample = Instant::now();
        let mut sample_bytes = 0u64;
        let mut previous_rate = 0.0;
        // Allow a short gap to be overtaken, but never queue a whole episode
        // behind a stalled request. Count both in-flight and completed segments.
        let window = cap.saturating_add(cap.saturating_mul(3).min(32));
        // Stop scheduling for a track when its out-of-order backlog reaches
        // 8 MiB. Requests already in flight can still finish.
        const BACKLOG: usize = 8 * 1024 * 1024;
        loop {
            if self.cancel.load(Ordering::SeqCst) {
                return Err(Cancelled.into());
            }
            if self.congested.swap(false, Ordering::Relaxed) {
                limit = (limit / 2).max(1);
                sample = Instant::now();
                sample_bytes = 0;
                previous_rate = 0.0;
            } else if limit < cap && sample.elapsed() >= Duration::from_secs(1) {
                // Recover a slot after a stable or improving throughput sample.
                let rate = sample_bytes as f64 / sample.elapsed().as_secs_f64();
                if rate > 0.0 && rate >= previous_rate * 0.9 {
                    limit += 1;
                }
                previous_rate = rate;
                sample = Instant::now();
                sample_bytes = 0;
            }
            while active.len() < limit {
                let Some(track) = (0..sources.len())
                    .map(|i| (cursor + i) % sources.len())
                    .find(|&i| {
                        let source = &sources[i];
                        source.segments.len() > 0
                            && source.submitted - source.next < window
                            && source.ready_bytes < BACKLOG
                    })
                else {
                    break;
                };
                let source = &mut sources[track];
                let segment = source.segments.next().expect("nonempty source");
                let index = source.submitted;
                source.submitted += 1;
                cursor = (track + 1) % sources.len();
                active.push(async move { (track, index, self.fetch(&segment, headers).await) });
            }
            let item = tokio::select! {
                _ = tx.closed() => return Ok(()),
                item = active.next() => item,
            };
            let Some((track, index, result)) = item else {
                return Ok(());
            };
            let source = &mut sources[track];
            let data = result?;
            sample_bytes += data.len() as u64;
            source.ready_bytes += data.len();
            source.ready.insert(index, data);
            while let Some(data) = source.ready.remove(&source.next) {
                source.ready_bytes -= data.len();
                if tx.send((track, data)).await.is_err() {
                    return Ok(());
                }
                source.next += 1;
            }
        }
    }
}
