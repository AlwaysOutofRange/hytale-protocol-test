pub const PROTOCOL_VERSION: u8 = 1;
pub const MAX_PACKET_SIZE: usize = 1_677_721_600; // 1.67 GB
pub const DEFAULT_PORT: u16 = 5520;
pub const PROTOCOL_HASH: &str = "6708f121966c1c443f4b0eb525b2f81d0a8dc61f5003a692a8fa157e5e02cea9";

#[derive(Clone)]
pub struct ServerConfig {
    pub address: std::net::SocketAddr,
    pub max_packet_size: usize,
    pub protocol_hash: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            address: (std::net::Ipv4Addr::UNSPECIFIED, DEFAULT_PORT).into(),
            max_packet_size: MAX_PACKET_SIZE,
            protocol_hash: PROTOCOL_HASH.to_string(),
        }
    }
}
