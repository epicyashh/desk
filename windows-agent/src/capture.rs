use windows::Win32::Graphics::Dxgi::{
    IDXGIFactory1, IDXGIAdapter1, IDXGIOutput1, IDXGIOutputDuplication, 
    CreateDXGIFactory1, DXGI_ERROR_WAIT_TIMEOUT,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, 
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D_DRIVER_TYPE_HARDWARE,
};
use windows::core::Interface;
use std::ptr;

pub struct CaptureManager {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    duplication: Option<IDXGIOutputDuplication>,
}

impl CaptureManager {
    pub fn new() -> windows::core::Result<Self> {
        let mut device = None;
        let mut context = None;
        
        unsafe {
            D3D11CreateDevice(
                None, 
                D3D_DRIVER_TYPE_HARDWARE, 
                None, 
                D3D11_CREATE_DEVICE_BGRA_SUPPORT, 
                None, 
                D3D11_SDK_VERSION, 
                Some(&mut device), 
                None, 
                Some(&mut context)
            )?;
        }
        
        Ok(Self {
            device: device.unwrap(),
            context: context.unwrap(),
            duplication: None,
        })
    }

    pub fn initialize_duplication(&mut self, monitor_idx: u32) -> windows::core::Result<()> {
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };
        let adapter: IDXGIAdapter1 = unsafe { factory.EnumAdapters1(0)? }; // Primary GPU
        let output: IDXGIOutput1 = unsafe { adapter.EnumOutputs(monitor_idx)? };
        
        let duplication = unsafe { output.DuplicateOutput(&self.device)? };
        self.duplication = Some(duplication);
        Ok(())
    }

    pub fn capture_frame(&self, timeout_ms: u32) -> windows::core::Result<Option<Vec<u8>>> {
        if let Some(duplication) = &self.duplication {
            let mut frame_info = Default::default();
            let mut resource = None;
            
            unsafe {
                match duplication.AcquireNextFrame(timeout_ms, &mut frame_info, &mut resource) {
                    Ok(_) => {
                        // Success
                    },
                    Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                        return Ok(None);
                    },
                    Err(e) => return Err(e),
                }
            }
            
            let texture: windows::Win32::Graphics::Direct3D11::ID3D11Texture2D = resource.unwrap().cast()?;
            
            // For MVP: Copy to staging texture to read CPU-side (slow, but works for MVP)
            // Ideally: Pass texture pointer directly to NVENC
            
            // Create Staging Texture
            let mut desc = Default::default();
            unsafe { texture.GetDesc(&mut desc); }
            desc.Usage = windows::Win32::Graphics::Direct3D11::D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = windows::Win32::Graphics::Direct3D11::D3D11_CPU_ACCESS_READ;
            desc.MiscFlags = 0;
            
            let mut staging_texture = None;
            unsafe {
                self.device.CreateTexture2D(&desc, None, Some(&mut staging_texture))?;
                self.context.CopyResource(staging_texture.as_ref().unwrap(), &texture);
            }
            
            // Map
            let mut mapped = Default::default();
            let staging = staging_texture.unwrap();
            unsafe {
                self.context.Map(&staging, 0, windows::Win32::Graphics::Direct3D11::D3D11_MAP_READ, 0, Some(&mut mapped))?;
            }
            
            // Copy data
            // Note: Simplification. Handle stride/pitch in real code.
            // Width * Height * 4 (BGRA)
            let size = (desc.Width * desc.Height * 4) as usize;
            let mut buffer = vec![0u8; size];
            unsafe {
                ptr::copy_nonoverlapping(mapped.pData as *const u8, buffer.as_mut_ptr(), size);
                self.context.Unmap(&staging, 0);
                duplication.ReleaseFrame()?;
            }
            
            return Ok(Some(buffer));
        }
        Ok(None)
    }
}
