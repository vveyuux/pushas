// window <url> <width> <height> <light|dark> <mock.js> <picture.png> <check.js>...
// Opens the app in the WebView of this Mac, behind the other windows. Every check begins with a fresh load.
import Cocoa
import WebKit

let given = CommandLine.arguments
let size = NSRect(x: 0, y: 0, width: Double(given[2])!, height: Double(given[3])!)
let text = { (path: String) in try! String(contentsOfFile: path, encoding: .utf8) }

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let setup = WKWebViewConfiguration()
setup.websiteDataStore = .nonPersistent()
setup.userContentController.addUserScript(WKUserScript(source: text(given[5]), injectionTime: .atDocumentStart, forMainFrameOnly: true))
let view = WKWebView(frame: size, configuration: setup)
// Behind other windows WebKit stops the animations, and nothing would ever open.
let occlusion = NSSelectorFromString("_setWindowOcclusionDetectionEnabled:")
if view.responds(to: occlusion) {
  typealias Set = @convention(c) (AnyObject, Selector, Bool) -> Void
  unsafeBitCast(view.method(for: occlusion), to: Set.self)(view, occlusion, false)
}
let window = NSWindow(contentRect: size, styleMask: [.borderless], backing: .buffered, defer: false)
window.appearance = NSAppearance(named: given[4] == "dark" ? .darkAqua : .aqua)
window.contentView = view
window.orderBack(nil)

@MainActor func run() async {
  for path in given[7...] {
    view.load(URLRequest(url: URL(string: given[1])!))
    try? await Task.sleep(for: .milliseconds(3500)) // the opening screen
    for _ in 0..<60 { // a slow computer takes longer
      if (try? await view.evaluateJavaScript("!!document.querySelector('nav .plus')")) as? Bool == true { break }
      try? await Task.sleep(for: .milliseconds(500))
    }
    var said = ""
    do { said = try await view.callAsyncJavaScript(text(path), contentWorld: .page) as? String ?? "" } catch { said = "THROW \(error)" }
    print(said)
    if said.contains("FAIL ") || said.contains("THROW "), let shot = try? await view.takeSnapshot(configuration: nil) {
      try? NSBitmapImageRep(data: shot.tiffRepresentation!)!.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: given[6]))
    }
  }
  exit(0)
}
Task { await run() }
app.run()
