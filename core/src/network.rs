use std::collections::BTreeMap;
use crate::protocol::{VideoPacket, UdpHeader};

pub struct JitterBuffer {
    buffer: BTreeMap<u64, VideoPacket>,
    last_played_seq: u64,
    min_buffer_size: usize,
}

impl JitterBuffer {
    pub fn new() -> Self {
        Self {
            buffer: BTreeMap::new(),
            last_played_seq: 0,
            min_buffer_size: 2, // 2 frames buffer for 60fps ~32ms
        }
    }

    pub fn push(&mut self, header: UdpHeader, packet: VideoPacket) {
        if header.seq_id > self.last_played_seq {
            self.buffer.insert(header.seq_id, packet);
        }
    }

    pub fn pop(&mut self) -> Option<VideoPacket> {
        if self.buffer.len() < self.min_buffer_size {
            return None;
        }
        
        // Naive: pop the smallest seq_id
        if let Some((&seq, _)) = self.buffer.iter().next() {
            if let Some(pkt) = self.buffer.remove(&seq) {
                self.last_played_seq = seq;
                return Some(pkt);
            }
        }
        None
    }
}
