// SPDX-License-Identifier: GPL-3.0-only

use cosmic::{
    Element, Task, app,
    applet::{
        Size,
        cosmic_panel_config::{CosmicPanelBackground, PanelAnchor, PanelSize},
    },
    cosmic_config::{Config, ConfigSet},
    iced::{
        self, Color, Point, Subscription, event, mouse,
        widget::rule::{self, horizontal as horizontal_rule, vertical as vertical_rule},
    },
    theme,
    widget::{container, mouse_area},
};

/// Thickness of the separator line, in logical pixels.
const LINE_THICKNESS: u16 = 1;

/// Opacity of the white line drawn on a dark dock.
const DARK_DOCK_ALPHA: f32 = 0.40;

/// Dock sizes a drag can switch between, smallest to largest.
const RESIZE_PRESETS: [PanelSize; 4] = [PanelSize::S, PanelSize::M, PanelSize::L, PanelSize::XL];

/// Drag distance, in logical pixels, that moves the dock one preset.
/// Steps are rounded, so dragging half of this already counts as one.
const PX_PER_STEP: f32 = 20.0;

/// cosmic-panel stores each panel's settings in `com.system76.CosmicPanel.<Dock|Panel|...>`.
const PANEL_CONFIG_NAME: &str = "com.system76.CosmicPanel";
const PANEL_CONFIG_VERSION: u64 = 1;

/// The separator applet: a thin line that resizes the dock when dragged.
pub struct Window {
    core: app::Core,
    /// Last pointer position seen over the applet's surface.
    cursor: Option<Point>,
    drag: Option<Drag>,
}

/// A press on the separator that has not been released yet.
struct Drag {
    /// Where the drag began. `None` until the first pointer position is known.
    origin: Option<Point>,
}

#[derive(Debug, Clone)]
pub enum Message {
    CursorMoved(Point),
    DragStarted,
    DragEnded,
}

impl Window {
    /// Moves the dock `steps` presets up (positive) or down (negative) by writing
    /// the panel's `size` setting, the same entry the Settings app edits.
    fn resize_dock(&self, steps: isize) {
        let Size::PanelSize(size) = &self.core.applet.size else {
            return;
        };

        let current = nearest_preset(size);
        let target = current
            .saturating_add_signed(steps)
            .min(RESIZE_PRESETS.len() - 1);
        if target == current {
            return;
        }

        let panel_type = self.core.applet.panel_type.to_string();
        let config_name = format!("{PANEL_CONFIG_NAME}.{panel_type}");
        let result = Config::new(&config_name, PANEL_CONFIG_VERSION)
            .and_then(|config| config.set("size", &RESIZE_PRESETS[target]));

        if let Err(err) = result {
            tracing::error!("Failed to set the size of {config_name}: {err:?}");
        }
    }
}

impl cosmic::Application for Window {
    type Message = Message;
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    const APP_ID: &'static str = "com.kemonoelite.CosmicAppletSeparator";

    fn init(core: app::Core, _flags: Self::Flags) -> (Self, app::Task<Message>) {
        let window = Self {
            core,
            cursor: None,
            drag: None,
        };
        (window, Task::none())
    }

    fn core(&self) -> &app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut app::Core {
        &mut self.core
    }

    fn style(&self) -> Option<iced::theme::Style> {
        Some(cosmic::applet::style())
    }

    fn subscription(&self) -> Subscription<Message> {
        // Listen window-wide rather than on the separator itself, so the drag keeps
        // tracking after the pointer leaves the thin line and the release is seen
        // wherever it happens.
        event::listen_with(|event, _status, _window| match event {
            iced::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                Some(Message::CursorMoved(position))
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                Some(Message::DragEnded)
            }
            _ => None,
        })
    }

    fn update(&mut self, message: Message) -> app::Task<Message> {
        match message {
            Message::CursorMoved(position) => {
                self.cursor = Some(position);
                if let Some(drag) = &mut self.drag {
                    drag.origin.get_or_insert(position);
                }
            }
            Message::DragStarted => {
                self.drag = Some(Drag {
                    origin: self.cursor,
                });
            }
            Message::DragEnded => {
                // Resize on release rather than live: a size change makes cosmic-panel
                // recreate the dock and restart every applet, which ends the drag.
                if let (
                    Some(Drag {
                        origin: Some(origin),
                    }),
                    Some(current),
                ) = (self.drag.take(), self.cursor)
                {
                    self.resize_dock(drag_steps(self.core.applet.anchor, origin, current));
                }
            }
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let applet = &self.core.applet;
        let divider = divider_class(dock_is_dark(&applet.background, self.core.system_is_dark()));

        // Same cell size libcosmic gives every applet, so the separator lines up with them.
        let (icon_width, icon_height) = applet.suggested_size(true);
        let (major_padding, minor_padding) = applet.suggested_padding(true);
        let inset = line_inset(&applet.size);
        let gap = (major_padding / 2).max(2);

        let (line, resize_cursor): (Element<'_, Message>, _) = if applet.is_horizontal() {
            let cell_height = f32::from(icon_height) + 2.0 * f32::from(minor_padding);
            let line = container(vertical_rule(LINE_THICKNESS).class(divider))
                .height(cell_height)
                .padding([inset, gap]);
            (line.into(), mouse::Interaction::ResizingVertically)
        } else {
            let cell_width = f32::from(icon_width) + 2.0 * f32::from(minor_padding);
            let line = container(horizontal_rule(LINE_THICKNESS).class(divider))
                .width(cell_width)
                .padding([gap, inset]);
            (line.into(), mouse::Interaction::ResizingHorizontally)
        };

        let content = mouse_area(line)
            .on_press(Message::DragStarted)
            .interaction(resize_cursor);

        applet.autosize_window(content).into()
    }
}

