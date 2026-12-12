# Build from source, then ship the binary with ffmpeg in a small image.
FROM rust:bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
RUN cargo fetch
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates ffmpeg \
  && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/aniworld-rs /usr/local/bin/aniworld
ENV ANIWORLD_DOWNLOAD_PATH=/downloads \
    ANIWORLD_WEB_STATE=/config/web.json
VOLUME ["/downloads", "/config"]
EXPOSE 8080
ENTRYPOINT ["aniworld"]
CMD ["web", "--host", "0.0.0.0", "--port", "8080"]
