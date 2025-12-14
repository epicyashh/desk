import SwiftUI
import CoreBridge

@main
struct DeskApp: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}

struct ContentView: View {
    @State private var isConnected = false
    @State private var targetIP = "192.168.1.10"
    
    var body: some View {
        if isConnected {
            StreamView(isConnected: $isConnected)
        } else {
            ConnectionView(isConnected: $isConnected, targetIP: $targetIP)
        }
    }
}

struct ConnectionView: View {
    @Binding var isConnected: Bool
    @Binding var targetIP: String
    
    var body: some View {
        VStack(spacing: 20) {
            Text("Desk Remote")
                .font(.largeTitle)
                .fontWeight(.bold)
            
            TextField("Target IP", text: $targetIP)
                .textFieldStyle(RoundedBorderTextFieldStyle())
                .frame(width: 200)
            
            Button("Connect") {
                // Here we would trigger Rust transport connect logic
                print("Connecting to \(targetIP)...")
                core_init() // Initialize core
                // Improve Usability: Append default port 4000 if user didn't specify
                let finalIP = targetIP.contains(":") ? targetIP : "\(targetIP):4000"
                core_connect(finalIP) // Start background network thread
                isConnected = true
            }
            .keyboardShortcut(.defaultAction)
        }
        .frame(width: 400, height: 300)
    }
}

struct StreamView: View {
    @Binding var isConnected: Bool
    @State private var currentFrame: CVPixelBuffer?
    @State private var rtt: UInt32 = 0
    @State private var fps: UInt32 = 0
    private let decoder = VideoDecoder()
    private let inputManager = InputManager()
    
    // Timer for stats
    let timer = Timer.publish(every: 1, on: .main, in: .common).autoconnect()
    
    var body: some View {
        ZStack {
            Color.black.edgesIgnoringSafeArea(.all)
            
            if let _ = currentFrame {
                MetalRenderer(currentFrame: $currentFrame)
                    .aspectRatio(16/9, contentMode: .fit)
            } else {
                Text("Connecting to stream...")
                    .foregroundColor(.white)
            }
            
            // Input Capture Overlay
            InputCaptureView(inputManager: inputManager)
            
            // Stats Overlay
            VStack {
                HStack {
                    VStack(alignment: .leading) {
                        Text("RTT: \(rtt) ms")
                        Text("Target FPS: \(fps)")
                    }
                    .foregroundColor(.green)
                    .font(.system(.body, design: .monospaced))
                    .padding(8)
                    .background(Color.black.opacity(0.6))
                    .cornerRadius(8)
                    
                    Spacer()
                }
                Spacer()
            }
            .padding()
        }
        .frame(minWidth: 800, minHeight: 600)
        .onAppear {
            // Start Decoder
            decoder.onFrameDecoded = { buffer in
                self.currentFrame = buffer
            }
            
            // Start Network Polling Loop
            DispatchQueue.global(qos: .userInteractive).async {
                let bufferSize = 65536
                let buffer = UnsafeMutablePointer<UInt8>.allocate(capacity: bufferSize)
                
                while isConnected {
                    let len = core_poll_frame(buffer, UInt32(bufferSize))
                    if len > 0 {
                        // Copy data to Swift Array for Decoder (or unsafe wrap if Decoder supports it)
                        // Decoder.decode takes [UInt8] currently.
                        let data = Array(UnsafeBufferPointer(start: buffer, count: Int(len)))
                        decoder.decode(packet: data)
                    } else {
                        // Sleep briefly to avoid busy loop if no data (though core_poll is non-blocking)
                        // Ideally core_poll should block with timeout.
                        // For MVP: 1ms sleep
                        Thread.sleep(forTimeInterval: 0.001)
                    }
                }
                
                buffer.deallocate()
            }
        }
        .onReceive(timer) { _ in
            var r: UInt32 = 0
            var f: UInt32 = 0
            core_get_stats(&r, &f)
            self.rtt = r
            self.fps = f
        }
        .onDisappear {
            inputManager.stopMonitoring()
            isConnected = false
        }
    }
}

struct InputCaptureView: NSViewRepresentable {
    let inputManager: InputManager
    
    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        // Ensure the view can accept key events
        return view
    }
    
    func updateNSView(_ nsView: NSView, context: Context) {
        // We attach monitor to the view to get local events
        DispatchQueue.main.async {
            // Only start if not already (logic inside manager handles re-entrance safe?)
            // Better: update logic.
            // For MVP: simple start
            self.inputManager.startMonitoring(view: nsView)
            
            // Make view first responder to get usage of key events
            nsView.window?.makeFirstResponder(nsView)
        }
    }
}
