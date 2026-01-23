use crate::error::{Result, ServerError};
use protocol::packets::connect::ConnectPacket;
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Handshake,
    AwaitingPassword,
    AwaitingAuthorization,
    Setup,
    Playing,
    Disconnecting,
    Disconnected,
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self::Handshake
    }
}

impl ConnectionState {
    pub fn can_receive_packets(&self) -> bool {
        match self {
            Self::Handshake => true,
            Self::AwaitingPassword => true,
            Self::AwaitingAuthorization => true,
            Self::Setup => true,
            Self::Playing => true,
            Self::Disconnecting => false,
            Self::Disconnected => false,
        }
    }

    pub fn is_active(&self) -> bool {
        !matches!(self, Self::Disconnecting | Self::Disconnected)
    }

    pub fn is_authenticated(&self) -> bool {
        matches!(self, Self::Setup | Self::Playing)
    }
}

#[derive(Debug)]
pub struct Connection {
    pub remote_address: SocketAddr,
    pub state: ConnectionState,
    pub uuid: Option<Uuid>,
    /// Client's username (set after successful authentication)
    pub username: Option<String>,
    pub client_type: Option<protocol::packets::connect::ClientType>,
    pub language: Option<String>,
    pub identity_token: Option<String>,
    pub protocol_hash: Option<String>,
    /// Password challenge sent to client (if password-protected server)
    pub password_challenge: Option<Vec<u8>>,
    /// Authorization grant from server (if using OAuth flow)
    pub authorization_grant: Option<String>,
    /// Access token from client (JWT/OAuth token)
    pub access_token: Option<String>,
    /// Server identity token
    pub server_identity_token: Option<String>,
    /// Connection establishment time
    pub connected_at: Instant,
    /// Last packet received time (for timeout detection)
    pub last_packet_at: Instant,
    /// Connection timeout duration
    pub timeout_duration: Duration,
    /// Whether this connection requires password authentication
    pub requires_password: bool,
    /// Whether this connection requires authorization tokens
    pub requires_authorization: bool,
}

impl Connection {
    /// Creates a new connection in the Handshake state.
    pub fn new(remote_address: SocketAddr) -> Self {
        let now = Instant::now();
        Self {
            remote_address,
            state: ConnectionState::Handshake,
            uuid: None,
            username: None,
            client_type: None,
            language: None,
            identity_token: None,
            protocol_hash: None,
            password_challenge: None,
            authorization_grant: None,
            access_token: None,
            server_identity_token: None,
            connected_at: now,
            last_packet_at: now,
            timeout_duration: Duration::from_secs(30), // 30 second timeout
            requires_password: false,                  // Default to no password
            requires_authorization: false,             // Default to no auth tokens
        }
    }

    /// Updates the connection with information from a ConnectPacket.
    /// Transitions from Handshake to either AwaitingPassword or AwaitingAuthorization
    /// based on server configuration.
    pub fn handle_connect_packet(&mut self, packet: &ConnectPacket) -> Result<()> {
        if self.state != ConnectionState::Handshake {
            return Err(ServerError::Protocol(format!(
                "Cannot process ConnectPacket in state {:?}",
                self.state
            )));
        }

        // Store connection info from ConnectPacket
        self.uuid = Uuid::parse_str(&packet.uuid).ok();
        self.username = Some(packet.username.clone());
        self.client_type = Some(packet.client_type);
        self.language = Some(packet.language.clone());
        self.identity_token = Some(packet.identity_token.clone());
        self.protocol_hash = Some(packet.protocol_hash.clone());

        // Update last packet time
        self.last_packet_at = Instant::now();

        // Determine next state based on authentication requirements
        // (This would be based on server configuration)
        if self.requires_password {
            self.state = ConnectionState::AwaitingPassword;
        } else if self.requires_authorization {
            self.state = ConnectionState::AwaitingAuthorization;
        } else {
            // No authentication required, move to Setup
            self.state = ConnectionState::Setup;
        }

        Ok(())
    }

    /// Updates the connection after password authentication.
    /// Transitions from AwaitingPassword to either AwaitingAuthorization or Setup.
    pub fn handle_password_accepted(&mut self) -> Result<()> {
        if self.state != ConnectionState::AwaitingPassword {
            return Err(ServerError::Protocol(format!(
                "Cannot accept password in state {:?}",
                self.state
            )));
        }

        // Clear password challenge after successful authentication
        self.password_challenge = None;
        self.last_packet_at = Instant::now();

        if self.requires_authorization {
            self.state = ConnectionState::AwaitingAuthorization;
        } else {
            self.state = ConnectionState::Setup;
        }

        Ok(())
    }

