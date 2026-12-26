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
let ways: [(String, [() -> Void])] = [
  ("now: bs X", [bs, ins]), ("bs bs X", [bs, bs, ins]), ("clear bs bs X", [clear, bs, bs, ins]), ("clear sl sl X", [clear, sl, sl, ins]),
  ("sl X", [sl, ins]), ("sl sl X", [sl, sl, ins]), ("fwd bs X", [fwd, bs, ins]), ("fwd sl X", [fwd, sl, ins]),
  ("letter bs bs X", [{ key(0, [], "q") }, bs, bs, ins]), ("letter sl sl X", [{ key(0, [], "q") }, sl, sl, ins]),
  ("AX range X", [{ select(1, 1) }, ins]), ("AX range long X", [{ select(1, 99) }, ins]) ]
key(49, .maskCommand); wait(2000)
for word in ["ca", "co"] { for (name, steps) in ways { for slow in [false, true] {
  key(0, .maskCommand); wait(80); bs(); wait(250)
  for c in word { key(codes[c]!); wait(300) }
  print("\(word) | \(name) | \(slow ? "slow" : "burst") | start \(state())")
  for s in steps { s(); if slow { wait(150); print("     ", state()) } }
  wait(350); print("   end", state())
} } }
