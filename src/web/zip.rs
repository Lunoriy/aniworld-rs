//! Minimal ZIP writer for library downloads.
//!
//! Media files are already compressed, so entries are stored (no deflate).
//! The archive is written into an in-memory pipe and streamed to the browser,
//! which keeps memory flat and needs no temporary file on disk.

use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use axum::body::Body;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWrite, AsyncWriteExt};
use tokio_util::io::ReaderStream;

pub struct Entry {
    pub path: PathBuf,
    /// Name inside the archive, with `/` separators.
    pub name: String,
    pub modified: Option<SystemTime>,
}

/// Stream a ZIP of `entries` without buffering the archive.
///
/// The exact archive size is computed first so the response can carry a
/// `Content-Length`; iOS Safari shows no progress and drops long chunked
/// downloads without it.
pub async fn archive(entries: Vec<Entry>) -> anyhow::Result<(Body, u64)> {
    let mut offset: u64 = 0;
    let mut central_len: u64 = 0;
    for entry in &entries {
        let size = tokio::fs::metadata(&entry.path).await?.len();
        central_len += central_len_for(&entry.name, size, offset);
        offset += local_len(&entry.name, size) + size;
    }
    let cd_offset = offset;
    let total = cd_offset + central_len + end_len(entries.len() as u64, central_len, cd_offset);

    let (writer, reader) = tokio::io::duplex(256 * 1024);
    tokio::spawn(async move {
        if let Err(err) = write_archive(writer, entries).await {
            eprintln!("zip: {err:#}");
        }
    });
    Ok((Body::from_stream(ReaderStream::new(reader)), total))
}

fn local_len(name: &str, size: u64) -> u64 {
    30 + name.len() as u64 + if size > u32::MAX as u64 { 20 } else { 0 }
}

fn central_len_for(name: &str, size: u64, offset: u64) -> u64 {
    let big_size = size > u32::MAX as u64;
    let big_offset = offset > u32::MAX as u64;
    let extra = if big_size || big_offset {
        4 + 16 + if big_offset { 8 } else { 0 }
    } else {
        0
    };
    46 + name.len() as u64 + extra
}

fn end_len(count: u64, cd_size: u64, cd_offset: u64) -> u64 {
    let big = count > u16::MAX as u64 || cd_size > u32::MAX as u64 || cd_offset > u32::MAX as u64;
    22 + if big { 56 + 20 } else { 0 }
}

async fn write_archive<W: AsyncWrite + Unpin>(mut out: W, entries: Vec<Entry>) -> Result<()> {
    let mut central: Vec<u8> = Vec::new();
    let mut written: u64 = 0;
    let mut count: u64 = 0;
    let mut buf = vec![0u8; 128 * 1024];

    for entry in entries {
        let mut file = tokio::fs::File::open(&entry.path).await?;
        let (crc, size) = {
            let mut crc = Crc32::new();
            let mut size = 0u64;
            loop {
                let read = file.read(&mut buf).await?;
                if read == 0 {
                    break;
                }
                crc.update(&buf[..read]);
                size += read as u64;
            }
            (crc.finish(), size)
        };

        let (time, date) = dos_time(entry.modified);
        let offset = written;
        let head = local_header(&entry.name, crc, size, time, date);
        out.write_all(&head).await?;
        written += head.len() as u64;

        file.seek(std::io::SeekFrom::Start(0)).await?;
        loop {
            let read = file.read(&mut buf).await?;
            if read == 0 {
                break;
            }
            out.write_all(&buf[..read]).await?;
            written += read as u64;
        }

        central.extend(central_header(&entry.name, crc, size, offset, time, date));
        count += 1;
    }

    let cd_offset = written;
    let cd_size = central.len() as u64;
    out.write_all(&central).await?;
    write_end(&mut out, count, cd_size, cd_offset).await?;
    out.flush().await?;
    Ok(())
}

