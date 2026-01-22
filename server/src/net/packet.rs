use crate::error::Result;
use async_std::io::ReadExt;
use protocol::packets::Packet;
use std::io::Cursor;

#[derive(Debug)]
pub struct PacketFrame {
    pub packet_id: i32,
    pub data: Vec<u8>,
}

impl PacketFrame {
    pub async fn read_from_quinn(recv: &mut quinn::RecvStream) -> Result<Self> {
        // Read packet length (4 bytes)
        let mut length_bytes = [0u8; 4];
        recv.read_exact(&mut length_bytes).await.map_err(|e| {
            crate::error::ServerError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                format!("Failed to read packet length: {}", e),
            ))
        })?;

        let length = i32::from_le_bytes(length_bytes);

        if length < 8 {
            return Err(crate::error::ServerError::Protocol(format!(
                "Invalid packet length: {} (minimum 8 bytes)",
                length
            )));
        }

        // Read packet ID (4 bytes)
        let mut id_bytes = [0u8; 4];
        recv.read_exact(&mut id_bytes).await.map_err(|e| {
            crate::error::ServerError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                format!("Failed to read packet ID: {}", e),
            ))
        })?;

        let packet_id = i32::from_le_bytes(id_bytes);

        // Read payload (length - 8 bytes, since we already read 8 bytes for length + ID)
        let mut data = vec![0u8; length as usize];

        if length > 0 {
            recv.read_exact(&mut data).await.map_err(|e| {
                crate::error::ServerError::Io(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    format!("Failed to read packet payload: {}", e),
                ))
            })?;
        }

        Ok(PacketFrame { packet_id, data })
    }

    pub async fn read<R: ReadExt + Unpin>(reader: &mut R) -> Result<Self> {
        // Read packet length (4 bytes)
        let mut length_bytes = [0u8; 4];
        reader.read_exact(&mut length_bytes).await.map_err(|e| {
            crate::error::ServerError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                format!("Failed to read packet length: {}", e),
            ))
        })?;

        let length = i32::from_le_bytes(length_bytes);

        if length < 8 {
            return Err(crate::error::ServerError::Protocol(format!(
                "Invalid packet length: {} (minimum 8 bytes)",
                length
            )));
        }

        // Read packet ID (4 bytes)
        let mut id_bytes = [0u8; 4];
        reader.read_exact(&mut id_bytes).await.map_err(|e| {
            crate::error::ServerError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                format!("Failed to read packet ID: {}", e),
            ))
        })?;

        let packet_id = i32::from_le_bytes(id_bytes);

        // Read payload (length - 8 bytes, since we already read 8 bytes for length + ID)
        let payload_length = (length - 8) as usize;
        let mut data = vec![0u8; payload_length];

        if payload_length > 0 {
            reader.read_exact(&mut data).await.map_err(|e| {
                crate::error::ServerError::Io(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    format!("Failed to read packet payload: {}", e),
                ))
            })?;
        }

        Ok(PacketFrame { packet_id, data })
    }

    pub fn write<W: std::io::Write>(&self, writer: &mut W) -> Result<()> {
        let total_length = (self.data.len() + 8) as i32;

        writer.write_all(&total_length.to_le_bytes()).map_err(|e| {
            crate::error::ServerError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Failed to write packet length: {}", e),
            ))
        })?;

        writer
            .write_all(&self.packet_id.to_le_bytes())
            .map_err(|e| {
                crate::error::ServerError::Io(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("Failed to write packet ID: {}", e),
                ))
            })?;

        if !self.data.is_empty() {
            writer.write_all(&self.data).map_err(|e| {
                crate::error::ServerError::Io(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("Failed to write packet data: {}", e),
                ))
            })?;
        }

        Ok(())
    }
}

pub async fn write_packet_trait<P: Packet>(
    stream: &mut quinn::SendStream,
    packet: &P,
) -> Result<()> {
    // Use compute_size to pre-allocate buffer with exact capacity
    let payload_size = packet.compute_size();
    let total_size = payload_size + 8; // 4 bytes length + 4 bytes packet ID

    let mut buffer = Vec::with_capacity(total_size);

    // Write packet length (little-endian)
    let total_length = total_size as i32;
    buffer.extend_from_slice(&total_length.to_le_bytes());

    // Write packet ID (little-endian)
    let packet_id = packet.get_id();
    buffer.extend_from_slice(&packet_id.to_le_bytes());

    // Serialize packet payload directly into buffer
    packet.serialize(&mut buffer);

    // Write entire buffer to stream
    stream.write_all(&buffer).await.map_err(|e| {
        crate::error::ServerError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to write to stream: {}", e),
        ))
    })?;

    Ok(())
}

pub async fn read_packet<R: ReadExt + Unpin>(
    reader: &mut R,
    max_packet_size: usize,
) -> Result<Option<PacketFrame>> {
    // Peek at the length first
    let mut length_bytes = [0u8; 4];

    match reader.read_exact(&mut length_bytes).await {
        Ok(_) => {
            let length = i32::from_le_bytes(length_bytes) as usize;

            if length > max_packet_size {
                return Err(crate::error::ServerError::Protocol(format!(
                    "Packet too large: {} bytes (max: {})",
                    length, max_packet_size
                )));
            }

            // Create a cursor with the length bytes + the rest of the packet
            let mut packet_data = Vec::with_capacity(length);
            packet_data.extend_from_slice(&length_bytes);

            // Read the remaining bytes (length - 4 since we already read 4)
            let remaining = length - 4;
            if remaining > 0 {
                let mut remaining_data = vec![0u8; remaining];
                reader.read_exact(&mut remaining_data).await.map_err(|e| {
                    crate::error::ServerError::Io(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        format!("Failed to read packet data: {}", e),
                    ))
                })?;
                packet_data.extend_from_slice(&remaining_data);
            }

            // Parse the packet frame from the complete data
            let _cursor = Cursor::new(&packet_data);
            let _length = i32::from_le_bytes([
                packet_data[0],
                packet_data[1],
                packet_data[2],
                packet_data[3],
            ]);
            let packet_id = i32::from_le_bytes([
                packet_data[4],
                packet_data[5],
                packet_data[6],
                packet_data[7],
            ]);
            let data = packet_data[8..].to_vec();

            Ok(Some(PacketFrame { packet_id, data }))
        }
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
            // End of stream
            Ok(None)
        }
        Err(e) => Err(crate::error::ServerError::Io(e)),
    }
}
