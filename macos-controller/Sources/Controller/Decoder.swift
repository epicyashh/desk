import VideoToolbox
import CoreMedia

class VideoDecoder {
    private var session: VTDecompressionSession?
    private var formatDescription: CMVideoFormatDescription?
    
    // Callback for decoded frames: (CVPixelBuffer) -> Void
    var onFrameDecoded: ((CVPixelBuffer) -> Void)?
    
    init() {}
    
    func decode(packet: [UInt8]) {
        // 1. Extract NAL type
        // Simple parser for MVP: assuming 4-byte start code 0000 0001
        // Real implementation needs robust parser (like H264Decoder in other libs)
        
        let nalType = packet[4] & 0x1F
        
        if nalType == 7 { // SPS
            // Should be followed by PPS (8) in standard stream or separate
            // For MVP simplifiction: assume packet contains SPS + PPS
            // Re-create format description
            createFormatDescription(pps: [], sps: packet) // Placeholder parsing
            return
        }
        
        guard let session = session else {
            // Drop until we have SPS/PPS and session
            return
        }
        
        // 2. Create Block Buffer
        var blockBuffer: CMBlockBuffer?
        let status = packet.withUnsafeBytes { buffer in
            CMBlockBufferCreateWithMemoryBlock(
                allocator: kCFAllocatorDefault, 
                memoryBlock: nil, 
                blockLength: packet.count, 
                blockAllocator: kCFAllocatorDefault, 
                customBlockSource: nil, 
                offsetToData: 0, 
                dataLength: packet.count, 
                flags: 0, 
                blockBufferOut: &blockBuffer
            )
        }
        
        guard status == kCMBlockBufferNoErr, let blockBuffer = blockBuffer else { return }
        
        // Copy packet data into block buffer (since we used nil memory block above, wait, 
        // actually CreateWithMemoryBlock with nil needs us to alloc and copy or use a different API.
        // Better: CMBlockBufferCreateWithMemoryBlock with the actual data copy to be safe.
        // Swift-y way: alloc buffer, copy.
        
        CMBlockBufferReplaceDataBytes(with: packet, blockBuffer: blockBuffer, offsetIntoDestination: 0, dataLength: packet.count)

        // 3. Create Sample Buffer
        var sampleBuffer: CMSampleBuffer?
        var timingInfo = CMSampleTimingInfo(duration: CMTime.invalid, presentationTimeStamp: CMTime.invalid, decodeTimeStamp: CMTime.invalid)
        let sampleSize = packet.count
        
        let sampleStatus = CMSampleBufferCreateReady(
            allocator: kCFAllocatorDefault, 
            dataBuffer: blockBuffer, 
            formatDescription: self.formatDescription, 
            sampleCount: 1, 
            sampleTimingEntryCount: 1, 
            sampleTimingArray: &timingInfo, 
            sampleSizeEntryCount: 1, 
            sampleSizeArray: [sampleSize], 
            sampleBufferOut: &sampleBuffer
        )
        
        guard sampleStatus == noErr, let sampleBuffer = sampleBuffer else { return }
        
        // 4. Decode
        var flags: VTDecodeInfoFlags = []
        VTDecompressionSessionDecodeFrame(session, sampleBuffer: sampleBuffer, flags: [._EnableAsynchronousDecompression], frameRefcon: nil, infoFlagsOut: &flags)
    }
    
    private func createFormatDescription(pps: [UInt8], sps: [UInt8]) {
        sps.withUnsafeBufferPointer { spsBuffer in
            pps.withUnsafeBufferPointer { ppsBuffer in
                guard let spsBase = spsBuffer.baseAddress,
                      let ppsBase = ppsBuffer.baseAddress else { return }
                
                let parameterSetPointers = [spsBase, ppsBase]
                let parameterSetSizes = [sps.count, pps.count]
                
                var formatDesc: CMFormatDescription?
                let status = parameterSetPointers.withUnsafeBufferPointer { paramSetPointersBuffer in
                    parameterSetSizes.withUnsafeBufferPointer { paramSetSizesBuffer in
                        CMVideoFormatDescriptionCreateFromH264ParameterSets(
                            allocator: kCFAllocatorDefault,
                            parameterSetCount: 2,
                            parameterSetPointers: paramSetPointersBuffer.baseAddress!,
                            parameterSetSizes: paramSetSizesBuffer.baseAddress!,
                            nalUnitHeaderLength: 4,
                            formatDescriptionOut: &formatDesc
                        )
                    }
                }
                
                if status == noErr {
                    self.formatDescription = formatDesc
                    createDecompressionSession()
                }
            }
        }
    }

    private func createDecompressionSession() {
        guard let formatDescription = self.formatDescription else { return }
        
        var outputCallback = VTDecompressionOutputCallbackRecord(
            decompressionOutputCallback: callback,
            decompressionOutputRefCon: Unmanaged.passUnretained(self).toOpaque()
        )
        
        // Attributes: Destination pixel buffer format
        let destinationPixelBufferAttributes: [String: Any] = [
            kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA,
            kCVPixelBufferMetalCompatibilityKey as String: true
        ]
        
        let status = VTDecompressionSessionCreate(
            allocator: kCFAllocatorDefault,
            formatDescription: formatDescription,
            decoderSpecification: nil,
            imageBufferAttributes: destinationPixelBufferAttributes as CFDictionary,
            outputCallback: &outputCallback,
            decompressionSessionOut: &self.session
        )
        
        if status != noErr {
            print("Failed to create decompression session: \(status)")
        }
    }
}

// Global/Standalone C-function style callback
func callback(
    decompressionOutputRefCon: UnsafeMutableRawPointer?,
    sourceFrameRefCon: UnsafeMutableRawPointer?,
    status: OSStatus,
    infoFlags: VTDecodeInfoFlags,
    imageBuffer: CVImageBuffer?,
    presentationTimeStamp: CMTime,
    duration: CMTime
) {
    guard status == noErr, let imageBuffer = imageBuffer, let refCon = decompressionOutputRefCon else { return }
    
    let decoder = Unmanaged<VideoDecoder>.fromOpaque(refCon).takeUnretainedValue()
    
    DispatchQueue.main.async {
        decoder.onFrameDecoded?(imageBuffer)
    }
}
