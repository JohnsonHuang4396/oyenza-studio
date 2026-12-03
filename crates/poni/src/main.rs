//! Poni — a living notch (Dynamic Island) for macOS.
//!
//! The Mac app lives in `src/mac/`: its window, renderer (Core Graphics +
//! Core Text), main loop and menu bar item, around the shared state, pages and
//! activities.
//!
//! Architecture (see ARCHITECTURE.md):
//! - One UI thread owns the floating island panel, the Core Graphics renderer
//!   and [`state::AppState`]. Rendering only happens while something moves.
//! - Services (media, lyrics, audio, power, …) run on their own threads or
//!   callbacks and talk to the UI thread through [`events::EventSink`].
//! - Pages draw with an immediate-mode [`ui::Ui`] and request side effects by
//!   pushing [`commands::Command`]s, which the app executes after each frame.
#![allow(dead_code)]

#[macro_use]
mod plog;
mod activities;
mod commands;
mod icons;
mod island;
mod last_call;
mod oyen;
mod pages;
mod pill;
mod png;
#[path = "mac/settings_host.rs"]
mod settings_host;
mod settings_window;
mod state;
mod ui;
mod updates;
mod version;

// The Mac app's platform modules.
#[path = "mac/app.rs"]
mod app;
#[path = "mac/clock.rs"]
mod clock;
#[path = "mac/dragdrop.rs"]
mod dragdrop;
#[path = "mac/events.rs"]
mod events;
#[path = "mac/gfx.rs"]
mod gfx;
#[path = "mac/glass.rs"]
mod glass;
#[path = "mac/menubar.rs"]
mod menubar;
#[path = "mac/notch.rs"]
mod notch;
#[path = "mac/paths.rs"]
mod paths;
#[path = "mac/render.rs"]
mod render;
#[path = "mac/services.rs"]
mod services;
#[path = "mac/window.rs"]
mod window;

fn main() {
    std::process::exit(app::main_entry());
}
