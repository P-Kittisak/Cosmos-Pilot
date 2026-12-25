//! ไอคอนเส้นขนาด 24 จุด

use leptos::prelude::*;

#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    let d = match name {
        "scan" => "M4 8V4h4M16 4h4v4M20 16v4h-4M8 20H4v-4M4 12h16",
        "go" => "M12 3v18M12 3l6 6M12 3 6 9",
        "end" => "M6 6l12 12M18 6 6 18",
        "cruise" => "M3 6l7 6-7 6M12 6l7 6-7 6",
        "assist" => "M12 3v4M12 17v4M3 12h4M17 12h4M12 8.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7",
        "stop" => "M6 6h12v12H6z",
        "view" => "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6",
        "map" => "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2zM9 4v14M15 6v14",
        "log" => "M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM9 9h6M9 13h6",
        "ship" => "M12 2.5l2.2 8 7.3 6v2.5l-7-2-1 4h-3l-1-4-7 2v-2.5l7.3-6z",
        "options" => "M4 7h10M18 7h2M4 17h2M10 17h10M16 5v4M8 15v4",
        "help" => "M9 9a3 3 0 1 1 4 2.8c-.8.4-1 1-1 2.2M12 17.5v.5M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18",
        "boost" => "M12 3l-6 9h4v9l8-12h-5l2-6z",
        "menu" => "M4 7h16M4 12h16M4 17h16",
        "full" => "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5",
        "lock" => "M7 11V8a5 5 0 0 1 10 0v3M5 11h14v9H5z",
        "check" => "M5 12.5l4.5 4.5L19 7.5",
        "play" => "M7 4.5v15l12-7.5z",
        "sound" => "M4 9.5v5h4l5 4v-13l-5 4zM16.5 9a4 4 0 0 1 0 6M19 6.5a8 8 0 0 1 0 11",
        "back" => "M15 5l-7 7 7 7",
        _ => "",
    };
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d=d />
        </svg>
    }
}
