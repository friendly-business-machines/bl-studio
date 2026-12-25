pub fn icon(key: &str) -> String {
    let path = match key {
        "files" => "M14 3H8v14h12V9z M14 3v6h6 M5 7H3v14h12v-1",
        "file" => "M13 2H5v20h14V8z M13 2v6h6",
        "new" => "M13 2H5v20h14V8z M13 2v6h6 M9 14h6m-3-3v6",
        "folder" => "M2 6q0-2 2-2h5l3 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2z",
        "open" => "M3 18V6q0-2 2-2h5l3 3h6q2 0 2 2 M3 19l3-8h17l-3 8z",
        "search" => "M18 10a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0 M16 16l5 5",
        "diagram" => "M3 4h7v6H3zM14 14h7v6h-7zM6 10v5q0 2 2 2h6M10 7h6q2 0 2 2v5",
        "boxes" => "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
        "help" => "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M9 9a3 3 0 1 1 4 3q-1 .5-1 2 M12 17v.3",
        "settings" => {
            "M9 4 10 2h4l1 2 2 1 2.5-.4 2 3.5L20 10v4l1.5 1.9-2 3.5L17 19l-2 1-1 2h-4l-1-2-2-1-2.5.4-2-3.5L4 14v-4L2.5 8.1l2-3.5L7 5z M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0"
        }
        "left" => "M3 4h18v16H3z M9 4v16",
        "right" => "M3 4h18v16H3z M15 4v16",
        "bottom" => "M3 4h18v16H3z M3 14h18",
        "down" => "m6 9 6 6 6-6",
        "up" => "m6 15 6-6 6 6",
        "next" => "m9 6 6 6-6 6",
        "close" => "m6 6 12 12M6 18 18 6",
        "check" => "m4 12 5 5 11-11",
        "valid" => "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M7 12l3.5 3.5 6.5-7",
        "error" => "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M9 9l6 6m0-6-6 6",
        "warn" => "m12 3 10 17H2zM12 9v4m0 3v.2",
        "save" => "M4 3h13l4 4v14H3V3z M8 3v6h8V3 M7 21v-8h10v8",
        "download" => "M12 3v12m-5-5 5 5 5-5M3 16v5h18v-5",
        "play" => "M6 4v16l14-8z",
        "code" => "m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16",
        "toml" => "M5 5v14M12 5v14M19 5v14M2 9h6m1 6h6m1-7h6",
        "pointer" => "m4 3 5 17 3-7 8-3z",
        "hand" => {
            "M7 12V5a1.65 1.65 0 0 1 3.3 0v6-7.5a1.65 1.65 0 0 1 3.3 0V11 5a1.65 1.65 0 0 1 3.3 0v7-4a1.65 1.65 0 0 1 3.3 0v6a8 8 0 0 1-15 4l-3-5a1.8 1.8 0 0 1 3-2l2 3z"
        }
        "undo" => "M3 5v6h6M3 11q5-6 11-4t6 11",
        "redo" => "M21 5v6h-6m6 0q-5-6-11-4T4 18",
        "plus" => "M5 12h14M12 5v14",
        "minus" => "M5 12h14",
        "fit" => "M3 9V4h5m8 0h5v5M3 15v5h5m8 0h5v-5",
        "expand" => "M8 4H4v4m12-4h4v4M4 16v4h4m12-4v4h-4M4 4l5 5m6 6 5 5",
        "collapse" => "M4 9h5V4m6 16v-5h5M4 9 9 4m6 16 5-5",
        "table" => "M3 4h18v16H3z M3 9h18M3 14h18M10 9v11",
        "person" => "M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21v-2q0-5 8-5t8 5v2z",
        "start" => "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0",
        "end" => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M18 12a6 6 0 1 1-12 0 6 6 0 1 1 12 0",
        "gateway" => "m12 2 10 10-10 10L2 12zM10 10l4 4m0-4-4 4",
        "link" => "M3 18h4v4H3z M17 2h4v4h-4z M5 18v-4q0-2 2-2h10q2 0 2-2V6",
        "layout" => "M2 9h6v6H2z M16 3h6v6h-6z M16 15h6v6h-6z M8 12h4m4-6h-4v12h4",
        "trash" => "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7",
        "in" => "M3 12h12m-5-5 5 5-5 5M16 4h5v16h-5",
        "out" => "M7 4H3v16h4M8 12h13m-5-5 5 5-5 5",
        "dots" => "M5 12h.4m6.6 0h.4m6.6 0h.4",
        "branch" => {
            "M6 3v12m3 3a3 3 0 1 1-6 0 3 3 0 1 1 6 0M21 6a3 3 0 1 1-6 0 3 3 0 1 1 6 0M18 9q0 6-9 8"
        }
        "clock" => "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 6v6l4 2",
        _ => "M9 4H6v6l-3 2 3 2v6h3M15 4h3v6l3 2-3 2v6h-3",
    };
    format!(
        r#"<svg width="24" height="24" class="icon i-{key}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="{path}"/></svg>"#
    )
}
pub fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "start_event" => "start",
        "end_event" | "cancel_event" | "error_event" | "terminate_event" => "end",
        "input_request" => "person",
        "decision_task" => "table",
        "pause_for" | "pause_until" => "clock",
        s if s.ends_with("_split") || s.ends_with("_join") => "gateway",
        _ => "diagram",
    }
}
