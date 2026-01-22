pub mod connect;
pub mod disconnect;
pub mod connect_accept;

pub trait Packet: Send + Sync {
    fn get_id(&self) -> i32;
    fn serialize(&self, buffer: &mut Vec<u8>);
    fn deserialize(buffer: &[u8]) -> anyhow::Result<Self> where Self: Sized;
    fn compute_size(&self) -> usize;
}

// Re-export individual packets
pub use connect::ConnectPacket;
pub use disconnect::DisconnectPacket;
pub use connect_accept::ConnectAcceptPacket;
