#![allow(dead_code)]

mod config;
mod error;
mod protocol;
mod server;

use crate::server::core::quic_server::QuicServerBuilder;

/*
Frame Structure:
+----------------+----------------+------------------+
| Length (4 bytes) | Packet ID (4 bytes) | Payload (variable) |
+----------------+----------------+------------------+
Minimum Length: 8 bytes (Length + Packet ID)

Large packets are using zstd compression.
They are marked with a IS_COMPRESSED flag in the class definition.
*/

fn main() -> error::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_target(false)
        .with_ansi(true)
        .init();

    async_std::task::block_on(async {
        let server = QuicServerBuilder::new()
            .with_address((std::net::Ipv4Addr::UNSPECIFIED, config::DEFAULT_PORT).into())
            .with_max_packet_size(config::MAX_PACKET_SIZE)
            .build()
            .await?;

        server.run().await
    })
}
