import AppKit
import CoreGraphics
import Foundation
import Metal
import QuartzCore
import Vision

enum FixtureError: Error { case unavailable, invalidCommand }

func captureBitmap(_ path: String) throws -> CGImage {
    guard let image = NSImage(contentsOfFile: path),
          let bitmap = image.cgImage(forProposedRect: nil, context: nil, hints: nil)
    else { throw FixtureError.unavailable }
    return bitmap
}

func samplePixels(_ bitmap: CGImage) throws -> [String: Int] {
    let side = 48
    var sampled = [UInt8](repeating: 0, count: side * side * 4)
    return try sampled.withUnsafeMutableBytes { data in
        let rgba = CGBitmapInfo.byteOrder32Big.rawValue | CGImageAlphaInfo.premultipliedLast.rawValue
        guard let context = CGContext(data: data.baseAddress, width: side, height: side,
                                      bitsPerComponent: 8, bytesPerRow: side * 4,
                                      space: CGColorSpaceCreateDeviceRGB(),
                                      bitmapInfo: rgba)
        else { throw FixtureError.unavailable }
        context.interpolationQuality = .none
        context.draw(bitmap, in: CGRect(x: 0, y: 0, width: CGFloat(side), height: CGFloat(side)))
        var colors = Set<Int>()
        var darkest = 255, brightest = 0, opaque = 0
        for index in stride(from: 0, to: data.count, by: 4) {
            let r = Int(data[index]), g = Int(data[index + 1]), b = Int(data[index + 2])
            let luma = (3 * r + 6 * g + b) / 10
            darkest = min(darkest, luma)
            brightest = max(brightest, luma)
            colors.insert((r >> 4) << 8 | (g >> 4) << 4 | (b >> 4))
            if data[index + 3] == 255 { opaque += 1 }
        }
        return ["pixelWidth": bitmap.width, "pixelHeight": bitmap.height,
                "colorBuckets": colors.count, "lumaRange": brightest - darkest,
                "opaquePercent": opaque * 100 / (side * side)]
    }
}

final class MetalPatchView: NSView {
    override func makeBackingLayer() -> CALayer { CAMetalLayer() }
}

@MainActor
final class MetalReference {
    let view = MetalPatchView(frame: NSRect(x: 300, y: 24, width: 224, height: 104))
    private let directory: URL
    private let device = MTLCreateSystemDefaultDevice()
    private var queue: MTLCommandQueue?
    private let phases = [("red_first", true), ("blue", false), ("red_second", true)]
    private var nextPhase = 0
    private var reports = [String: [String: Any]]()

    init(directory: URL) {
        self.directory = directory
        view.wantsLayer = true
    }

    func start() {
        let layer = view.layer as? CAMetalLayer
        queue = device?.makeCommandQueue()
        var setup: [String: Any] = ["device": device != nil, "layer": layer != nil, "queue": queue != nil]
        if let window = view.window, let screen = window.screen,
           (screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber)?.uint32Value
               == CGMainDisplayID() {
            let rect = window.convertToScreen(view.convert(view.bounds, to: nil))
            let screenBounds = CGDisplayBounds(CGMainDisplayID())
            let y = screenBounds.minY + screen.frame.maxY - rect.midY
            setup["sameMainDisplay"] = true
            setup["displayId"] = CGMainDisplayID()
            setup["samplePoints"] = [0.25, 0.5, 0.75].map { fraction in
                [Double(screenBounds.minX + rect.minX - screen.frame.minX) + fraction * Double(rect.width), Double(y)]
            }
            layer?.contentsScale = window.backingScaleFactor
            layer?.drawableSize = CGSize(width: view.bounds.width * window.backingScaleFactor,
                                         height: view.bounds.height * window.backingScaleFactor)
        }
        write(setup, name: "setup.json")
        guard setup["sameMainDisplay"] as? Bool == true, let layer, let device, queue != nil else { return }
        layer.device = device
        layer.pixelFormat = .bgra8Unorm
        layer.colorspace = CGColorSpace(name: CGColorSpace.sRGB)
        layer.isOpaque = true
        layer.allowsNextDrawableTimeout = true
        _ = Timer.scheduledTimer(withTimeInterval: 0.1, repeats: true) { [weak self] timer in
            DispatchQueue.main.async {
                guard let self, self.nextPhase < self.phases.count else { timer.invalidate(); return }
                let (phase, red) = self.phases[self.nextPhase]
                let request = self.directory.appendingPathComponent("\(phase).request")
                guard FileManager.default.fileExists(atPath: request.path) else { return }
                self.nextPhase += 1
                self.render(phase: phase, red: red)
            }
        }
    }

