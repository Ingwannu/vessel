// Query WindowServer for the window of the real foreground application.
ObjC.import("AppKit");
ObjC.import("CoreGraphics");

function run() {
  const app = $.NSWorkspace.sharedWorkspace.frontmostApplication;
  const pid = app.processIdentifier;
  const executable = app.executableURL;
  const path = executable ? ObjC.unwrap(executable.path) : null;
  const windows = ObjC.deepUnwrap($.CGWindowListCopyWindowInfo(17, 0)) || [];
  const window = windows.find((entry) => entry.kCGWindowOwnerPID === pid
    && entry.kCGWindowLayer === 0 && entry.kCGWindowBounds.Width > 150
    && entry.kCGWindowBounds.Height > 150);
  return JSON.stringify({ pid, path, window: window ? window.kCGWindowNumber : 0,
    bounds: window ? window.kCGWindowBounds : null });
}
