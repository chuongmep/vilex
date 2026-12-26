import Cocoa
setbuf(stdout, nil)
let codes: [Character: CGKeyCode] = ["c":8,"a":0,"o":31]
func key(_ c: CGKeyCode, _ f: CGEventFlags = [], _ t: String? = nil) {
  for d in [true, false] {
    let e = CGEvent(keyboardEventSource: nil, virtualKey: c, keyDown: d)!; e.flags = f
    if let t { let u = Array(t.utf16); e.keyboardSetUnicodeString(stringLength: u.count, unicodeString: u) }
    e.post(tap: .cgSessionEventTap) } }
func wait(_ ms: UInt32) { usleep(ms * 1000) }
let all = AXUIElementCreateSystemWide()
func field() -> AXUIElement? { var v: CFTypeRef?; for _ in 0..<5 { if AXUIElementCopyAttributeValue(all, "AXFocusedUIElement" as CFString, &v) == .success { return (v as! AXUIElement) }; wait(50) }; return nil }
func state() -> String {
  guard let f = field() else { return "no field" }
  var v: CFTypeRef?, r: CFTypeRef?; AXUIElementCopyAttributeValue(f, "AXValue" as CFString, &v); AXUIElementCopyAttributeValue(f, "AXSelectedTextRange" as CFString, &r)
  var g = CFRange(location: -1, length: -1); if let r { AXValueGetValue(r as! AXValue, .cfRange, &g) }
  let s = (v as? String) ?? "nil"
  return "[" + s.unicodeScalars.map { $0.value == 0x202f ? "<202f>" : String($0) }.joined() + "] at \(g.location) len \(g.length)" }
let clear = { key(0, [], "\u{202f}") }, bs = { key(51) }, fwd = { key(117) }, sl = { key(123, [.maskShift, CGEventFlags(rawValue: 0xa00000)]) }, ins = { key(0, [], "X") }
func select(_ n: Int, _ len: Int) { var g = CFRange(location: n, length: len); if let f = field() { print("   set range", AXUIElementSetAttributeValue(f, "AXSelectedTextRange" as CFString, AXValueCreate(.cfRange, &g)!).rawValue) } }

let pid = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.Spotlight").first!.processIdentifier
func ms(_ f: () -> String) -> String { let t = DispatchTime.now(); let r = f(); return "\(r) \(Double(DispatchTime.now().uptimeNanoseconds - t.uptimeNanoseconds) / 1e6)ms" }
func ask(_ e: AXUIElement, _ a: String) -> String { AXUIElementSetMessagingTimeout(e, 0.05); var v: CFTypeRef?; let r = AXUIElementCopyAttributeValue(e, a as CFString, &v).rawValue
  guard let v else { return "\(a) \(r)" }
  if CFGetTypeID(v) == AXUIElementGetTypeID() { var p: pid_t = 0; AXUIElementGetPid(v as! AXUIElement, &p); return "\(a) pid \(p)" }; return "\(a) = \(v)" }
func windows() -> String { let l = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as! [[String: Any]]
  return "windows " + l.filter { ($0[kCGWindowOwnerPID as String] as? Int32) == pid }.map { "layer \($0[kCGWindowLayer as String]!) alpha \($0[kCGWindowAlpha as String]!) h \(($0[kCGWindowBounds as String] as! [String: Any])["Height"]!)" }.joined(separator: ";") + " of \(l.count)" }
func everything(_ n: String) { print("==", n); let sys = AXUIElementCreateSystemWide(), app = AXUIElementCreateApplication(pid)
  print("  win", ms { windows() })
  for a in ["AXFocusedUIElement", "AXFocusedWindow", "AXFrontmost"] { print("  app", ms { ask(app, a) }) }
  for a in ["AXFocusedApplication", "AXFocusedUIElement"] { print("  sys", ms { ask(sys, a) }) } }
print("pid", pid, "| start"); everything("closed, never opened")
for n in 1...6 {
  key(49, .maskCommand); wait(n % 2 == 0 ? 300 : 1200)
  key(8); wait(120); everything("open \(n) after c"); key(0); wait(120); everything("open \(n) after ca")
  wait(400); key(117); key(51); ins(); wait(300); print("  text", state())
  key(53); wait(150); key(53); wait(150); key(53); wait(500); everything("closed \(n)")
}
// no suggestion, caret in the middle and at the end
key(49, .maskCommand); wait(1200); for _ in 0..<3 { key(0, [], "q"); wait(100) }; wait(300); key(117); wait(200); print("  end fwd", state()); key(123, CGEventFlags(rawValue: 0xa00000)); wait(200); print("  middle", state())