    private func render(phase: String, red: Bool) {
        record(["requested": true], phase: phase)
        guard let drawable = (view.layer as? CAMetalLayer)?.nextDrawable() else {
            record(["failure": "drawable_unavailable"], phase: phase)
            return
        }
        record(["drawableAcquired": true], phase: phase)
        guard let command = queue?.makeCommandBuffer() else {
            record(["failure": "command_unavailable"], phase: phase)
            return
        }
        let pass = MTLRenderPassDescriptor()
        pass.colorAttachments[0].texture = drawable.texture
        pass.colorAttachments[0].loadAction = .clear
        pass.colorAttachments[0].storeAction = .store
        pass.colorAttachments[0].clearColor = red ? MTLClearColorMake(1, 0, 0, 1) : MTLClearColorMake(0, 0, 1, 1)
        guard let encoder = command.makeRenderCommandEncoder(descriptor: pass) else {
            record(["failure": "encoder_unavailable"], phase: phase)
            return
        }
        encoder.endEncoding()
        drawable.addPresentedHandler { [weak self] shown in
            let presented = shown.presentedTime > 0
            DispatchQueue.main.async {
                self?.record(["presentCallback": true, "drawablePresented": presented], phase: phase)
            }
        }
        command.addCompletedHandler { [weak self] finished in
            let completed = finished.status == .completed
            DispatchQueue.main.async {
                var fields: [String: Any] = ["commandCompleted": completed]
                if !completed { fields["failure"] = "command_failed" }
                self?.record(fields, phase: phase)
            }
        }
        command.present(drawable)
        command.commit()
        record(["commandCommitted": true], phase: phase)
    }

    private func record(_ fields: [String: Any], phase: String) {
        reports[phase, default: [:]].merge(fields) { _, next in next }
        write(reports[phase] ?? [:], name: "\(phase).json")
    }

    private func write(_ fields: [String: Any], name: String) {
        guard let bytes = try? JSONSerialization.data(withJSONObject: fields) else { return }
        try? bytes.write(to: directory.appendingPathComponent(name), options: .atomic)
    }
}

let arguments = Array(CommandLine.arguments.dropFirst())
switch arguments.first {
case "permissions":
    let permissions = ["screenCapture": CGPreflightScreenCaptureAccess(),
                       "pointerInput": CGPreflightPostEventAccess()]
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: permissions))
case "main-display":
    let display = CGMainDisplayID()
    let bounds = CGDisplayBounds(display)
    let coordinates = [Double(bounds.minX), Double(bounds.minY), Double(bounds.width), Double(bounds.height),
                       Double(CGDisplayPixelsWide(display)), Double(CGDisplayPixelsHigh(display)), Double(display)]
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: coordinates))
case "hardware":
    let device = MTLCreateSystemDefaultDevice()
    var result = ["metalDevice": device != nil]
    if let device {
        result["metalHeadless"] = device.isHeadless
        result["metalLowPower"] = device.isLowPower
        result["metalUnifiedMemory"] = device.hasUnifiedMemory
    }
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: result))
case "reference":
    // This synchronous entry point is on the main thread. AppKit and its
    // Metal backing layer share the main actor for the reference's lifetime.
    try MainActor.assumeIsolated {
        guard arguments.count == 2 || arguments.count == 3 else { throw FixtureError.invalidCommand }
        let pidFile = URL(fileURLWithPath: arguments[1])
        let pid = ProcessInfo.processInfo.processIdentifier
        try Data(String(pid).utf8).write(to: pidFile, options: .atomic)
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 560, height: 260),
                              styleMask: [.titled, .closable], backing: .buffered, defer: false)
        window.title = "Native visual probe"
        window.isReleasedWhenClosed = false
        let content = NSView(frame: NSRect(x: 0, y: 0, width: 560, height: 260))
        content.wantsLayer = true
        content.layer?.backgroundColor = NSColor.white.cgColor
        let label = NSTextField(labelWithString: "Vessel Capture Reference")
        label.frame = NSRect(x: 24, y: 150, width: 512, height: 54)
        label.textColor = .black
        label.font = .systemFont(ofSize: 32, weight: .semibold)
        content.addSubview(label)
        let control = NSButton(title: "Reference Button", target: nil, action: nil)
        control.frame = NSRect(x: 24, y: 56, width: 200, height: 50)
        content.addSubview(control)
        let metal = arguments.count == 3 ? MetalReference(directory: URL(fileURLWithPath: arguments[2])) : nil
        if let metal { content.addSubview(metal.view) }
        window.contentView = content
        window.center()
        DispatchQueue.main.async {
            window.makeKeyAndOrderFront(nil)
            app.activate()
            metal?.start()
        }
        // Keep the isolated control bounded even if its driver cannot discover it.
        DispatchQueue.main.asyncAfter(deadline: .now() + (metal == nil ? 25.0 : 55.0)) { app.terminate(nil) }
        withExtendedLifetime(metal) { app.run() }
    }
