#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![warn(unused_imports)]

//! "Notes", a quiet blog index drawn with macroquad. It looks like a sheet of
//! paper on a desk, and entries turn over like pages in a book.
//!
//! Runs natively and as WebAssembly (see `index.html`).

mod app;
mod book;
mod browser;
mod model;
mod scene;
mod ui;
mod util;

use macroquad::prelude::*;

use crate::app::Notes;

/// Optional serif font. Without it, macroquad's built-in ASCII font is used.
const FONT_PATH: &str = "fonts/serif.ttf";

fn window_conf() -> Conf {
    Conf {
        window_title: "Notes — a quiet blog".to_owned(),
        window_width: 960,
        window_height: 820,
        high_dpi: true,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let font = load_ttf_font(FONT_PATH).await.ok();
    let mut notes = Notes::new(font);
    loop {
        notes.frame();
        next_frame().await;
    }
}
