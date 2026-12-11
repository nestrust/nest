use serde::{Serialize, de::DeserializeOwned};
use std::{io, time::Duration};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

const DELIMITER: u8 = b'#';
const MAX_PREFIX: usize = 32;

#[derive(Clone, Debug)]
pub struct JsonSocketOptions {
    pub maxBufferSize: usize,
    pub messageReceiveTimeout: Duration,
    pub drainTimeout: Duration,
}
impl Default for JsonSocketOptions {
    fn default() -> Self {
        Self {
            maxBufferSize: 16 * 1024 * 1024,
            messageReceiveTimeout: Duration::from_secs(30),
            drainTimeout: Duration::from_secs(30),
        }
    }
}

pub struct JsonSocketReader<R> {
    reader: BufReader<R>,
    options: JsonSocketOptions,
}
impl<R: AsyncRead + Unpin> JsonSocketReader<R> {
    pub fn new(reader: R, options: JsonSocketOptions) -> Self {
        Self {
            reader: BufReader::new(reader),
            options,
        }
    }

    pub async fn readPacket<T: DeserializeOwned>(&mut self) -> io::Result<Option<T>> {
        let mut first = [0];
        if self.reader.read(&mut first).await? == 0 {
            return Ok(None);
        }
        let timeout = self.options.messageReceiveTimeout;
        let packet = tokio::time::timeout(timeout, self.readFrame(first[0]))
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "incomplete RPC packet"))??;
        serde_json::from_slice(&packet)
            .map(Some)
            .map_err(io::Error::other)
    }

    async fn readFrame(&mut self, mut next: u8) -> io::Result<Vec<u8>> {
        let mut units = 0usize;
        let mut prefix = 0;
        while next != DELIMITER {
            prefix += 1;
            if !next.is_ascii_digit() || prefix > MAX_PREFIX {
                return Err(invalid("invalid RPC packet length"));
            }
            units = units
                .checked_mul(10)
                .and_then(|size| size.checked_add(usize::from(next - b'0')))
                .filter(|size| *size <= self.options.maxBufferSize)
                .ok_or_else(|| invalid("RPC packet exceeds maximum length"))?;
            next = self.reader.read_u8().await?;
        }
        if units == 0 {
            return Err(invalid("empty RPC packet"));
        }
        let mut body = Vec::with_capacity(units.min(8192));
        while units > 0 {
            let buffer = self.reader.fill_buf().await?;
            if buffer.is_empty() {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            let mut offset = 0;
            while offset < buffer.len() && units > 0 {
                let width = utf8Width(buffer[offset])?;
                let end = offset + width;
                if end > buffer.len() {
                    break;
                }
                let encoded = &buffer[offset..end];
                units = units
                    .checked_sub(utf16Width(encoded)?)
                    .ok_or_else(|| invalid("RPC packet ends inside a UTF-16 character"))?;
                offset = end;
            }
            body.extend_from_slice(&buffer[..offset]);
            if offset == buffer.len() || units == 0 {
                self.reader.consume(offset);
                continue;
            }
            let width = utf8Width(buffer[offset])?;
            let partial = &buffer[offset..];
            let mut encoded = [0u8; 4];
            encoded[..partial.len()].copy_from_slice(partial);
            let used = partial.len();
            self.reader.consume(offset + used);
            self.reader.read_exact(&mut encoded[used..width]).await?;
            units = units
                .checked_sub(utf16Width(&encoded[..width])?)
                .ok_or_else(|| invalid("RPC packet ends inside a UTF-16 character"))?;
            body.extend_from_slice(&encoded[..width]);
        }
        Ok(body)
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn utf8Width(byte: u8) -> io::Result<usize> {
    match byte {
        0x00..=0x7f => Ok(1),
        0xc2..=0xdf => Ok(2),
        0xe0..=0xef => Ok(3),
        0xf0..=0xf4 => Ok(4),
        _ => Err(invalid("RPC packet contains invalid UTF-8")),
    }
}
fn utf16Width(encoded: &[u8]) -> io::Result<usize> {
    if encoded.len() == 1 {
        return Ok(1);
    }
    let character = std::str::from_utf8(encoded)
        .map_err(|_| invalid("RPC packet contains invalid UTF-8"))?
        .chars()
        .next()
        .ok_or_else(|| invalid("missing Unicode character"))?;
    Ok(character.len_utf16())
}

pub async fn writePacket<W: AsyncWrite + Unpin, T: Serialize>(
    writer: &mut W,
    packet: &T,
    options: &JsonSocketOptions,
) -> io::Result<()> {
    let body = serde_json::to_string(packet).map_err(io::Error::other)?;
    let units = body.encode_utf16().count();
    if units > options.maxBufferSize {
        return Err(invalid("RPC packet exceeds maximum length"));
    }
    let mut frame = format!("{units}#").into_bytes();
    frame.extend_from_slice(body.as_bytes());
    tokio::time::timeout(options.drainTimeout, writer.write_all(&frame))
        .await
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "RPC peer did not read pending response",
            )
        })?
}
