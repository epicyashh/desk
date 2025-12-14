use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[repr(u8)]
pub enum PacketType {
    Handshake = 1,
    Video = 2,
    Input = 3,
    Heartbeat = 4,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UdpHeader {
    pub magic: u32,       
    pub seq_id: u64,
    pub timestamp: u64,
    pub packet_type: PacketType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputEvent {
    pub event_type: InputEventType,
    pub x: f32,
    pub y: f32,
    pub monitor_id: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputEventType {
    MouseMove,
    MouseDown(u8), 
    MouseUp(u8),
    KeyDown(u32),
    KeyUp(u32),
    Scroll(f32, f32),
}

pub const HEADER_SIZE: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoPacket {
    pub seq_id: u64,
    pub data: Vec<u8>,
    pub is_keyframe: bool,
}

