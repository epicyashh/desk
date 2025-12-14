import Cocoa
import CoreBridge

class InputManager {
    private var monitor: Any?
    private var view: NSView?
    
    // Monitors local events on the specific view
    func startMonitoring(view: NSView) {
        self.view = view
        
        let mask: NSEvent.EventTypeMask = [.mouseMoved, .leftMouseDown, .leftMouseUp, .rightMouseDown, .rightMouseUp, .keyDown, .keyUp, .scrollWheel]
        
        // We use addLocalMonitor because we only care when the window is focused/active for now
        monitor = NSEvent.addLocalMonitorForEvents(matching: mask) { [weak self] event in
            self?.handle(event: event)
            return event // Return event to let system process it too (or nil to suppress)
        }
    }
    
    func stopMonitoring() {
        if let monitor = monitor {
            NSEvent.removeMonitor(monitor)
            self.monitor = nil
        }
        view = nil
    }
    
    private func handle(event: NSEvent) {
        guard let view = view else { return }
        
        // Convert window point to view point
        let locationInWindow = event.locationInWindow
        let point = view.convert(locationInWindow, from: nil)
        
        // Normalize (0.0 - 1.0)
        // macOS coords: Origin bottom-left. We want top-left usually for Windows?
        // Let's standardise on Top-Left.
        let width = view.bounds.width
        let height = view.bounds.height
        
        let x = Float(point.x / width)
        let y = Float((height - point.y) / height) // Flip Y
        
        // Monitor ID stub (MVP: 0)
        let monitorId: UInt8 = 0
        
        switch event.type {
        case .mouseMoved, .leftMouseDragged, .rightMouseDragged:
            core_send_mouse_move(x, y, monitorId)
            
        case .leftMouseDown:
            core_send_mouse_down(0, monitorId) // 0 = Left
            
        case .leftMouseUp:
            core_send_mouse_up(0, monitorId)
            
        case .rightMouseDown:
            core_send_mouse_down(1, monitorId) // 1 = Right
            
        case .rightMouseUp:
            core_send_mouse_up(1, monitorId)
            
        case .keyDown:
            if let keyCode = UInt32(exactly: event.keyCode) {
                core_send_key_down(keyCode, monitorId)
            }
            
        case .keyUp:
             if let keyCode = UInt32(exactly: event.keyCode) {
                core_send_key_up(keyCode, monitorId)
            }
            
        default:
            break
        }
    }
}
