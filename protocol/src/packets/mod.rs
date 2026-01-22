pub mod connect;
pub mod connect_accept;
pub mod disconnect;

pub trait Packet: Send + Sync + std::any::Any {
    fn get_id(&self) -> i32;
    fn serialize(&self, buffer: &mut Vec<u8>);
    fn deserialize(buffer: &[u8]) -> anyhow::Result<Self>
    where
        Self: Sized;
    fn compute_size(&self) -> usize;

    fn as_any(&self) -> &dyn std::any::Any;
}

// Util function varint_len
pub fn varint_len(value: u32) -> usize {
    match value {
        0..=0x7F => 1,
        0x80..=0x3FFF => 2,
        0x4000..=0x1FFFFF => 3,
        0x200000..=0xFFFFFFF => 4,
        _ => 5,
    }
}

// Re-export individual packets
pub use connect::ConnectPacket;
pub use connect_accept::ConnectAcceptPacket;
pub use disconnect::DisconnectPacket;
