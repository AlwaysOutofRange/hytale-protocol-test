#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    /// Initial state before handshake
    Handshake,
    /// Authentication phase
    Authentication,
    /// Setup/configuration phase
    Setup,
    /// Fully connected, in-game
    Gameplay,
    /// Connected after handshake
    Connected,
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self::Handshake
    }
}
