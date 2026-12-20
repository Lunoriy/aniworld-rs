# Changelog

## v0.1.4 — Download engine performance

- Stream direct media from a single HTTP response, removing duplicate transfers.
- Schedule HLS video and audio concurrently with a shared per-episode request budget.
- Continue fetching around delayed segments while writing media in playback order.
- Adapt concurrency in response to server congestion.
- Reuse segment buffers and retry interrupted response bodies.
- Preserve flushed HLS checkpoints for resume.

### Local performance measurements

| Scenario | v0.1.3 engine | v0.1.4 engine | Time saved |
| --- | ---: | ---: | ---: |
| Direct MP4 (8.6 MiB) | 201 ms | 46 ms | 77.1% |
| Single-track HLS | 383 ms | 374 ms | 2.3% |
| Single-track HLS with delayed segments | 769 ms | 513 ms | 33.3% |
| Separate HLS video/audio | 617 ms | 600 ms | 2.8% |
| Separate HLS video/audio with delayed segments | 997 ms | 650 ms | 34.8% |

Median time to the finished file across seven runs per version per scenario on a local HTTP server. The smaller uniform-HLS differences are within run-to-run variation. Actual network throughput depends on the host. See [PR #1](https://github.com/Lunoriy/aniworld-rs/pull/1) for the full methodology.

The CLI, TUI and web interface remain unchanged. The README has been rewritten to reflect the new engine.
