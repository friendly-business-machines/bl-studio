//! Only release assets are embedded. Never expose the entire build directory.
use axum::{Router, http::header, routing::get};

pub fn mount(app: Router) -> Router {
    macro_rules! asset {
        ($name:literal, $mime:literal) => {
            get(async || {
                (
                    [
                        (header::CONTENT_TYPE, $mime),
                        (header::CACHE_CONTROL, "no-cache"),
                    ],
                    include_bytes!(concat!("../../dist/", $name)).as_slice(),
                )
            })
        };
    }
    app.route("/", asset!("index.html", "text/html; charset=utf-8"))
        .route(
            "/index.html",
            asset!("index.html", "text/html; charset=utf-8"),
        )
        .route("/studio.js", asset!("studio.js", "text/javascript"))
        .route(
            "/studio_bg.wasm",
            asset!("studio_bg.wasm", "application/wasm"),
        )
        .route("/mark.svg", asset!("mark.svg", "image/svg+xml"))
        .route("/OFL.txt", asset!("OFL.txt", "text/plain"))
        .route("/LICENSE-LUCIDE", asset!("LICENSE-LUCIDE", "text/plain"))
}
