//! Vilex: lõi gõ tiếng Việt không cần chọn kiểu gõ.
//! Mỗi dấu người dùng đã gõ là sự thật. Máy chỉ đoán phần còn thiếu, theo ngữ cảnh.
//!
//! Thứ tự phụ thuộc, từ dưới lên: syl, model, engine, sim, typer, api.
pub mod api;
pub mod engine;
pub mod model;
pub mod sim;
pub mod syl;
pub mod typer;
