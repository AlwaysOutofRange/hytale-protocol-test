use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProtocolError {
    #[error("Invalid packet ID: {0}")]
    InvalidPacketId(i32),

    #[error("Packet deserialization error: {0}")]
    Deserialization(String),

    #[error("Packet serialization error: {0}")]
    Serialization(String),

    #[error("Packet validation error: {0}")]
    Validation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Unknown packet type: {0}")]
    UnknownPacketType(i32),

    #[error("Protocol error: {0}")]
    Protocol(String),
}

pub type Result<T> = std::result::Result<T, ProtocolError>;
