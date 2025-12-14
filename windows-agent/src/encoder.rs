use ffmpeg_next as ffmpeg;

pub struct Encoder {
    encoder: ffmpeg::codec::encoder::video::Encoder,
    frame_count: i64,
}

impl Encoder {
    pub fn new(width: u32, height: u32) -> Self {
        ffmpeg::init().unwrap();
        
        let codec = ffmpeg::encoder::find_by_name("h264_nvenc")
            .or_else(|| ffmpeg::encoder::find_by_name("libx264")) // Fallback if no NVENC
            .expect("Codec not found");
        
        let mut context = ffmpeg::codec::context::Context::new_with_codec(codec);
        let mut encoder = context.encoder().video().unwrap();
        
        encoder.set_width(width);
        encoder.set_height(height);
        encoder.set_format(ffmpeg::format::Pixel::YUV420P); // Conversion needed usually, simplifying
        encoder.set_bit_rate(5_000_000);
        encoder.set_time_base((1, 60));
        
        // Open the encoder
        let encoder = encoder.open_as(codec).expect("Failed to open encoder");
        
        Self {
            encoder,
            frame_count: 0,
        }
    }

    pub fn encode_frame(&mut self, data: &[u8], is_keyframe: bool) -> Option<Vec<u8>> {
        // Real implementation requires converting BGRA (Dxgi) -> YUV420P
        // For MVP/Stub:
        // We will just verify we can init the encoder.
        // Actually encoding requires a VideoFrame.
        
        // Create dummy frame
        let mut frame = ffmpeg::util::frame::Video::new(ffmpeg::format::Pixel::YUV420P, self.encoder.width(), self.encoder.height());
        frame.set_pts(Some(self.frame_count));
        self.frame_count += 1;
        
        if is_keyframe {
            frame.set_kind(ffmpeg::picture::Type::I);
        }
        
        // Send frame
        if let Err(e) = self.encoder.send_frame(&frame) {
            eprintln!("Encode error: {}", e);
            return None;
        }
        
        // Receive packet
        let mut packet = ffmpeg::Packet::new();
        if self.encoder.receive_packet(&mut packet).is_ok() {
            let data = packet.data().unwrap();
            return Some(data.to_vec());
        }
        
        None
    }
}
