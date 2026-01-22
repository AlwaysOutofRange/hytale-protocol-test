use anyhow::{Context, Result};

pub struct PacketWriter {
    buf: Vec<u8>,
}

impl PacketWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            buf: Vec::with_capacity(capacity),
        }
    }

    pub fn into_inner(self) -> Vec<u8> {
        self.buf
    }

    pub fn write_u8(&mut self, value: u8) {
        self.buf.push(value);
    }

    pub fn write_u32_le(&mut self, value: u32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_bytes(&mut self, value: &[u8]) {
        self.buf.extend_from_slice(value);
    }

    pub fn write_varint(&mut self, mut value: u32) {
        while (value & !0x7f) != 0 {
            self.buf.push(((value & 0x7f) as u8) | 0x80);
            value >>= 7;
        }
        self.buf.push(value as u8);
    }

    pub fn write_string(&mut self, value: &str) -> Result<()> {
        let len = u32::try_from(value.len()).context("string too long")?;
        self.write_varint(len);
        self.write_bytes(value.as_bytes());
        Ok(())
    }

    pub fn write_uuid(&mut self, value: &str) -> Result<()> {
        let mut out = [0u8; 16];
        let mut idx = 0;
        let mut iter = value.bytes().filter(|b| *b != b'-');
        while idx < 16 {
            let hi = iter.next().context("uuid is too short")?;
            let lo = iter.next().context("uuid is too short")?;
            out[idx] = (hex_val(hi)? << 4) | hex_val(lo)?;
            idx += 1;
        }
        if iter.next().is_some() {
            return Err(anyhow::anyhow!("uuid has extra characters"));
        }
        self.write_bytes(&out);
        Ok(())
    }

    pub fn write_fixed_string(&mut self, value: &str, len: usize) -> Result<()> {
        if value.len() != len {
            return Err(anyhow::anyhow!(
                "fixed string length mismatch (expected {len})"
            ));
        }
        self.write_bytes(value.as_bytes());
        Ok(())
    }

    /// Writes a protocol hash in the most appropriate format
    /// If the hash is exactly 64 hex characters, writes it as a fixed string
    /// Otherwise writes it as a regular varint-length string
    pub fn write_protocol_hash(&mut self, value: &str) -> Result<()> {
        if value.len() == 64 && Self::is_ascii_hex(value.as_bytes()) {
            // Write as fixed 64-character hex string
            self.write_fixed_string(value, 64)
        } else {
            // Write as regular varint-length string
            self.write_string(value)
        }
    }

    /// Checks if bytes are valid ASCII hex characters (0-9, a-f, A-F)
    pub fn is_ascii_hex(bytes: &[u8]) -> bool {
        bytes.iter().all(|b: &u8| b.is_ascii_hexdigit())
    }
}

fn hex_val(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(anyhow::anyhow!("invalid hex character")),
    }
}
