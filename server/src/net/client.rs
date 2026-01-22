use crate::error::Result;
use std::net::SocketAddr;

pub struct Client {
    connection: quinn::Connection,
}

impl Client {
    pub fn new(connection: quinn::Connection) -> Self {
        Self { connection }
    }

    pub fn remote_address(&self) -> SocketAddr {
        self.connection.remote_address()
    }

    pub async fn accept_bi(&self) -> Result<(quinn::SendStream, quinn::RecvStream)> {
        Ok(self.connection.accept_bi().await?)
    }
}
