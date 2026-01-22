pub mod codec;
pub mod config;
pub mod error;
pub mod handlers;

pub mod packet_registry;
pub mod packets;

// Re-export commonly used types
pub use packet_registry::PacketRegistry;
pub use packets::Packet;
