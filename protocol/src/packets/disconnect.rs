use super::Packet;
use crate::codec::reader::PacketReader;
use crate::codec::writer::PacketWriter;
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
    pub reason: Option<String>,
    pub disconnect_type: DisconnectType,
}

impl Default for DisconnectPacket {
    fn default() -> Self {
        Self {
            reason: None,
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
        if self.reason.is_some() {
            writer.write_u8(1);
        } else {
            writer.write_u8(0);
        }
        writer.write_u8(self.disconnect_type as u8);

        if let Some(reason) = &self.reason {
            writer.write_string(&reason).unwrap();
        }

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

        // Read reason if present (nullBits & 1 != 0)
        let reason = if (null_bits & 1) != 0 {
            Some(reader.read_string().context("read reason")?)
        } else {
            None
        };

        Ok(DisconnectPacket {
            reason,
            disconnect_type,
        })
    }

    fn compute_size(&self) -> usize {
        let reason_len = if let Some(reason) = &self.reason {
            reason.len() as u32
        } else {
            0
        };
        2 + super::varint_len(reason_len) + reason_len as usize
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
