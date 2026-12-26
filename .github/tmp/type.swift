// type <keys> : types with real key codes, then prints what the focused box holds. secure <s> : holds secure input
import Cocoa
import Carbon
let a = CommandLine.arguments
if a[1] == "secure" { print("secure", EnableSecureEventInput()); fflush(stdout); sleep(UInt32(a[2])!); exit(0) }
let codes: [Character: CGKeyCode] = ["a":0,"s":1,"d":2,"f":3,"h":4,"g":5,"z":6,"x":7,"c":8,"v":9,"b":11,"q":12,"w":13,"e":14,"r":15,"y":16,"t":17,"o":31,"u":32,"i":34,"p":35,"l":37,"j":38,"k":40,"n":45,"m":46," ":49]
for c in a[2] { for d in [true, false] { CGEvent(keyboardEventSource: nil, virtualKey: codes[c]!, keyDown: d)!.post(tap: .cghidEventTap); usleep(30000) } }
sleep(1)
var v: CFTypeRef?
AXUIElementCopyAttributeValue(AXUIElementCreateSystemWide(), kAXFocusedUIElementAttribute as CFString, &v)
var val: CFTypeRef?; if let v { AXUIElementCopyAttributeValue(v as! AXUIElement, "AXValue" as CFString, &val) }
print(a[2], "=>", val ?? "nil")