/// Line style that stays readable on both light and dark docks.
///
/// libcosmic's stock divider is the theme's text colour at 20% opacity, flattened onto
/// the theme background into one opaque colour. On a dark theme that is a dark grey
/// that vanishes on a dark dock, so dark docks get translucent white instead.
fn divider_class(dock_is_dark: bool) -> theme::Rule {
    theme::Rule::custom(move |theme| {
        let color = if dock_is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, DARK_DOCK_ALPHA)
        } else {
            theme.current_container().divider.into()
        };

        rule::Style {
            color,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }
    })
}

/// Whether the dock's own background is dark. This follows the panel's background
/// setting, which can differ from the system theme.
fn dock_is_dark(background: &CosmicPanelBackground, system_is_dark: bool) -> bool {
    match background {
        CosmicPanelBackground::Dark => true,
        CosmicPanelBackground::Light => false,
        CosmicPanelBackground::Color([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b < 0.5,
        CosmicPanelBackground::ThemeDefault => system_is_dark,
    }
}

/// Gap between the line's ends and the panel edge, matching the divider the upstream
/// app tray draws between pinned and running apps.
fn line_inset(size: &Size) -> u16 {
    let small_threshold = PanelSize::S.get_applet_icon_size_with_padding(false);
    match size {
        Size::PanelSize(size)
            if size.get_applet_icon_size_with_padding(false) > small_threshold =>
        {
            8
        }
        _ => 4,
    }
}

/// Index of the entry in [`RESIZE_PRESETS`] closest to `size`.
/// Sizes outside the presets, such as `XS` or a custom size, snap to the nearest one.
fn nearest_preset(size: &PanelSize) -> usize {
    let target = size.get_applet_icon_size_with_padding(false);
    (0..RESIZE_PRESETS.len())
        .min_by_key(|&index| {
            RESIZE_PRESETS[index]
                .get_applet_icon_size_with_padding(false)
                .abs_diff(target)
        })
        .unwrap_or_default()
}

/// Number of presets a drag from `origin` to `current` asks for. Positive grows the
/// dock: dragging toward the middle of the screen grows it, toward the edge shrinks it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "float-to-int `as` saturates, and drags never come near isize::MAX steps"
)]
fn drag_steps(anchor: PanelAnchor, origin: Point, current: Point) -> isize {
    let dx = current.x - origin.x;
    let dy = current.y - origin.y;

    let growth = match anchor {
        PanelAnchor::Bottom => -dy,
        PanelAnchor::Top => dy,
        PanelAnchor::Left => dx,
        PanelAnchor::Right => -dx,
    };

    (growth / PX_PER_STEP).round() as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_toward_screen_centre_on_bottom_dock_grows_it() {
        let steps = drag_steps(
            PanelAnchor::Bottom,
            Point::new(0.0, 100.0),
            Point::new(0.0, 60.0),
        );
        assert_eq!(steps, 2);
    }

    #[test]
    fn drag_toward_screen_edge_on_left_dock_shrinks_it() {
        let steps = drag_steps(
            PanelAnchor::Left,
            Point::new(50.0, 0.0),
            Point::new(30.0, 0.0),
        );
        assert_eq!(steps, -1);
    }

    #[test]
    fn drag_of_half_a_step_counts_as_one_step() {
        let steps = drag_steps(
            PanelAnchor::Top,
            Point::ORIGIN,
            Point::new(0.0, PX_PER_STEP / 2.0),
        );
        assert_eq!(steps, 1);
    }

    #[test]
    fn drag_along_the_dock_does_not_resize() {
        let steps = drag_steps(PanelAnchor::Bottom, Point::ORIGIN, Point::new(500.0, 0.0));
        assert_eq!(steps, 0);
    }

    #[test]
    fn nearest_preset_should_match_each_preset_exactly() {
        let indices: Vec<_> = RESIZE_PRESETS.iter().map(nearest_preset).collect();
        assert_eq!(indices, [0, 1, 2, 3]);
    }

    #[test]
    fn nearest_preset_should_snap_extra_small_to_small() {
        assert_eq!(nearest_preset(&PanelSize::XS), 0);
    }

    #[test]
    fn nearest_preset_should_snap_huge_custom_size_to_largest() {
        assert_eq!(
            nearest_preset(&PanelSize::Custom(500)),
            RESIZE_PRESETS.len() - 1
        );
    }

    #[test]
    fn dock_is_dark_should_follow_system_for_theme_default() {
        assert!(dock_is_dark(&CosmicPanelBackground::ThemeDefault, true));
    }

    #[test]
    fn dock_is_dark_should_treat_black_custom_colour_as_dark() {
        assert!(dock_is_dark(
            &CosmicPanelBackground::Color([0.0, 0.0, 0.0]),
            false
        ));
    }

    #[test]
    fn dock_is_dark_should_treat_white_custom_colour_as_light() {
        assert!(!dock_is_dark(
            &CosmicPanelBackground::Color([1.0, 1.0, 1.0]),
            true
        ));
    }

    #[test]
    fn line_inset_should_be_small_on_small_panels() {
        assert_eq!(line_inset(&Size::PanelSize(PanelSize::S)), 4);
    }

    #[test]
    fn line_inset_should_be_large_on_bigger_panels() {
        assert_eq!(line_inset(&Size::PanelSize(PanelSize::M)), 8);
    }
}
