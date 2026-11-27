# Separator

A divider applet for the [COSMIC](https://github.com/pop-os/cosmic-epoch) dock and panel.

<p align="center">
    <img src="cosmic-applet-separator/data/icons/scalable/apps/com.kemonoelite.CosmicAppletSeparator.svg" alt="Separator icon" width="96">
</p>

<!-- Add a screenshot of the dock with separators here, for example:
<img src="screenshots/separator-dock.png" alt="Separator dividing groups of applets in the COSMIC dock" width="600">
-->

Separator draws a thin macOS-style line between groups of items in your dock or panel. You can use it, for example, to split the app tray from the workspaces and minimized-windows applets. Drag a separator to make the whole dock bigger or smaller.

## Features

- **Up to six separators.** The applet list has six entries, "Separator" and "Separator 2" through "Separator 6", so you can split the dock into as many as seven groups.
- **Follows the panel's direction.** It draws a vertical line on top and bottom panels and a horizontal line on left and right panels.
- **Stays visible on any dock colour.** On a dark dock the line is translucent white. On a light dock it uses the theme's own divider colour. The choice follows the dock's own background setting (dark, light, a custom colour, or "match desktop"), so it works even when the dock and the system theme differ.
- **Sized like the rest of the dock.** The separator uses the same cell size and padding as a regular applet. Its line ends are inset the same way as the divider COSMIC's own app tray draws between pinned and running apps.
- **Drag to resize the dock.** Click and drag a separator to step the dock between the S, M, L and XL sizes.

## Usage

### Adding a separator

1. Open **COSMIC Settings**.
2. Go to **Desktop → Dock** (or **Panel**) **→ Configure dock applets**.
3. Add **Separator** and drag it to where the divider should go.
4. For more dividers, add **Separator 2**, **Separator 3**, and so on.

COSMIC lets you add each applet only once. That's why Separator comes as six entries that all run the same program.

### Resizing the dock

Drag any separator toward the middle of the screen to make the dock bigger, or toward the screen edge to make it smaller. Over a separator, the cursor changes to a resize arrow.

- Each size step takes about **20 px** of drag, and a little over half a step (10 px) counts as one.
- The new size is applied **when you let go**. Separator writes the same `size` setting that COSMIC Settings changes, in `~/.config/cosmic/com.system76.CosmicPanel.<Dock|Panel>/v1/`.
- COSMIC restarts the dock and its applets whenever that setting changes, so the dock briefly reloads after you release. This is normal.
- If the dock is at a custom size, Separator starts from the nearest preset. If a panel's applet sizes are hard-coded, dragging does nothing.

## Installation

### NixOS (flake)

Add the flake as an input:

```nix
inputs.cosmic-applet-separator.url = "github:KemonoElite/cosmic-applet-separator";
```

Then install the package system-wide:

```nix
environment.systemPackages = [
  inputs.cosmic-applet-separator.packages.${pkgs.stdenv.hostPlatform.system}.default
];
```

or with home-manager:

```nix
home.packages = [
  inputs.cosmic-applet-separator.packages.${pkgs.stdenv.hostPlatform.system}.default
];
```

You can also use the overlay, which adds `pkgs.cosmic-applet-separator`:

```nix
nixpkgs.overlays = [ inputs.cosmic-applet-separator.overlays.default ];
```

To try it without installing:

```sh
nix build   # ./result/bin/cosmic-applet-separator
nix run
```

The package installs its `.desktop` files to `share/applications`, which is where the COSMIC panel looks for applets.

### From source

Requires Rust (the version is pinned in `rust-toolchain.toml`), [just](https://github.com/casey/just), and the `pkg-config`, `libxkbcommon-dev`, `wayland-protocols` and `libwayland-dev` system packages.

- Install:
  ```sh
  just build-release
  sudo just install
  ```
- Uninstall:
  ```sh
  sudo rm /usr/bin/cosmic-applet-separator \
          /usr/share/applications/com.kemonoelite.CosmicAppletSeparator*.desktop \
          /usr/share/icons/hicolor/scalable/apps/com.kemonoelite.CosmicAppletSeparator*.svg \
          /usr/share/metainfo/com.kemonoelite.CosmicAppletSeparator.metainfo.xml
  ```

`just install` puts the binary, the six desktop entries, the icons and the metainfo under `/usr`.

## Configuration

Separator has no settings page. Its look and drag behaviour come from constants at the top of `cosmic-applet-separator/src/window.rs`:

| Constant | Default | What it controls |
|---|---|---|
| `LINE_THICKNESS` | `1` | Line thickness in logical pixels |
| `DARK_DOCK_ALPHA` | `0.40` | Opacity of the white line on a dark dock (raise it for a brighter line) |
| `RESIZE_PRESETS` | `S, M, L, XL` | Dock sizes a drag can switch between |
| `PX_PER_STEP` | `20.0` | Drag distance, in logical pixels, per size step |

Rebuild and reinstall after changing them.

## Troubleshooting

### Separator doesn't appear in the applet list

- Check that the desktop entries are installed. Look for `com.kemonoelite.CosmicAppletSeparator*.desktop` in `/usr/share/applications`, or in your Nix profile's `share/applications`.
- Log out and back in so COSMIC rescans the installed applets.
- On NixOS, run `nixos-rebuild switch` (or `home-manager switch`) after adding the input.

### The line is hard to see

Raise `DARK_DOCK_ALPHA` for a dark dock, or `LINE_THICKNESS` for a thicker line, then rebuild.

### The dock reloads after a drag

This is expected. COSMIC rebuilds the dock whenever its size changes, which is also why the size is applied when you let go rather than while you drag.

## Localization

Separator itself shows no text, but its names and description appear in COSMIC Settings. To translate them:

1. Copy `i18n/en/desktop_entries.ftl` into a new locale directory, for example `i18n/de/desktop_entries.ftl`.
2. Translate the text to the right of each `=`. Leave the keys unchanged.
3. Do the same for `cosmic-applet-separator/i18n/en/cosmic_applet_separator.ftl`.
4. Open a pull request.

## Development

```sh
nix develop               # shell with cargo, clippy, rustfmt, rust-analyzer and just
just build-debug          # or: cargo build
cargo run                 # run the applet directly for testing
cargo clippy -- -W clippy::pedantic
```

Flakes only see files that git tracks. Run `git add` on any new or changed file before `nix build`.

The project is laid out like [pop-os/cosmic-applets](https://github.com/pop-os/cosmic-applets): a Cargo workspace with the applet in `cosmic-applet-separator/`, desktop entries generated from Fluent strings in `build.rs`, and a `justfile` install target. `Cargo.lock` started as upstream's, to keep libcosmic pinned to the same revision. Run `cargo update --workspace` once to trim it to this project, then commit the result.

## Packaging

Stage the install with `rootdir` and set the runtime path with `prefix`:

```sh
just build-release
just rootdir="$pkgdir" prefix=/usr install
```

App ID: `com.kemonoelite.CosmicAppletSeparator` (the extra entries add the suffixes `2` to `6`).

## License

[GPL-3.0-only](LICENSE)

## Acknowledgments

- [System76](https://system76.com/) / [libcosmic](https://github.com/pop-os/libcosmic): the COSMIC desktop and UI toolkit
- [pop-os/cosmic-applets](https://github.com/pop-os/cosmic-applets): project layout and the app tray divider style
