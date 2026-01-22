use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServerError {
    #[error("TLS error: {0}")]
    Tls(#[from] rustls::Error),
    
    #[error("QUIC error: {0}")]
    Quinn(#[from] quinn::ConnectionError),
    
    #[error("Certificate error: {0}")]
    Certificate(#[from] rcgen::Error),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Protocol error: {0}")]
    Protocol(String),
    
    #[error("Packet error: {0}")]
    Packet(String),
    
    #[error("Client disconnected: {0}")]
    Disconnected(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, ServerError>;
