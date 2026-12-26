import Cocoa
import Carbon
func name(_ pid: pid_t) -> String { NSRunningApplication(processIdentifier: pid)?.bundleIdentifier ?? "?" }
func look(_ label: String) {
  RunLoop.current.run(until: Date().addingTimeInterval(0.1))
  print("== \(label) front=\(NSWorkspace.shared.frontmostApplication?.bundleIdentifier ?? "nil") secure=\(IsSecureEventInputEnabled())")
  let all = AXUIElementCreateSystemWide()
  print(" set timeout \(AXUIElementSetMessagingTimeout(all, 0.1).rawValue)")
  for key in [kAXFocusedApplicationAttribute, kAXFocusedUIElementAttribute] {
    var v: CFTypeRef?
    let t = Date(); let e = AXUIElementCopyAttributeValue(all, key as CFString, &v); let ms = Date().timeIntervalSince(t) * 1000
    var pid: pid_t = 0
    if let v { AXUIElementGetPid(v as! AXUIElement, &pid) }
    var role: CFTypeRef?; var val: CFTypeRef?; var sel: CFTypeRef?
    if let v { let x = v as! AXUIElement; AXUIElementCopyAttributeValue(x, "AXRole" as CFString, &role); AXUIElementCopyAttributeValue(x, "AXValue" as CFString, &val); AXUIElementCopyAttributeValue(x, "AXSelectedText" as CFString, &sel) }
    print(String(format: " %@ err=%d pid=%d %@ %.2fms", key, e.rawValue, pid, name(pid), ms), role ?? "", val ?? "", "selected:", sel ?? "")
  }
  let t = Date()
  let w = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
  print(String(format: " windows %.2fms ", Date().timeIntervalSince(t) * 1000), w.prefix(6).map { "\($0["kCGWindowOwnerName"] ?? "?")/\($0["kCGWindowLayer"] ?? "?")" })
}
func key(_ c: CGKeyCode, _ f: CGEventFlags = []) { for d in [true, false] { let e = CGEvent(keyboardEventSource: nil, virtualKey: c, keyDown: d)!; e.flags = f; e.post(tap: .cghidEventTap); usleep(30000) } }
func text(_ s: String) { for d in [true, false] { let e = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: d)!; var u = Array(s.utf16); e.keyboardSetUnicodeString(stringLength: u.count, unicodeString: &u); e.post(tap: .cghidEventTap); usleep(30000) } }
print("trusted", AXIsProcessTrusted(), "autocorrect", NSSpellChecker.isAutomaticSpellingCorrectionEnabled, UserDefaults.standard.object(forKey: "NSAutomaticSpellingCorrectionEnabled") ?? "unset")
look("start")
key(49, .maskCommand); sleep(2); look("spotlight open")
text("s"); text("a"); text("f"); sleep(2); look("typed saf")
key(51); sleep(1); look("after one backspace")
text("f"); sleep(2); text("\u{202f}"); usleep(200000); look("after narrow space"); key(51); key(51); sleep(1); look("after two backspaces")
key(53); key(53); sleep(1); look("closed")
