//! Gõ thử ở dòng lệnh: go <mô hình>, mỗi dòng nhập là một chuỗi phím, < là xoá lùi, ^ là chạm Shift.
use vilex_core::{engine::Engine, model::Model, typer::*};
fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or("../model/ship.bin".into());
    let mut e = Engine::new(
        Model::load(&std::fs::read(path).expect("không đọc được mô hình")).expect("mô hình hỏng"),
    );
    for l in std::io::stdin().lines().map_while(Result::ok) {
        println!("{}", simulate(&mut e, Kind::Vilex, &l));
    }
}
