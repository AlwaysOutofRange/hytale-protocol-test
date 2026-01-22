use crate::protocol::codec::reader::PacketReader;
use crate::protocol::codec::writer::PacketWriter;
use anyhow::Context;

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum ClientType {
    Game = 0,
    Editor = 1,
}

#[derive(Debug)]
pub struct ConnectPacket {
    pub protocol_hash: String,
    pub client_type: ClientType,
    pub language: String,
    pub identity_token: String,
    pub uuid: String,
    pub username: String,
}

impl Default for ConnectPacket {
    fn default() -> Self {
        Self {
            protocol_hash: String::from(""),
            client_type: ClientType::Game,
            language: String::from(""),
            identity_token: String::from(""),
            uuid: String::from(""),
            username: String::from(""),
        }
    }
}

impl super::Packet for ConnectPacket {
    fn get_id(&self) -> i32 {
        0
    }

    fn serialize(&self, buffer: &mut Vec<u8>) {
        let mut writer = PacketWriter::new();
        // Write fields in the order they are parsed
        writer.write_protocol_hash(&self.protocol_hash).unwrap();
        writer.write_u8(self.client_type as u8);
        writer.write_uuid(&self.uuid).unwrap();
        writer.write_string(&self.language).unwrap();
        writer.write_string(&self.identity_token).unwrap();
        writer.write_string(&self.username).unwrap();
        buffer.extend_from_slice(&writer.into_inner());
    }

    fn deserialize(buffer: &[u8]) -> anyhow::Result<Self> {
        let mut reader = PacketReader::new(buffer);

        let protocol_hash = reader.read_protocol_hash().context("read protocol hash")?;
        let client_type = match reader.read_u8().context("read client type")? {
            0 => ClientType::Game,
            1 => ClientType::Editor,
            other => {
                return Err(anyhow::anyhow!("invalid client type value: {}", other));
            }
        };

        let uuid = reader.read_uuid().context("read uuid")?;
        let language = reader.read_language().context("read language")?;
        let identity_token = reader.read_string().context("read identity token")?;
        let username = reader.read_string().context("read username")?;

        Ok(ConnectPacket {
            protocol_hash,
            client_type,
            language,
            identity_token,
            uuid,
            username,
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
        let mut size = 0;
        // protocol_hash
        let hash_len = self.protocol_hash.len() as u32;
        size += varint_len(hash_len) + hash_len as usize;
        // client_type
        size += 1;
        // uuid (16 bytes)
        size += 16;
        // language
        let lang_len = self.language.len() as u32;
        size += varint_len(lang_len) + lang_len as usize;
        // identity_token
        let token_len = self.identity_token.len() as u32;
        size += varint_len(token_len) + token_len as usize;
        // username
        let username_len = self.username.len() as u32;
        size += varint_len(username_len) + username_len as usize;
        size
    }
}
