use crate::config::ServerConfig;
use crate::error::Result;
use std::sync::Arc;
use tracing::info;

pub struct QuicServer {
    config: ServerConfig,
    endpoint: quinn::Endpoint,
}

impl QuicServer {
    pub async fn new(config: ServerConfig) -> Result<Self> {
        let _ = rustls::crypto::ring::default_provider().install_default();

        let rcgen::CertifiedKey { cert, key_pair } =
            rcgen::generate_simple_self_signed(vec!["localhost".into()])?;

        let cert_der = rustls::pki_types::CertificateDer::from(cert.der().to_vec());
        let key_der = rustls::pki_types::PrivateKeyDer::Pkcs8(
            rustls::pki_types::PrivatePkcs8KeyDer::from(key_pair.serialize_der()),
        );

        let mut server_crypto = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert_der], key_der)?;

        server_crypto.alpn_protocols = vec![b"hytale/1".to_vec()];

        let mut server_config = quinn::ServerConfig::with_crypto(Arc::new(
            quinn::crypto::rustls::QuicServerConfig::try_from(server_crypto).map_err(|e| {
                crate::error::ServerError::Config(format!("Failed to create config: {e}"))
            })?,
        ));

        let transport_config = Arc::get_mut(&mut server_config.transport).unwrap();
        transport_config.max_concurrent_uni_streams(0_u8.into());

        let endpoint = quinn::Endpoint::server(server_config, config.address)?;

        info!("QUIC server started on {}", config.address);

        Ok(Self { config, endpoint })
    }

    pub async fn run(&self) -> Result<()> {
        use crate::server::net::client_handler::ClientHandler;

        while let Some(connecting) = self.endpoint.accept().await {
            let config = self.config.clone();
            async_std::task::spawn(async move {
                match connecting.await {
                    Ok(conn) => {
                        let handler = ClientHandler::new(conn, config.max_packet_size);
                        if let Err(err) = handler.run().await {
                            tracing::error!("Client handler error: {}", err);
                        }
                    }
                    Err(err) => {
                        tracing::error!("Connection failed: {}", err);
                    }
                }
            });
        }

        Ok(())
    }
}

pub struct QuicServerBuilder {
    config: ServerConfig,
}

impl QuicServerBuilder {
    pub fn new() -> Self {
        Self {
            config: ServerConfig::default(),
        }
    }

    pub fn with_address(mut self, address: std::net::SocketAddr) -> Self {
        self.config.address = address;
        self
    }

    pub fn with_max_packet_size(mut self, max_packet_size: usize) -> Self {
        self.config.max_packet_size = max_packet_size;
        self
    }

    pub async fn build(self) -> Result<QuicServer> {
        QuicServer::new(self.config).await
    }
}
