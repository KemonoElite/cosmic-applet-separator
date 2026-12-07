// SPDX-License-Identifier: GPL-3.0-only

fn main() -> cosmic::iced::Result {
    // Also bridges `log` records into `tracing`, via tracing-subscriber's default
    // `tracing-log` feature.
    tracing_subscriber::fmt::init();

    tracing::info!(
        "Starting separator applet version {}",
        env!("CARGO_PKG_VERSION")
    );

    cosmic_applet_separator::run()
}
