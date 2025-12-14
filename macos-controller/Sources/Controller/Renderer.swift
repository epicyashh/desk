import SwiftUI
import MetalKit
import CoreImage

struct MetalRenderer: NSViewRepresentable {
    @Binding var currentFrame: CVPixelBuffer?
    
    func makeNSView(context: Context) -> MTKView {
        let view = MTKView()
        view.device = MTLCreateSystemDefaultDevice()
        view.framebufferOnly = false
        view.delegate = context.coordinator
        view.enableSetNeedsDisplay = true
        view.isPaused = true // We trigger drawing manually
        return view
    }
    
    func updateNSView(_ nsView: MTKView, context: Context) {
        if currentFrame != nil {
            nsView.draw()
        }
    }
    
    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }
    
    class Coordinator: NSObject, MTKViewDelegate {
        var parent: MetalRenderer
        var commandQueue: MTLCommandQueue?
        var ciContext: CIContext?
        
        init(_ parent: MetalRenderer) {
            self.parent = parent
            if let device = MTLCreateSystemDefaultDevice() {
                self.commandQueue = device.makeCommandQueue()
                self.ciContext = CIContext(mtlDevice: device)
            }
        }
        
        func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}
        
        func draw(in view: MTKView) {
            guard let drawable = view.currentDrawable,
                  let frame = parent.currentFrame,
                  let commandQueue = commandQueue,
                  let ciContext = ciContext,
                  let buffer = commandQueue.makeCommandBuffer() else {
                return
            }
            
            let ciImage = CIImage(cvPixelBuffer: frame)
            
            // Simple scale to fit (fill aspect)
            let targetSize = view.drawableSize
            let scaleX = targetSize.width / ciImage.extent.width
            let scaleY = targetSize.height / ciImage.extent.height
            let scale = min(scaleX, scaleY)
            
            let transformedImage = ciImage.transformed(by: CGAffineTransform(scaleX: scale, y: scale))
            
            // Center the image
            let originX = (targetSize.width - transformedImage.extent.width) / 2
            let originY = (targetSize.height - transformedImage.extent.height) / 2
            
            // Render
            let destination = CIRenderDestination(
                width: Int(view.drawableSize.width),
                height: Int(view.drawableSize.height),
                pixelFormat: .bgra8Unorm,
                commandBuffer: buffer
            ) { [weak drawable] () -> MTLTexture in
                return drawable!.texture
            }
            
            _ = try? ciContext.startTask(toRender: transformedImage, from: transformedImage.extent.offsetBy(dx: -originX, dy: -originY), to: destination, at: .zero)
            
            buffer.present(drawable)
            buffer.commit()
        }
    }
}
