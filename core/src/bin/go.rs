//! Try typing on the command line: go <model>, each line is a key sequence, < is backspace, ^ is a tap
//! Shift.
use vilex_core::{engine::Engine, model::Model, typer::*};

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or("../model/ship.bin".into());
    let data = std::fs::read(&path).expect("could not read the model");
    let mut engine = Engine::new(Model::load(&data).expect("broken model"));
    for line in std::io::stdin().lines().map_while(Result::ok) {
        println!("{}", simulate(&mut engine, Kind::Vilex, &line));
    }
}
