pub trait Packet {
    // Returns the unique identifier for the packet type
    fn get_id(&self) -> i32;

    // Writes packet data into a provided buffer
    fn serzialize(&self, buffer: &mut Vec<u8>);

    // Reads packet data from a provided buffer
    fn deserialize(buffer: &[u8]) -> anyhow::Result<Self>
    where
        Self: Sized;

    // Computes the size of the packet when serialized
    fn compute_size(&self) -> usize;
}
