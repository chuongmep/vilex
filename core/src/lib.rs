//! Vilex: the core for typing Vietnamese without choosing a method.
//! Every mark the user typed is a fact. The machine only guesses what is missing, from context.
//!
//! Dependency order, from the bottom up: syl, model, engine, sim, typer, api.
pub mod api;
pub mod engine;
pub mod model;
pub mod sim;
pub mod syl;
pub mod typer;