fn local_header(name: &str, crc: u32, size: u64, time: u16, date: u16) -> Vec<u8> {
    let big = size > u32::MAX as u64;
    let name = name.as_bytes();
    let mut out = Vec::with_capacity(30 + name.len() + 20);
    out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
    out.extend_from_slice(&(if big { 45u16 } else { 20 }).to_le_bytes());
    out.extend_from_slice(&0x0800u16.to_le_bytes()); // names are UTF-8
    out.extend_from_slice(&0u16.to_le_bytes()); // stored
    out.extend_from_slice(&time.to_le_bytes());
    out.extend_from_slice(&date.to_le_bytes());
    out.extend_from_slice(&crc.to_le_bytes());
    let short = if big { u32::MAX } else { size as u32 };
    out.extend_from_slice(&short.to_le_bytes());
    out.extend_from_slice(&short.to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&(if big { 20u16 } else { 0u16 }).to_le_bytes());
    out.extend_from_slice(name);
    if big {
        out.extend_from_slice(&0x0001u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
    }
    out
}

fn central_header(name: &str, crc: u32, size: u64, offset: u64, time: u16, date: u16) -> Vec<u8> {
    let big_size = size > u32::MAX as u64;
    let big_offset = offset > u32::MAX as u64;
    let mut extra = Vec::new();
    if big_size || big_offset {
        let mut payload = Vec::new();
        payload.extend_from_slice(&size.to_le_bytes());
        payload.extend_from_slice(&size.to_le_bytes());
        if big_offset {
            payload.extend_from_slice(&offset.to_le_bytes());
        }
        extra.extend_from_slice(&0x0001u16.to_le_bytes());
        extra.extend_from_slice(&(payload.len() as u16).to_le_bytes());
        extra.extend_from_slice(&payload);
    }
    let name = name.as_bytes();
    let mut out = Vec::new();
    out.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
    out.extend_from_slice(&45u16.to_le_bytes()); // version made by
    out.extend_from_slice(&(if big_size || big_offset { 45u16 } else { 20 }).to_le_bytes());
    out.extend_from_slice(&0x0800u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&time.to_le_bytes());
    out.extend_from_slice(&date.to_le_bytes());
    out.extend_from_slice(&crc.to_le_bytes());
    let short = if big_size { u32::MAX } else { size as u32 };
    out.extend_from_slice(&short.to_le_bytes());
    out.extend_from_slice(&short.to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&(extra.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment
    out.extend_from_slice(&0u16.to_le_bytes()); // disk
    out.extend_from_slice(&0u16.to_le_bytes()); // internal attributes
    out.extend_from_slice(&0u32.to_le_bytes()); // external attributes
    out.extend_from_slice(&(if big_offset { u32::MAX } else { offset as u32 }).to_le_bytes());
    out.extend_from_slice(name);
    out.extend_from_slice(&extra);
    out
}

async fn write_end<W: AsyncWrite + Unpin>(
    out: &mut W,
    count: u64,
    cd_size: u64,
    cd_offset: u64,
) -> Result<()> {
    let big = count > u16::MAX as u64 || cd_size > u32::MAX as u64 || cd_offset > u32::MAX as u64;
    if big {
        let mut rec = Vec::new();
        rec.extend_from_slice(&0x0606_4b50u32.to_le_bytes());
        rec.extend_from_slice(&44u64.to_le_bytes());
        rec.extend_from_slice(&45u16.to_le_bytes());
        rec.extend_from_slice(&45u16.to_le_bytes());
        rec.extend_from_slice(&0u32.to_le_bytes());
        rec.extend_from_slice(&0u32.to_le_bytes());
        rec.extend_from_slice(&count.to_le_bytes());
        rec.extend_from_slice(&count.to_le_bytes());
        rec.extend_from_slice(&cd_size.to_le_bytes());
        rec.extend_from_slice(&cd_offset.to_le_bytes());
        out.write_all(&rec).await?;

        let mut loc = Vec::new();
        loc.extend_from_slice(&0x0706_4b50u32.to_le_bytes());
        loc.extend_from_slice(&0u32.to_le_bytes());
        loc.extend_from_slice(&(cd_offset + cd_size).to_le_bytes());
        loc.extend_from_slice(&1u32.to_le_bytes());
        out.write_all(&loc).await?;
    }

    let mut eocd = Vec::new();
    eocd.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&(count.min(u16::MAX as u64) as u16).to_le_bytes());
    eocd.extend_from_slice(&(count.min(u16::MAX as u64) as u16).to_le_bytes());
    eocd.extend_from_slice(&(cd_size.min(u32::MAX as u64) as u32).to_le_bytes());
    eocd.extend_from_slice(&(cd_offset.min(u32::MAX as u64) as u32).to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    out.write_all(&eocd).await?;
    Ok(())
}

fn dos_time(time: Option<SystemTime>) -> (u16, u16) {
    let secs = time
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    let year = year.clamp(1980, 2107) as u16;
    let date = ((year - 1980) << 9) | ((month as u16) << 5) | day as u16;
    let clock = (((rest / 3600) as u16) << 11)
        | ((((rest % 3600) / 60) as u16) << 5)
        | ((rest % 60) / 2) as u16;
    (clock, date)
}

/// Days since 1970-01-01 to (year, month, day), Howard Hinnant's algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

struct Crc32(u32);

impl Crc32 {
    fn new() -> Self {
        Self(0)
    }

    fn update(&mut self, data: &[u8]) {
        let mut crc = !self.0;
        for byte in data {
            crc = CRC_TABLE[((crc ^ *byte as u32) & 0xff) as usize] ^ (crc >> 8);
        }
        self.0 = !crc;
    }

    fn finish(&self) -> u32 {
        self.0
    }
}

static CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 == 1 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

/// Seconds since the epoch as a `SystemTime`.
pub fn modified_at(seconds: u64) -> Option<SystemTime> {
    (seconds > 0).then(|| UNIX_EPOCH + Duration::from_secs(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dos_time_round_trips_a_known_date() {
        let time = UNIX_EPOCH + Duration::from_secs(1_701_000_000); // 2023-11-26 12:00 UTC
        let (clock, date) = dos_time(Some(time));
        assert_eq!(date >> 9, 2023 - 1980);
        assert_eq!((date >> 5) & 0xf, 11);
        assert_eq!(date & 0x1f, 26);
        assert_eq!(clock >> 11, 12);
    }

    #[test]
    fn crc32_matches_the_reference_value() {
        let mut crc = Crc32::new();
        crc.update(b"123456789");
        assert_eq!(crc.finish(), 0xCBF4_3926);
    }

    #[tokio::test]
    async fn archive_has_a_local_header_and_an_end_record() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        tokio::fs::write(&path, b"hello").await.unwrap();
        let entries = vec![Entry {
            path,
            name: "show/a.txt".into(),
            modified: None,
        }];
        let mut out = Vec::new();
        write_archive(&mut out, entries).await.unwrap();
        assert_eq!(&out[..4], b"PK\x03\x04");
        assert!(out.windows(4).any(|w| w == b"PK\x05\x06"));
        assert!(out.windows(4).any(|w| w == b"PK\x01\x02"));
    }
}
