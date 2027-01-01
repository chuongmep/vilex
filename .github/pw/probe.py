p='desktop/src/app/mod.rs'; s=open(p,encoding='utf8').read()
a="pub fn take_up(&mut self, around: Option<(&str, &str)>) {"
assert a in s
s=s.replace(a,a+"""
        {
            use std::io::Write;
            let file = std::env::temp_dir().join("probe.txt");
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
                let _ = writeln!(f, "PROBE {around:?} doubt {:?} at {}", self.doubt.as_ref().map(|d| (&d.before, &d.after, &d.typed)), self.waited_probe());
            }
        }""",1).replace("self.waited_probe()","self.now()")
open(p,'w',encoding='utf8',newline='').write(s)
