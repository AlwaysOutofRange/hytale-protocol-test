use protocol::config;
pub use protocol::config::{DEFAULT_PORT, MAX_PACKET_SIZE, PROTOCOL_HASH, PROTOCOL_VERSION};

#[derive(Clone)]
pub struct ServerConfig {
    pub address: std::net::SocketAddr,
    pub max_packet_size: usize,
    pub protocol_hash: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            address: (std::net::Ipv4Addr::UNSPECIFIED, config::DEFAULT_PORT).into(),
            max_packet_size: config::MAX_PACKET_SIZE,
            protocol_hash: config::PROTOCOL_HASH.to_string(),
        }
    }
}
