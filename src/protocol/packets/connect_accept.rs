use anyhow::Context;
use std::cmp::min;

use super::Packet;
use crate::protocol::codec::reader::PacketReader;
use crate::protocol::codec::writer::PacketWriter;

#[derive(Debug)]
pub struct ConnectAcceptPacket {
    pub password_challenge: Option<Vec<u8>>,
}

impl Default for ConnectAcceptPacket {
    fn default() -> Self {
        Self {
            password_challenge: None,
        }
    }
}

impl Packet for ConnectAcceptPacket {
    fn get_id(&self) -> i32 {
        14
    }

    fn serialize(&self, buffer: &mut Vec<u8>) {
        let mut writer = PacketWriter::new();

        let mut null_bits: u8 = 0;
        if self.password_challenge.is_some() {
            null_bits |= 1;
        }
        writer.write_u8(null_bits);

        if let Some(challenge) = &self.password_challenge {
            let len = min(challenge.len(), 64);
            writer.write_varint(len as u32);
            writer.write_bytes(&challenge[..len]);
        }

        buffer.extend_from_slice(&writer.into_inner());
    }

    fn deserialize(buffer: &[u8]) -> anyhow::Result<Self> {
        let mut reader = PacketReader::new(buffer);

        let null_bits = reader.read_u8().context("read null bits")?;

        let password_challenge = if (null_bits & 1) != 0 {
            // Read array length
            let length = reader.read_varint().context("read challenge length")? as usize;

            // Validate length
            if length > 64 {
                return Err(anyhow::anyhow!(
                    "PasswordChallenge exceeds max length 64, got {}",
                    length
                ));
            }

            reader
                .read_bytes(length)
                .context("read challenge bytes")?;

            Some(Vec::from(&reader.as_slice()[..length]))
        } else {
            None
        };

        Ok(ConnectAcceptPacket { password_challenge })
    }

    fn compute_size(&self) -> usize {
        fn varint_len(value: u32) -> usize {
            match value {
                0..=0x7F => 1,
                0x80..=0x3FFF => 2,
                0x4000..=0x1FFFFF => 3,
                0x200000..=0xFFFFFFF => 4,
                _ => 5,
            }
        }

        let mut size = 1; // null bits
        
        if let Some(challenge) = &self.password_challenge {
            let len = min(challenge.len(), 64) as u32;
            size += varint_len(len) + len as usize;
        }
        
        size
    }
}
