import AppKit
import CoreGraphics
import Foundation
import Metal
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
                       Double(CGDisplayPixelsWide(display)), Double(CGDisplayPixelsHigh(display))]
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
    // This native control isolates window capture and Vision from GPUI/Metal.
    guard arguments.count == 2 else { throw FixtureError.invalidCommand }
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
    window.contentView = content
    window.center()
    DispatchQueue.main.async {
        window.makeKeyAndOrderFront(nil)
        app.activate()
    }
    // Keep the isolated control bounded even if its driver cannot discover it.
    DispatchQueue.main.asyncAfter(deadline: .now() + 25) { app.terminate(nil) }
    app.run()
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
default:
    throw FixtureError.invalidCommand
}
