//! Which apps show the screen of another computer.
//!
//! They pass on keys, not text. The text that Vilex types has no key of its own, so ế arrives as the letter a. If the
//! other computer runs Vilex too, it also reads the backspaces and letters of each fix as typing and fixes them again.
//! So Vilex stays off in these apps unless the user turns it on there, and the other computer adds the marks.

/// Start of the app identifier on macOS, in small letters
const MACOS_PREFIXES: &[&str] = &[
    "com.microsoft.rdc.",
    "com.carriez.rustdesk",
    "com.philandro.anydesk",
    "com.teamviewer.",
    "com.p5sys.jump.",
    "com.lemonmojo.royaltsx.",
    "com.devolutions.remotedesktopmanager",
    "com.realvnc.",
    "com.tigervnc.",
    "com.apple.screensharing",
    "com.apple.remotedesktop",
    "tv.parsec.www",
    "com.moonlight-stream.",
    "com.nomachine.",
    "com.splashtop.stb.",
    "com.oray.remote",
    "com.citrix.receiver.icaviewer",
    "com.omnissa.horizon.client.",
    "com.vmware.horizon",
    "com.amazon.workspaces",
    // virtual machines
    "com.parallels.desktop.console",
    "com.vmware.fusion",
    "com.utmapp.utm",
    "org.virtualbox.app.virtualboxvm",
];

/// Executable name on Windows
const WINDOWS_PROGRAMS: &[&str] = &[
    "mstsc.exe",
    "msrdc.exe",
    "rustdesk.exe",
    "anydesk.exe",
    "teamviewer.exe",
    "ultraviewer_desktop.exe",
    "vncviewer.exe",
    "tvnviewer.exe",
    "parsecd.exe",
    "moonlight.exe",
    "nxplayer.exe",
    "strwinclt.exe",
    "todesk.exe",
    "cdviewer.exe",
    "wfica32.exe",
    // virtual machines
    "vmconnect.exe",
    "vmware.exe",
    "vmplayer.exe",
    "virtualboxvm.exe",
];

/// id: executable name on Windows, app identifier on macOS
pub fn is_remote(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    if cfg!(target_os = "macos") {
        MACOS_PREFIXES.iter().any(|prefix| id.starts_with(prefix))
    } else {
        WINDOWS_PROGRAMS.contains(&id.as_str())
    }
}
