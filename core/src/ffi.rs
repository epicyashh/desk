use crate::protocol::{InputEvent, InputEventType, VideoPacket};
use crate::transport::Transport;
use crate::crypto::CryptoManager;
use crate::congestion::CongestionController;
use clap::builder::Str;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::ffi::{c_char, CStr};
use once_cell::sync::Lazy;


// Global Runtime State
struct CoreState {
    input_tx: Option<mpsc::Sender<InputEvent>>,
    video_rx: Option<mpsc::Receiver<Vec<u8>>>,
    congestion: Arc<Mutex<CongestionController>>,
    rt: Runtime,
}

// Global Singleton
static CORE: Lazy<Mutex<CoreState>> = Lazy::new(|| {
    Mutex::new(CoreState {
        input_tx: None,
        video_rx: None,
        congestion: Arc::new(Mutex::new(CongestionController::new())),
        rt: Runtime::new().unwrap(),
    })
});

#[no_mangle]
pub extern "C" fn core_init() {
    println!("Core Initialized via C-FFI");
}

#[no_mangle]
pub extern "C" fn core_get_stats(rtt_out: *mut u32, fps_out: *mut u32) {
    let state = CORE.lock().unwrap();
    let congestion = state.congestion.lock().unwrap();
    
    unsafe {
        if !rtt_out.is_null() {
            *rtt_out = congestion.rtt.as_millis() as u32;
        }
        if !fps_out.is_null() {
            *fps_out = congestion.target_fps;
        }
    }
}

#[no_mangle]
pub extern "C" fn core_connect(ip: *const c_char) {
    let c_str = unsafe { CStr::from_ptr(ip) };
    let ip_str = c_str.to_string_lossy().into_owned();
    
    let (input_tx, mut input_rx) = mpsc::channel::<InputEvent>(100);
    let (video_tx, video_rx) = mpsc::channel::<Vec<u8>>(100); // Decoded NALs
    
    // Lock and setup
    {
        let mut state = CORE.lock().unwrap();
        state.input_tx = Some(input_tx);
        state.video_rx = Some(video_rx);
        
        state.rt.spawn(async move {
            println!("Connecting to {}...", ip_str);
            let mut transport = match Transport::bind_udp("0.0.0.0:0").await {
                Ok(t) => t,
                Err(e) => {
                    println!("Bind error: {}", e);
                    return;
                }
            };
            
            // In a real app, resolve ip_str to SocketAddr
            // For MVP: assuming valid IP:Port string
            if let Ok(addr) = ip_str.parse() {
                 transport.connect_to(addr);
            } else {
                println!("Invalid address: {}", ip_str);
            }
            
            // Simulating Receive Loop
            // Real app: Loop transport.recv -> decrypt -> reorder -> video_tx
            // For MVP: We just listen for packets.
            
            println!("Network Loop Started");

            loop {
                // Mock: receive loop
                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            }
        });
    }
}

// For input methods, forward to input_tx
fn send_input(event: InputEvent) {
   let state = CORE.lock().unwrap();
   if let Some(tx) = &state.input_tx {
       let tx = tx.clone();
       state.rt.spawn(async move {
           let _ = tx.send(event).await;
       });
   }
}

#[no_mangle]
pub extern "C" fn core_send_mouse_move(x: f32, y: f32, monitor_id: u8) {
    send_input(InputEvent { event_type: InputEventType::MouseMove, x, y, monitor_id });
}
// ... (Simplify repeated logic for other inputs if needed, or keep verbose for C-ABI clarity)

#[no_mangle]
pub extern "C" fn core_send_mouse_down(button: u8, monitor_id: u8) {
    send_input(InputEvent { event_type: InputEventType::MouseDown(button), x: 0.0, y: 0.0, monitor_id });
}

#[no_mangle]
pub extern "C" fn core_send_mouse_up(button: u8, monitor_id: u8) {
    send_input(InputEvent { event_type: InputEventType::MouseUp(button), x: 0.0, y: 0.0, monitor_id });
}

#[no_mangle]
pub extern "C" fn core_send_key_down(keycode: u32, monitor_id: u8) {
     send_input(InputEvent { event_type: InputEventType::KeyDown(keycode), x: 0.0, y: 0.0, monitor_id });
}

#[no_mangle]
pub extern "C" fn core_send_key_up(keycode: u32, monitor_id: u8) {
     send_input(InputEvent { event_type: InputEventType::KeyUp(keycode), x: 0.0, y: 0.0, monitor_id });
}

#[no_mangle]
pub extern "C" fn core_poll_frame(out_buffer: *mut u8, max_len: u32) -> u32 {
    let mut state = CORE.lock().unwrap();
    if let Some(rx) = &mut state.video_rx {
        // Non-blocking try_recv
        // But mpsc::Receiver is async-ish or blocking in sync context? 
        // Tokio mpsc receiver is async. We need a way to bridge.
        // Option 1: Use std::sync::mpsc for the FFI boundary (simpler?)
        // Option 2: blocking_recv() (only if outside async runtime)
        // Option 3: try_recv()
        
        // Let's use try_recv if we swap to unbounded channel or use the blocking wrapper
        match rx.try_recv() {
            Ok(data) => {
                let len = data.len() as u32;
                if len > max_len { return 0; } // Buffer too small
                unsafe {
                    std::ptr::copy_nonoverlapping(data.as_ptr(), out_buffer, len as usize);
                }
                return len;
            },
            Err(_) => return 0,
        }
    }
    0
}
