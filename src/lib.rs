pub mod agent;
#[cfg(target_arch = "wasm32")]
mod browser;
pub mod graph;
pub mod model;
pub mod protocol;
pub mod revision;
pub mod simulation;
#[cfg(all(target_arch = "wasm32", feature = "gpui"))]
mod studio;
#[cfg(any(test, all(target_arch = "wasm32", feature = "gpui")))]
mod tabs;
#[cfg(all(target_arch = "wasm32", not(feature = "gpui")))]
mod web;
