import AppKit
import CoreGraphics
import Foundation
import Vision

enum FixtureError: Error { case unavailable, invalidCommand }
let arguments = Array(CommandLine.arguments.dropFirst())
switch arguments.first {
case "permissions":
    let permissions = ["screenCapture": CGPreflightScreenCaptureAccess(),
                       "pointerInput": CGPreflightPostEventAccess()]
    FileHandle.standardOutput.write(try JSONSerialization.data(withJSONObject: permissions))
case "foreground":
    guard let app = NSWorkspace.shared.frontmostApplication,
          let path = app.executableURL?.path else {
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
    guard arguments.count == 2,
          let image = NSImage(contentsOfFile: arguments[1]),
          let bitmap = image.cgImage(forProposedRect: nil, context: nil, hints: nil)
    else { throw FixtureError.unavailable }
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
default:
    throw FixtureError.invalidCommand
}
