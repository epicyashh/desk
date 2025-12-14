use std::time::{Duration, Instant};

pub struct CongestionController {
    /// Estimated Round Trip Time
    pub rtt: Duration,
    /// Packet loss count in current window
    pub loss_count: u32,
    /// Last update time
    last_update: Instant,
    /// Current target fps (adaptive)
    pub target_fps: u32,
}

impl CongestionController {
    pub fn new() -> Self {
        Self {
            rtt: Duration::from_millis(50), // Optimistic start
            loss_count: 0,
            last_update: Instant::now(),
            target_fps: 60,
        }
    }

    pub fn update_rtt(&mut self, new_rtt: Duration) {
        // EWMA for RTT
        self.rtt = self.rtt.mul_f32(0.8) + new_rtt.mul_f32(0.2);
    }

    pub fn on_packet_loss(&mut self) {
        self.loss_count += 1;
        // Simple multiplicative decrease
        if self.loss_count > 5 {
            self.target_fps = (self.target_fps as f32 * 0.8) as u32;
            if self.target_fps < 15 { self.target_fps = 15; }
            self.loss_count = 0; // Reset windown
        }
    }

    pub fn should_drop_frame(&self, is_keyframe: bool) -> bool {
        if is_keyframe { return false; }
        
        // If RTT is very high, aggressively drop frames
        if self.rtt.as_millis() > 200 {
            return true;
        }
        
        false
    }
}
