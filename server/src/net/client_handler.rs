use crate::core::connection_state::ConnectionState;
use crate::error::Result;
use crate::net::client::Client;
use protocol::PacketRegistry;
use protocol::config::PROTOCOL_HASH;
use protocol::packets::ConnectAcceptPacket;
use protocol::packets::connect::ConnectPacket;
use protocol::packets::disconnect::{DisconnectPacket, DisconnectType};

use tracing::{debug, error, info};

pub struct ClientHandler {
    client: Client,
    state: ConnectionState,
    packet_registry: PacketRegistry,
}

impl ClientHandler {
    pub fn new(connection: quinn::Connection) -> Self {
        Self {
            client: Client::new(connection),
            state: ConnectionState::Handshake,
            packet_registry: PacketRegistry::new(),
        }
    }

    pub async fn run(mut self) -> Result<()> {
        info!("New client connected from {}", self.client.remote_address());

        let (mut send, mut recv) = self.client.accept_bi().await?;

        loop {
            match self.state {
                ConnectionState::Handshake => {
                    debug!("Waiting for handshake packet...");
                    let packet_frame = crate::net::packet::PacketFrame::read_from_quinn(&mut recv)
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

                    let packet = self
                        .packet_registry
                        .deserialize_packet(packet_frame.packet_id, &packet_frame.data)
                        .map_err(|e| crate::error::ServerError::Protocol(e.to_string()))?;
                    let connect_packet = packet
                        .as_any()
                        .downcast_ref::<ConnectPacket>()
                        .ok_or_else(|| {
                            crate::error::ServerError::Protocol(
                                "Expected ConnectPacket".to_string(),
                            )
                        })?;

                    // Validate protocol hash
                    if connect_packet.protocol_hash != PROTOCOL_HASH {
                        error!(
                            "Client sent invalid protocol hash: {}",
                            connect_packet.protocol_hash
                        );
                        let disconnect = DisconnectPacket {
                            reason: Some(String::from("Invalid protocol version")),
                            disconnect_type: DisconnectType::Disconnect,
                        };
                        crate::net::packet::write_packet_trait(&mut send, &disconnect)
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
                            reason: Some(String::from("Invalid Connect Packet")),
                            disconnect_type: DisconnectType::Disconnect,
                        };
                        crate::net::packet::write_packet_trait(&mut send, &disconnect)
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
                    crate::net::packet::write_packet_trait(&mut send, &connect_accept)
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
                    let packet_frame = crate::net::packet::PacketFrame::read_from_quinn(&mut recv)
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
