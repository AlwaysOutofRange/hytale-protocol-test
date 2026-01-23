#![allow(dead_code)]

use server::QuicServerBuilder;
use server::config;



fn main() -> server::Result<()> {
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
