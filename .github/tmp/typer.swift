import Cocoa
let a = CommandLine.arguments
let codes: [Character: CGKeyCode] = ["a":0,"s":1,"d":2,"f":3,"h":4,"g":5,"z":6,"x":7,"c":8,"v":9,"b":11,"q":12,"w":13,"e":14,"r":15,"y":16,"t":17,"o":31,"u":32,"i":34,"p":35,"l":37,"j":38,"k":40,"n":45,"m":46," ":49,"<":51,"!":53,"\n":36,">":124,"1":18,"2":19,"3":20,"4":21,"5":23,"6":22,"7":26,"8":28,"9":25]
func press(_ c: CGKeyCode, _ f: CGEventFlags, _ ms: UInt32) { for d in [true, false] { let e = CGEvent(keyboardEventSource: nil, virtualKey: c, keyDown: d)!; e.flags = f; e.post(tap: .cghidEventTap); usleep(min(20000, ms * 500)) }; usleep(ms * 1000) }
func shift(_ down: Bool) { let e = CGEvent(keyboardEventSource: nil, virtualKey: 56, keyDown: down)!; e.type = .flagsChanged; e.flags = down ? .maskShift : []; e.post(tap: .cghidEventTap); usleep(15000) }
switch a[1] {
case "home": press(123, .maskCommand, 200)
case "grave": press(50, .maskControl, 300)
case "arrow": press(124, [], 200)
case "cmd": press(codes[Character(a[2])]!, .maskCommand, 200)
case "spotlight": press(49, .maskCommand, 1500)
default: for c in a[2] { let l = Character(c.lowercased()); let up = l != c
  if up { shift(true) }; press(codes[l]!, up ? .maskShift : [], UInt32(a[3])!); if up { shift(false) } }
}
