pub mod protocol;
pub mod crypto;
pub mod network;
pub mod transport;
pub mod ffi;
pub mod congestion;

// uniffi::setup_scaffolding!(); // Disabled for Manual C-FFI

pub fn init() {
    println!("Core library initialized");
}
