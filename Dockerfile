# Build from source, then ship the binary with ffmpeg in a small image.
FROM rust:1.82-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates ffmpeg \
  && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/aniworld-rs /usr/local/bin/aniworld
ENV ANIWORLD_DOWNLOAD_PATH=/downloads
VOLUME ["/downloads"]
EXPOSE 8080
ENTRYPOINT ["aniworld"]
CMD ["web", "--host", "0.0.0.0", "--port", "8080"]
