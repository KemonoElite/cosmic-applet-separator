use std::{error::Error, fs};
use xdgen::{App, Context, FluentString};

/// Desktop ID and Fluent name key of every separator entry.
///
/// All entries launch the same binary, but the panel treats each ID as its own
/// applet, which is what lets several separators be placed at once (the same
/// approach as upstream's cosmic-panel-button). Keep in sync with `data/` and the
/// justfile's `applet-ids`.
const DESKTOP_ENTRIES: [(&str, &str); 6] = [
    (
        "com.kemonoelite.CosmicAppletSeparator",
        "cosmic-applet-separator",
    ),
    (
        "com.kemonoelite.CosmicAppletSeparator2",
        "cosmic-applet-separator-2",
    ),
    (
        "com.kemonoelite.CosmicAppletSeparator3",
        "cosmic-applet-separator-3",
    ),
    (
        "com.kemonoelite.CosmicAppletSeparator4",
        "cosmic-applet-separator-4",
    ),
    (
        "com.kemonoelite.CosmicAppletSeparator5",
        "cosmic-applet-separator-5",
    ),
    (
        "com.kemonoelite.CosmicAppletSeparator6",
        "cosmic-applet-separator-6",
    ),
];

/// Where the justfile's install recipe picks the expanded entries up from.
const OUTPUT_DIR: &str = "target/xdgen";

fn main() -> Result<(), Box<dyn Error>> {
    // Only the desktop templates and their translations feed this script, so editing
    // Rust sources does not need to regenerate the entries.
    println!("cargo::rerun-if-changed=data");
    println!("cargo::rerun-if-changed=i18n");

    let ctx = Context::new("i18n/", "desktop_entries")?;
    fs::create_dir_all(OUTPUT_DIR)?;

    for (id, name) in DESKTOP_ENTRIES {
        let contents = App::new(FluentString(name))
            .comment(FluentString("cosmic-applet-separator-comment"))
            .keywords(FluentString("cosmic-applet-separator-keywords"))
            .expand_desktop(format!("data/{id}.desktop"), &ctx)?;

        fs::write(format!("{OUTPUT_DIR}/{id}.desktop"), contents)?;
    }

    Ok(())
}
