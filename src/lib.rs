pub mod agent;
#[cfg(target_arch = "wasm32")]
mod browser;
pub mod graph;
pub mod model;
#[cfg(not(feature = "desktop"))]
pub mod protocol;
#[cfg(feature = "desktop")]
pub use bl_studio_server::protocol;
#[cfg(feature = "desktop")]
mod native;
#[cfg(feature = "desktop")]
pub use studio::start_desktop;
pub mod revision;
pub mod simulation;
#[cfg(any(feature = "desktop", all(target_arch = "wasm32", feature = "gpui")))]
mod studio;
#[cfg(any(
    test,
    feature = "desktop",
    all(target_arch = "wasm32", feature = "gpui")
))]
mod tabs;
#[cfg(all(target_arch = "wasm32", not(feature = "gpui")))]
mod web;