case "foreground", "window", "application":
    let process: NSRunningApplication?
    if arguments.first == "window" {
        guard arguments.count == 2, let pid = Int32(arguments[1]) else { throw FixtureError.invalidCommand }
        process = NSRunningApplication(processIdentifier: pid)
    } else if arguments.first == "application" {
        guard arguments.count == 2 else { throw FixtureError.invalidCommand }
        let executable = URL(fileURLWithPath: arguments[1]).resolvingSymlinksInPath().path
        process = NSWorkspace.shared.runningApplications.first {
            $0.executableURL?.resolvingSymlinksInPath().path == executable
        }
    } else {
        process = NSWorkspace.shared.frontmostApplication
    }
    guard let app = process, let path = app.executableURL?.path else {
        FileHandle.standardOutput.write(Data("null".utf8))
        break
    }
    let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements],
                                           kCGNullWindowID) as? [[String: Any]] ?? []
    var result: [String: Any] = ["pid": app.processIdentifier, "path": path,
                                 "window": 0, "bounds": NSNull()]
    for candidate in windows {
        guard let owner = candidate[kCGWindowOwnerPID as String] as? NSNumber,
              owner.int32Value == app.processIdentifier,
              let layer = candidate[kCGWindowLayer as String] as? NSNumber, layer.intValue == 0,
              let number = candidate[kCGWindowNumber as String] as? NSNumber,
              let dimensions = candidate[kCGWindowBounds as String] as? [String: Double],
              dimensions["Width", default: 0] > 150, dimensions["Height", default: 0] > 150
        else { continue }
        result["window"] = number
        result["bounds"] = dimensions
        break
    }
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: result))
case "click":
    guard arguments.count == 3, let x = Double(arguments[1]), let y = Double(arguments[2])
    else { throw FixtureError.invalidCommand }
    let point = CGPoint(x: CGFloat(x), y: CGFloat(y))
    guard let down = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDown, mouseCursorPosition: point, mouseButton: .left),
          let up = CGEvent(mouseEventSource: nil, mouseType: .leftMouseUp, mouseCursorPosition: point, mouseButton: .left)
    else { throw FixtureError.unavailable }
    down.post(tap: .cghidEventTap)
    up.post(tap: .cghidEventTap)
case "ocr":
    guard arguments.count == 2 else { throw FixtureError.invalidCommand }
    let bitmap = try captureBitmap(arguments[1])
    let request = VNRecognizeTextRequest()
    request.recognitionLanguages = ["en-US"]
    try VNImageRequestHandler(cgImage: bitmap).perform([request])
    let width = Double(bitmap.width), height = Double(bitmap.height)
    let lines = (request.results ?? []).compactMap { result -> [String: Any]? in
        guard let text = result.topCandidates(1).first else { return nil }
        let box = result.boundingBox
        return ["words": [["text": text.string, "x": Double(box.minX) * width,
                           "y": (1 - Double(box.maxY)) * height, "w": Double(box.width) * width,
                           "h": Double(box.height) * height]]]
    }
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: lines))
case "frame":
    guard arguments.count == 2 else { throw FixtureError.invalidCommand }
    let sample = try samplePixels(captureBitmap(arguments[1]))
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: sample))
case "sample-colors":
    guard arguments.count == 8,
          let bitmap = NSBitmapImageRep(data: try Data(contentsOf: URL(fileURLWithPath: arguments[1])))
    else { throw FixtureError.invalidCommand }
    let colors = try stride(from: 2, to: arguments.count, by: 2).map { offset in
        guard let x = Int(arguments[offset]), let y = Int(arguments[offset + 1]),
              x >= 0, y >= 0, x < bitmap.pixelsWide, y < bitmap.pixelsHigh,
              let color = bitmap.colorAt(x: x, y: y)?.usingColorSpace(.sRGB)
        else { throw FixtureError.invalidCommand }
        if color.redComponent >= 0.75 && color.greenComponent <= 0.25 && color.blueComponent <= 0.25 { return "red" }
        if color.blueComponent >= 0.75 && color.greenComponent <= 0.25 && color.redComponent <= 0.25 { return "blue" }
        return "other"
    }
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: colors))
default:
    throw FixtureError.invalidCommand
}
