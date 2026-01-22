use anyhow::{Context, Result};
use std::io::Cursor;

pub struct PacketReader<'a> {
    cursor: Cursor<&'a [u8]>,
}

impl<'a> PacketReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(buf),
        }
    }

    pub fn position(&self) -> u64 {
        self.cursor.position()
    }

    pub fn set_position(&mut self, pos: u64) {
        self.cursor.set_position(pos);
    }

    pub fn as_slice(&self) -> &[u8] {
        self.cursor.get_ref()
    }

    pub fn remaining(&self) -> usize {
        let pos = self.cursor.position() as usize;
        self.cursor.get_ref().len().saturating_sub(pos)
    }

    pub fn peek_bytes(&self, len: usize) -> Vec<u8> {
        let pos = self.cursor.position() as usize;
        let end = (pos + len).min(self.cursor.get_ref().len());
        self.cursor.get_ref()[pos..end].to_vec()
    }

    pub fn read_u8(&mut self) -> Result<u8> {
        let mut buf = [0u8; 1];
        self.read_exact(&mut buf).context("read u8")?;
        Ok(buf[0])
    }

    pub fn read_u32_le(&mut self) -> Result<u32> {
        let mut buf = [0u8; 4];
        self.read_exact(&mut buf).context("read u32 le")?;
        Ok(u32::from_le_bytes(buf))
    }

    pub fn read_bytes(&mut self, len: usize) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; len];
        self.read_exact(&mut buf).context("read bytes")?;
        Ok(buf)
    }

    pub fn read_varint(&mut self) -> Result<u32> {
        let mut value = 0u32;
        let mut shift = 0u32;
        for _ in 0..5 {
            let byte = self.read_u8().context("read varint byte")?;
            value |= ((byte & 0x7f) as u32) << shift;
            if (byte & 0x80) == 0 {
                return Ok(value);
            }
            shift += 7;
        }
        Err(anyhow::anyhow!("varint too long"))
    }

    pub fn read_string(&mut self) -> Result<String> {
        let len = self.read_varint().context("read string length")? as usize;
        let buf = self.read_bytes(len).context("read string bytes")?;
        let s = String::from_utf8(buf).context("parse string utf-8")?;
        Ok(s)
    }

    pub fn read_uuid(&mut self) -> Result<String> {
        let buf = self.read_bytes(16).context("read uuid bytes")?;
        Ok(format!(
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            buf[0],
            buf[1],
            buf[2],
            buf[3],
            buf[4],
            buf[5],
            buf[6],
            buf[7],
            buf[8],
            buf[9],
            buf[10],
            buf[11],
            buf[12],
            buf[13],
            buf[14],
            buf[15]
        ))
    }

    pub fn read_fixed_string(&mut self, len: usize) -> Result<String> {
        let buf = self.read_bytes(len).context("read fixed string bytes")?;
        let s = String::from_utf8(buf).context("parse fixed string utf-8")?;
        Ok(s)
    }

    /// Reads a protocol hash which can be in multiple formats:
    /// 1. Fixed 64-character hex string
    /// 2. Fixed 64-character hex string with a prefix byte
    /// 3. Regular varint-length string
    pub fn read_protocol_hash(&mut self) -> Result<String> {
        let pos = self.position() as usize;
        let buf = self.as_slice();
        if buf.len().saturating_sub(pos) >= 64 && Self::is_ascii_hex(&buf[pos..pos + 64]) {
            return self
                .read_fixed_string(64)
                .context("read protocol hash fixed");
        }
        if buf.len().saturating_sub(pos) >= 65 && Self::is_ascii_hex(&buf[pos + 1..pos + 65]) {
            let _ = self.read_u8().context("skip protocol hash prefix")?;
            return self
                .read_fixed_string(64)
                .context("read protocol hash fixed");
        }

        self.read_string().context("read protocol hash string")
    }

    /// Reads a language string with heuristic detection for language codes
    pub fn read_language(&mut self) -> Result<String> {
        let start = self.position() as usize;
        let buf = self.as_slice();
        let max = (start + 256).min(buf.len());
        let mut i = start;
        while i + 2 < max {
            let len = buf[i] as usize;
            if (2..=8).contains(&len) && i + 1 + len <= buf.len() {
                let slice = &buf[i + 1..i + 1 + len];
                if Self::is_language_code_bytes(slice) {
                    self.set_position(i as u64);
                    return self.read_string().context("read language string");
                }
            }
            i += 1;
        }

        self.read_string().context("read language string")
    }

    /// Checks if bytes are valid ASCII hex characters (0-9, a-f, A-F)
    pub fn is_ascii_hex(bytes: &[u8]) -> bool {
        bytes.iter().all(|b: &u8| b.is_ascii_hexdigit())
    }

    /// Checks if bytes form a valid language code (letters and hyphens only, must contain hyphen)
    pub fn is_language_code_bytes(value: &[u8]) -> bool {
        if !value.contains(&b'-') {
            return false;
        }
        value
            .iter()
            .all(|b| matches!(b, b'a'..=b'z' | b'A'..=b'Z' | b'-'))
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<()> {
        let start = self.cursor.position() as usize;
        let end = start + buf.len();
        let src = self.cursor.get_ref();
        if end > src.len() {
            return Err(anyhow::anyhow!("unexpected EOF"));
        }
        if end - start != buf.len() {
            return Err(anyhow::anyhow!("unexpected EOF"));
        }
        buf.copy_from_slice(&src[start..end]);
        self.cursor.set_position(end as u64);
        Ok(())
    }
}
