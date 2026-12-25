//! Gõ thử ở dòng lệnh: go <mô hình>, mỗi dòng nhập là một chuỗi phím, < là xoá lùi, ^ là chạm
//! Shift.
use vilex_core::{engine::Engine, model::Model, typer::*};

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or("../model/ship.bin".into());
    let data = std::fs::read(&path).expect("không đọc được mô hình");
    let mut engine = Engine::new(Model::load(&data).expect("mô hình hỏng"));
    for line in std::io::stdin().lines().map_while(Result::ok) {
        println!("{}", simulate(&mut engine, Kind::Vilex, &line));
    }
}
