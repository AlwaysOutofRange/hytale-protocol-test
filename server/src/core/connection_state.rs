#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    
    Handshake,
    
    Authentication,
    
    Setup,
    
    Gameplay,
    
    Connected,
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self::Handshake
    }
}
