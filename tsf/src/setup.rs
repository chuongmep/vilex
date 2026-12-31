//! regsvr32 puts the service on the machine, this turns it on for the session
fn main() {
    #[cfg(windows)]
    match unsafe { vilex_tsf::activate() } {
        Ok(()) => println!("on"),
        Err(e) => {
            println!("not on: {e}");
            std::process::exit(1)
        }
    }
}
