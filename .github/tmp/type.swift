// keys <keys> <ms> | text | secure <s> | chord : small helpers for the try-out
import Cocoa
import Carbon
let a = CommandLine.arguments
let codes: [Character: CGKeyCode] = ["a":0,"s":1,"d":2,"f":3,"h":4,"g":5,"z":6,"x":7,"c":8,"v":9,"b":11,"q":12,"w":13,"e":14,"r":15,"y":16,"t":17,"o":31,"u":32,"i":34,"p":35,"l":37,"j":38,"k":40,"n":45,"m":46," ":49,"<":123,"!":53,"\n":36]
func press(_ c: CGKeyCode, _ f: CGEventFlags, _ ms: UInt32) { for d in [true, false] { let e = CGEvent(keyboardEventSource: nil, virtualKey: c, keyDown: d)!; e.flags = f; e.post(tap: .cghidEventTap); usleep(20000) }; usleep(ms * 1000) }
switch a[1] {
case "secure": print("secure", EnableSecureEventInput()); fflush(stdout); NSApplication.shared.setActivationPolicy(.accessory); RunLoop.current.run(until: Date().addingTimeInterval(Double(a[2])!))
case "spotlight": press(49, .maskCommand, 1500)
case "keys": for c in a[2] { press(codes[c]!, [], UInt32(a[3])!) }
default:
  var v: CFTypeRef?, val: CFTypeRef?
  for _ in 0..<5 where v == nil { AXUIElementCopyAttributeValue(AXUIElementCreateSystemWide(), kAXFocusedUIElementAttribute as CFString, &v); usleep(100000) }
  if let v { AXUIElementCopyAttributeValue(v as! AXUIElement, "AXValue" as CFString, &val) }
  print("[\(val ?? "nil" as CFString)]", ((val as? String) ?? "").unicodeScalars.map { String($0.value, radix: 16) }.joined(separator: " "))
}
