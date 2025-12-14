mod capture;
mod input;
mod encoder;

use capture::CaptureManager;
use encoder::Encoder;
use core::protocol::{VideoPacket, PacketType, UdpHeader, HEADER_SIZE};
use core::transport::Transport;
use core::congestion::CongestionController;
use core::crypto::CryptoManager;
use tokio::time::{interval_at, Instant, Duration};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Windows Agent Starting...");
    
    // 1. Init Transport
    let mut transport = Transport::bind_udp("0.0.0.0:4000").await?;
    // Target address (Hardcoded for MVP, in real app would be discovery/signaling result)
    // Assuming macOS controller is at 192.168.1.5:5000 (Example)
    let target: SocketAddr = "192.168.1.5:5000".parse()?;
    transport.connect_to(target);
    
    // 2. Init Crypto (Initiator)
    // In real app: perform handshake exchange.
    // Here: Assume pre-shared or just init.
    // We send a Handshake packet first.
    let mut crypto = CryptoManager::build_initiator(b"password")?; // logic in crypto.rs needs to support this
    
    // 3. Init Capture
    let mut capture = CaptureManager::new().unwrap();
    capture.initialize_duplication(0).unwrap();
    
    // 4. Init Encoder
    // Stub dimensions, usually derived from capture
    let mut encoder = Encoder::new(1920, 1080);
    
    // 5. Init Congestion Controller
    let mut congestion = CongestionController::new();
    
    let mut seq_id = 0;
    let mut next_frame_time = Instant::now();
    
    // Handshake
    let handshake_packet = vec![1, 2, 3]; // Placeholder handshake data
    transport.send(&handshake_packet).await?;
    println!("Sent Handshake");

    loop {
        // Dynamic Interval based on congestion
        let loop_start = Instant::now();
        
        // 6. Capture
        // Timeout 0 to not block if no frame update (but currently capture logic waits?)
        // Let's rely on interval for pacing.
        
        let should_drop = congestion.should_drop_frame(seq_id % 60 != 0);
        
        if !should_drop {
             if let Ok(Some(frame_data)) = capture.capture_frame(10) { // 10ms timeout
                let is_keyframe = seq_id % 60 == 0;
                
                if let Some(encoded) = encoder.encode_frame(&frame_data, is_keyframe) {
                    let packet = VideoPacket {
                        seq_id,
                        is_keyframe,
                        data: encoded,
                    };
                    
                    let serialized = bincode::serialize(&packet)?;
                    
                    // 7. Encrypt
                    let mut encrypted = vec![0u8; serialized.len() + 16]; // Overhead
                    // Note: CryptoManager needs to handle generic buffer resizing or return Vec
                    // Simulating encrypt for now since CryptoManager stub might not actually encrypt if handshake not "done"
                    // But let's try calling it.
                    match crypto.encrypt(&serialized, &mut encrypted) {
                        Ok(len) => {
                             transport.send(&encrypted[..len]).await?;
                             if seq_id % 60 == 0 { println!("Sent Keyframe {}", seq_id); }
                        },
                        Err(_) => {
                            // If handshake failed/not ready, sending plaintext for MVP verification OR fallback
                            // println!("Encryption skipped (handshake incomplete)");
                            // transport.send(&serialized).await?;
                        }
                    }
                    
                    seq_id += 1;
                }
             }
        } else {
            // println!("Dropped frame due to congestion");
        }

        // Adaptive Sleep
        let target_fps = congestion.target_fps;
        let frame_duration = Duration::from_micros(1_000_000 / target_fps as u64);
        next_frame_time += frame_duration;
        
        let now = Instant::now();
        if next_frame_time > now {
            tokio::time::sleep(next_frame_time - now).await;
        } else {
            // We are behind, reset
            next_frame_time = now;
        }
    }
}