    /// Updates the connection with authorization token.
    /// Transitions from AwaitingAuthorization to Setup.
    pub fn handle_authorization_grant(&mut self, authorization_grant: String) -> Result<()> {
        if self.state != ConnectionState::AwaitingAuthorization {
            return Err(ServerError::Protocol(format!(
                "Cannot grant authorization in state {:?}",
                self.state
            )));
        }

        self.authorization_grant = Some(authorization_grant);
        self.last_packet_at = Instant::now();
        self.state = ConnectionState::Setup;

        Ok(())
    }

    /// Updates the connection with access token.
    /// Transitions from AwaitingAuthorization to Setup.
    pub fn handle_access_token(&mut self, access_token: String) -> Result<()> {
        if self.state != ConnectionState::AwaitingAuthorization {
            return Err(ServerError::Protocol(format!(
                "Cannot accept access token in state {:?}",
                self.state
            )));
        }

        self.access_token = Some(access_token);
        self.last_packet_at = Instant::now();
        self.state = ConnectionState::Setup;

        Ok(())
    }

    /// Transitions from Setup to Playing.
    pub fn start_playing(&mut self) -> Result<()> {
        if self.state != ConnectionState::Setup {
            return Err(ServerError::Protocol(format!(
                "Cannot start playing in state {:?}",
                self.state
            )));
        }

        self.last_packet_at = Instant::now();
        self.state = ConnectionState::Playing;

        Ok(())
    }

    /// Initiates connection termination.
    pub fn begin_disconnect(&mut self) {
        self.state = ConnectionState::Disconnecting;
        self.last_packet_at = Instant::now();
    }

    /// Marks the connection as fully disconnected.
    pub fn complete_disconnect(&mut self) {
        self.state = ConnectionState::Disconnected;
    }

    /// Checks if the connection has timed out based on last packet time.
    pub fn has_timed_out(&self) -> bool {
        if !self.state.is_active() {
            return false;
        }

        let elapsed = Instant::now().duration_since(self.last_packet_at);
        elapsed > self.timeout_duration
    }

    /// Returns the duration since the last packet was received.
    pub fn time_since_last_packet(&self) -> Duration {
        Instant::now().duration_since(self.last_packet_at)
    }

    /// Returns the duration since the connection was established.
    pub fn connection_duration(&self) -> Duration {
        Instant::now().duration_since(self.connected_at)
    }

    /// Sets a password challenge for the client.
    pub fn set_password_challenge(&mut self, challenge: Vec<u8>) {
        self.password_challenge = Some(challenge);
    }

    /// Sets the server identity token.
    pub fn set_server_identity_token(&mut self, token: String) {
        self.server_identity_token = Some(token);
    }

    /// Configures authentication requirements for this connection.
    pub fn configure_authentication(
        &mut self,
        require_password: bool,
        require_authorization: bool,
    ) {
        self.requires_password = require_password;
        self.requires_authorization = require_authorization;
    }

    /// Returns true if the connection has completed authentication (password or token).
    pub fn is_authenticated(&self) -> bool {
        self.state.is_authenticated()
    }

    /// Returns true if the connection is ready to receive game packets.
    pub fn is_playing(&self) -> bool {
        self.state == ConnectionState::Playing
    }

    /// Returns basic connection info for logging/display.
    pub fn info(&self) -> ConnectionInfo {
        ConnectionInfo {
            remote_address: self.remote_address,
            state: self.state,
            username: self.username.clone(),
            uuid: self.uuid,
            connected_at: self.connected_at,
            duration: self.connection_duration(),
        }
    }
}

/// Basic connection information for logging and monitoring.
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub remote_address: SocketAddr,
    pub state: ConnectionState,
    pub username: Option<String>,
    pub uuid: Option<Uuid>,
    pub connected_at: Instant,
    pub duration: Duration,
}

impl ConnectionInfo {
    /// Formats the connection info as a string for logging.
    pub fn to_log_string(&self) -> String {
        let username = self.username.as_deref().unwrap_or("unknown");
        let uuid_str = self
            .uuid
            .map(|u| u.to_string())
            .unwrap_or_else(|| "unknown".to_string());

        format!(
            "{} ({}@{}) - state: {:?} - duration: {:?}",
            self.remote_address, username, uuid_str, self.state, self.duration
        )
    }
}
