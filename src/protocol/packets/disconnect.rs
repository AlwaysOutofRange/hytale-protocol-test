use super::Packet;
use crate::protocol::codec::reader::PacketReader;
use crate::protocol::codec::writer::PacketWriter;
use anyhow::Context;

#[derive(Debug, Copy, Clone)]
#[repr(u8)]
pub enum DisconnectType {
    Disconnect = 0,
    Crash = 1,
}

#[derive(Debug)]
pub struct DisconnectPacket {
    // TODO: Some reasons don't work because god know why but idc its fine
    pub reason_present: bool,
    pub reason: String,
    pub disconnect_type: DisconnectType,
}

impl Default for DisconnectPacket {
    fn default() -> Self {
        Self {
            reason_present: false,
            reason: String::from(""),
            disconnect_type: DisconnectType::Disconnect,
        }
    }
}

impl Packet for DisconnectPacket {
    fn get_id(&self) -> i32 {
        1
    }

    fn serialize(&self, buffer: &mut Vec<u8>) {
        let mut writer = PacketWriter::new();

        // Java format: Byte 0 = null bits (bit 0 = 1 if reason is present)
        if self.reason_present {
            writer.write_u8(1);
        } else {
            writer.write_u8(0);
        }
        writer.write_u8(self.disconnect_type as u8);
        writer.write_string(&self.reason).unwrap();

        buffer.extend_from_slice(&writer.into_inner());
    }

    fn deserialize(buffer: &[u8]) -> anyhow::Result<Self> {
        let mut reader = PacketReader::new(buffer);

        // Read null bits byte
        let null_bits = reader.read_u8().context("read null bits")?;

        // Read disconnect type
        let disconnect_type = match reader.read_u8().context("read disconnect type")? {
            0 => DisconnectType::Disconnect,
            1 => DisconnectType::Crash,
            other => return Err(anyhow::anyhow!("invalid disconnect type value: {}", other)),
        };

        let mut reason_present = false;

        // Read reason if present (nullBits & 1 != 0)
        let reason = if (null_bits & 1) != 0 {
            reason_present = true;
            reader.read_string().context("read reason")?
        } else {
            String::new()
        };

        Ok(DisconnectPacket {
            reason_present,
            reason,
            disconnect_type,
        })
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

        // Size = 1 byte (null bits) + 1 byte (disconnect type) + varint length + string length

        let reason_len = if self.reason_present {
            self.reason.len() as u32
        } else {
            0
        };
        2 + varint_len(reason_len) + reason_len as usize
    }
}
