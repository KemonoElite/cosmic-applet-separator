// SPDX-License-Identifier: GPL-3.0-only

//! A COSMIC panel and dock applet that draws a divider between groups of applets.
//!
//! Dragging the divider toward the middle of the screen grows the dock; dragging it
//! toward the screen edge shrinks it.

mod window;

/// Runs the applet until the panel shuts it down.
///
/// # Errors
///
/// Returns an error if the applet's window or event loop cannot be created.
pub fn run() -> cosmic::iced::Result {
    cosmic::applet::run::<window::Window>(())
}
