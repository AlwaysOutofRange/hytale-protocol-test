use crate::error::Result;
use crate::protocol::packets::connect::ConnectPacket;
use crate::protocol::packets::disconnect::{DisconnectPacket, DisconnectType};
use crate::protocol::packets::{ConnectAcceptPacket, Packet};
use crate::server::core::connection_state::ConnectionState;
use crate::server::net::client::Client;

use tracing::{debug, error, info};

pub struct ClientHandler {
    client: Client,
    max_packet_size: usize,
    state: ConnectionState,
}

impl ClientHandler {
    pub fn new(connection: quinn::Connection, max_packet_size: usize) -> Self {
        Self {
            client: Client::new(connection),
            max_packet_size,
            state: ConnectionState::Handshake,
        }
    }

    pub async fn run(mut self) -> Result<()> {
        info!("New client connected from {}", self.client.remote_address());

        let (mut send, mut recv) = self.client.accept_bi().await?;

        loop {
            match self.state {
                ConnectionState::Handshake => {
                    debug!("Waiting for handshake packet...");
                    let packet_frame =
                        crate::server::net::packet::PacketFrame::read_from_quinn(&mut recv)
                            .await
                            .map_err(|e| {
                                crate::error::ServerError::Disconnected(format!(
                                    "Failed to read packet: {}",
                                    e
                                ))
                            })?;

                    if packet_frame.packet_id != 0 {
                        return Err(crate::error::ServerError::Protocol(format!(
                            "Expected handshake packet (id 0), got {}",
                            packet_frame.packet_id
                        )));
                    }

                    let connect_packet = ConnectPacket::deserialize(&packet_frame.data)
                        .map_err(|e| crate::error::ServerError::Protocol(e.to_string()))?;

                    // Validate protocol hash
                    if connect_packet.protocol_hash != crate::config::PROTOCOL_HASH {
                        error!(
                            "Client sent invalid protocol hash: {}",
                            connect_packet.protocol_hash
                        );
                        let disconnect = DisconnectPacket {
                            reason_present: true,
                            reason: String::from("Invalid protocol version"),
                            disconnect_type: DisconnectType::Disconnect,
                        };
                        crate::server::net::packet::write_packet_trait(&mut send, &disconnect)
                            .await
                            .map_err(|e| {
                                crate::error::ServerError::Io(std::io::Error::new(
                                    std::io::ErrorKind::Other,
                                    e.to_string(),
                                ))
                            })?;
                        return Ok(());
                    }

                    // TODO: Add Valid JWT Auth but for now this should do
                    if connect_packet.username.is_empty() || connect_packet.uuid.is_empty() {
                        error!("Client username or uuid is empty or invalid",);
                        let disconnect = DisconnectPacket {
                            reason_present: true,
                            reason: String::from("Invalid Connect Packet"),
                            disconnect_type: DisconnectType::Disconnect,
                        };
                        crate::server::net::packet::write_packet_trait(&mut send, &disconnect)
                            .await
                            .map_err(|e| {
                                crate::error::ServerError::Io(std::io::Error::new(
                                    std::io::ErrorKind::Other,
                                    e.to_string(),
                                ))
                            })?;
                        return Ok(());
                    }

                    info!(
                        "Client authenticated: {} ({})",
                        connect_packet.username, connect_packet.uuid
                    );

                    // Send connect accept
                    let connect_accept = ConnectAcceptPacket {
                        password_challenge: None,
                    };
                    crate::server::net::packet::write_packet_trait(&mut send, &connect_accept)
                        .await
                        .map_err(|e| {
                            crate::error::ServerError::Io(std::io::Error::new(
                                std::io::ErrorKind::Other,
                                e.to_string(),
                            ))
                        })?;

                    self.state = ConnectionState::Connected;
                    info!(
                        "Client {} moved to connected state",
                        connect_packet.username
                    );
                }
                ConnectionState::Connected => {
                    debug!("Waiting for packets in connected state...");
                    let packet_frame =
                        crate::server::net::packet::PacketFrame::read_from_quinn(&mut recv)
                            .await
                            .map_err(|e| {
                                crate::error::ServerError::Disconnected(format!(
                                    "Failed to read packet: {}",
                                    e
                                ))
                            })?;


                    match packet_frame.packet_id {
                        _ => {
                            debug!("Received packet with id: {}", packet_frame.packet_id);
                            // Handle other packets here
                        }
                    }
                }
                ConnectionState::Authentication => {
                    debug!("Client in authentication state - not implemented");
                    return Ok(());
                }
                ConnectionState::Setup => {
                    debug!("Client in setup state - not implemented");
                    return Ok(());
                }
                ConnectionState::Gameplay => {
                    debug!("Client in gameplay state - not implemented");
                    return Ok(());
                }
            }
        }
    }
}
