// Enregistre la fenêtre d'un processus IMAGE PAR IMAGE, telle que le serveur de fenêtres la compose
// (couches Metal « dessus », verres natifs, page) — ce que `shot` (relu du GPU, sans les couches
// d'AppKit) ne voit pas. Pour les glitches de composition (vague 4I, axe rendu : I-3, I-4, I-5).
//
//   swiftc -O apps/desktop/bench/winrec.swift -o /tmp/winrec
//   /tmp/winrec <pid> <dossier> <secondes> [x,y,l,h en points, repère de la fenêtre]
//   WINREC_HALF=1 : images à moitié de la taille (1 pixel par point) — moins de travail sur un Mac chargé.
//
// Écrit `NNNNN.png` (une image par trame COMPOSÉE qui change ; rien quand rien ne bouge) et
// `times.txt` (`<n> <instant d'affichage, s>`). Exige l'autorisation « Enregistrement de l'écran ».
// La fenêtre peut être hors de l'écran (banc au coin) : ScreenCaptureKit lit sa propre surface.
import CoreImage
import CoreMedia
import Foundation
import ImageIO
import ScreenCaptureKit
import UniformTypeIdentifiers

let args = CommandLine.arguments
guard args.count >= 4, let pid = Int32(args[1]), let seconds = Double(args[3]) else {
    FileHandle.standardError.write("usage : winrec <pid> <dossier> <secondes> [x,y,l,h]\n".data(using: .utf8)!)
    exit(2)
}
let folder = URL(fileURLWithPath: args[2])
try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
let crop: CGRect? = args.count > 4 ? {
    let v = args[4].split(separator: ",").compactMap { Double($0) }
    return v.count == 4 ? CGRect(x: v[0], y: v[1], width: v[2], height: v[3]) : nil
}() : nil

final class Recorder: NSObject, SCStreamOutput {
    let context = CIContext()
    let writer = DispatchQueue(label: "winrec.writer")
    let frames = DispatchQueue(label: "winrec.frames")
    var index = 0
    var times: [String] = []
    var scale: CGFloat = 2

    func stream(_ stream: SCStream, didOutputSampleBuffer sample: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .screen,
              let attachments = CMSampleBufferGetSampleAttachmentsArray(sample, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]],
              let info = attachments.first,
              let raw = info[.status] as? Int, SCFrameStatus(rawValue: raw) == .complete,
              let buffer = CMSampleBufferGetImageBuffer(sample) else { return }
        let at = CMSampleBufferGetPresentationTimeStamp(sample).seconds
        var image = CIImage(cvPixelBuffer: buffer)
        if let crop {
            let h = image.extent.height
            let r = CGRect(x: crop.minX * scale, y: h - (crop.maxY * scale), width: crop.width * scale, height: crop.height * scale)
            image = image.cropped(to: r).transformed(by: CGAffineTransform(translationX: -r.minX, y: -r.minY))
        }
        if half {
            image = image.transformed(by: CGAffineTransform(scaleX: 0.5, y: 0.5))
        }
        guard let cg = context.createCGImage(image, from: image.extent) else { return }
        let n = index
        index += 1
        times.append("\(n) \(String(format: "%.6f", at))")
        let url = folder.appendingPathComponent(String(format: "%05d.png", n))
        writer.async {
            guard let dest = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil) else { return }
            CGImageDestinationAddImage(dest, cg, nil)
            CGImageDestinationFinalize(dest)
        }
    }
}

let half = ProcessInfo.processInfo.environment["WINREC_HALF"] == "1"
let recorder = Recorder()
let done = DispatchSemaphore(value: 0)
Task {
    do {
        let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: false)
        let windows = content.windows.filter { $0.owningApplication?.processID == pid && $0.frame.width > 400 }
        guard let window = windows.max(by: { $0.frame.width * $0.frame.height < $1.frame.width * $1.frame.height }) else {
            FileHandle.standardError.write("aucune fenêtre pour le pid \(pid)\n".data(using: .utf8)!)
            exit(3)
        }
        let filter = SCContentFilter(desktopIndependentWindow: window)
        let config = SCStreamConfiguration()
        recorder.scale = CGFloat(filter.pointPixelScale)
        config.width = Int(window.frame.width * recorder.scale)
        config.height = Int(window.frame.height * recorder.scale)
        config.minimumFrameInterval = CMTime(value: 1, timescale: 120)
        config.queueDepth = 8
        config.showsCursor = false
        config.pixelFormat = kCVPixelFormatType_32BGRA
        let stream = SCStream(filter: filter, configuration: config, delegate: nil)
        try stream.addStreamOutput(recorder, type: .screen, sampleHandlerQueue: recorder.frames)
        try await stream.startCapture()
        print("fenêtre \(window.windowID) \(Int(window.frame.width))×\(Int(window.frame.height)) à \(Int(window.frame.minX)),\(Int(window.frame.minY)) — \(seconds) s")
        try await Task.sleep(nanoseconds: UInt64(seconds * 1_000_000_000))
        try await stream.stopCapture()
        // Les dernières images arrivent encore un instant après l'arrêt.
        try await Task.sleep(nanoseconds: 300_000_000)
        recorder.frames.sync {}
        recorder.writer.sync {}
        try recorder.times.joined(separator: "\n").appending("\n").write(to: folder.appendingPathComponent("times.txt"), atomically: true, encoding: .utf8)
        print("\(recorder.index) images → \(folder.path)")
    } catch {
        FileHandle.standardError.write("échec : \(error)\n".data(using: .utf8)!)
        exit(4)
    }
    done.signal()
}
done.wait()
