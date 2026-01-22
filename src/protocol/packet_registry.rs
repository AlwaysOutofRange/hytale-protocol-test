use crate::error::Result;
use crate::protocol::packets::Packet;
use std::collections::HashMap;

pub struct PacketRegistry {
    packet_constructors: HashMap<i32, Box<dyn Fn() -> Box<dyn Packet>>>,
}

impl PacketRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            packet_constructors: HashMap::new(),
        };
        
        // Register known packets
        registry.register::<crate::protocol::packets::ConnectPacket>(0);
        registry.register::<crate::protocol::packets::DisconnectPacket>(1);
        
        registry
    }
    
    pub fn register<P: Packet + Default + 'static>(&mut self, packet_id: i32) {
        self.packet_constructors.insert(
            packet_id,
            Box::new(|| Box::new(P::default())),
        );
    }
    
    pub fn create_packet(&self, packet_id: i32) -> Option<Box<dyn Packet>> {
        self.packet_constructors.get(&packet_id)
            .map(|constructor| constructor())
    }
    
    pub fn deserialize_packet(&self, packet_id: i32, buffer: &[u8]) -> Result<Box<dyn Packet>> {
        match packet_id {
            0 => Ok(Box::new(
                crate::protocol::packets::ConnectPacket::deserialize(buffer)
                    .map_err(|e| crate::error::ServerError::Packet(e.to_string()))?
            )),
            1 => Ok(Box::new(
                crate::protocol::packets::DisconnectPacket::deserialize(buffer)
                    .map_err(|e| crate::error::ServerError::Packet(e.to_string()))?
            )),
            _ => Err(crate::error::ServerError::Packet(
                format!("Unknown packet ID: {}", packet_id)
            )),
        }
    }
}

impl Default for PacketRegistry {
    fn default() -> Self {
        Self::new()
    }
}
