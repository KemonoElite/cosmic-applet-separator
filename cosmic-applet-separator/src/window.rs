// SPDX-License-Identifier: GPL-3.0-only

use cosmic::{
    Element, Task, app,
    applet::{
        Size,
        cosmic_panel_config::{CosmicPanelBackground, PanelAnchor, PanelSize},
    },
    cosmic_config::{Config, ConfigSet},
    iced::{
        self, Color, Length, Point, Subscription, event, mouse,
        widget::{
            Rule,
            rule::{self, horizontal as horizontal_rule, vertical as vertical_rule},
        },
    },
    surface, theme,
    widget::{container, mouse_area},
};

/// Thickness of the separator line, in logical pixels.
const LINE_THICKNESS: u16 = 1;

/// Opacity of the white line drawn on a dark dock. Raise it for a brighter line.
const DARK_DOCK_ALPHA: f32 = 0.40;

/// Dock sizes a drag can switch between, smallest to largest.
const RESIZE_PRESETS: [PanelSize; 4] = [PanelSize::S, PanelSize::M, PanelSize::L, PanelSize::XL];

/// How far (in logical pixels) you have to drag to move one preset.
/// Dragging half of this registers as one step.
const PX_PER_STEP: f32 = 20.0;

/// cosmic-panel stores each panel's settings in `com.system76.CosmicPanel.<Dock|Panel|...>`.
const PANEL_CONFIG_NAME: &str = "com.system76.CosmicPanel";
const PANEL_CONFIG_VERSION: u64 = 1;

/// Line colour that stays readable on both light and dark docks.
///
/// libcosmic's stock divider is the theme's text colour at 20% opacity
/// composited onto the theme background into one opaque colour. On a dark
/// theme that gives a dark grey, which disappears into a dark dock. So on dark
/// docks we draw translucent white instead; on light docks we keep the
/// theme's own divider colour.
fn divider_class(dock_is_dark: bool) -> theme::Rule {
    theme::Rule::custom(move |active| {
        let color = if dock_is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, DARK_DOCK_ALPHA)
        } else {
            active.current_container().divider.into()
        };

        rule::Style {
            color,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }
    })
}

/// Vertical line for top/bottom docks.
fn vertical_line<'a>(dock_is_dark: bool) -> Rule<'a, cosmic::Theme> {
    vertical_rule(LINE_THICKNESS).class(divider_class(dock_is_dark))
}

/// Horizontal line for left/right docks.
fn horizontal_line<'a>(dock_is_dark: bool) -> Rule<'a, cosmic::Theme> {
    horizontal_rule(LINE_THICKNESS).class(divider_class(dock_is_dark))
}

/// A press-and-drag in progress on the separator. Positions are relative to
/// the applet's own surface.
struct Drag {
    origin: Option<Point>,
    current: Option<Point>,
}

pub struct Window {
    core: cosmic::app::Core,
    /// Last pointer position seen over the applet.
    cursor: Option<Point>,
    drag: Option<Drag>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Surface(surface::Action<Message>),
    CursorMoved(Point),
    DragStarted,
    DragEnded,
}

impl Window {
    /// Which preset the dock is at right now. `None` if the panel size isn't
    /// one we can change (hardcoded applet sizes).
    fn current_preset(&self) -> Option<usize> {
        let Size::PanelSize(size) = &self.core.applet.size else {
            return None;
        };

        Some(match size {
            PanelSize::XS | PanelSize::S => 0,
            PanelSize::M => 1,
            PanelSize::L => 2,
            PanelSize::XL => 3,
            // Custom size: use the closest preset.
            _ => {
                let current = size.get_applet_icon_size_with_padding(false);
                RESIZE_PRESETS
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, preset)| {
                        preset
                            .get_applet_icon_size_with_padding(false)
                            .abs_diff(current)
                    })
                    .map_or(1, |(index, _)| index)
            }
        })
    }

    /// Number of presets a finished drag asks for: positive = bigger dock.
    /// Dragging toward the middle of the screen grows the dock, away from the
    /// screen edge shrinks it.
    fn steps_for(&self, origin: Point, current: Point) -> i32 {
        let dx = current.x - origin.x;
        let dy = current.y - origin.y;

        let growth = match self.core.applet.anchor {
            PanelAnchor::Bottom => -dy,
            PanelAnchor::Top => dy,
            PanelAnchor::Left => dx,
            PanelAnchor::Right => -dx,
        };

        (growth / PX_PER_STEP).round() as i32
    }

    /// Move the dock `steps` presets up (positive) or down (negative) by
    /// writing the panel's `size` setting, the same file the Settings app uses.
    fn resize_dock(&self, steps: i32) {
        let Some(index) = self.current_preset() else {
            return;
        };

        let last = RESIZE_PRESETS.len() - 1;
        let target = (index as i32 + steps).clamp(0, last as i32) as usize;
        if target == index {
            return;
        }

        let name = format!(
            "{PANEL_CONFIG_NAME}.{}",
            self.core.applet.panel_type.to_string()
        );
        let result = Config::new(&name, PANEL_CONFIG_VERSION)
            .and_then(|config| config.set("size", RESIZE_PRESETS[target].clone()));

        if let Err(why) = result {
            tracing::error!("Failed to set the size of {name}: {why:?}");
        }
    }
}

impl cosmic::Application for Window {
    type Message = Message;
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    const APP_ID: &'static str = "com.kemonoelite.CosmicAppletSeparator";

    fn init(core: cosmic::app::Core, _flags: Self::Flags) -> (Self, app::Task<Message>) {
        (
            Self {
                core,
                cursor: None,
                drag: None,
            },
            Task::none(),
        )
    }

    fn core(&self) -> &cosmic::app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::app::Core {
        &mut self.core
    }

    fn style(&self) -> Option<iced::theme::Style> {
        Some(cosmic::applet::style())
    }

    fn subscription(&self) -> Subscription<Message> {
        // Window-wide events, so the drag keeps tracking when the pointer
        // leaves the (thin) separator, and the release is seen wherever it
        // happens.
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
            Message::Surface(a) => return cosmic::task::message(cosmic::Action::Surface(a)),
            Message::CursorMoved(position) => {
                self.cursor = Some(position);
                if let Some(drag) = &mut self.drag {
                    drag.origin.get_or_insert(position);
                    drag.current = Some(position);
                }
            }
            Message::DragStarted => {
                self.drag = Some(Drag {
                    origin: self.cursor,
                    current: self.cursor,
                });
            }
            Message::DragEnded => {
                // The size is applied on release, not live: when the size
                // changes cosmic-panel recreates the dock and restarts every
                // applet, so a drag can't continue past the first change.
                if let Some(Drag {
                    origin: Some(origin),
                    current: Some(current),
                }) = self.drag.take()
                {
                    let steps = self.steps_for(origin, current);
                    if steps != 0 {
                        self.resize_dock(steps);
                    }
                }
            }
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let applet = &self.core.applet;
        let is_horizontal = applet.is_horizontal();

        // Is the dock itself dark? This follows the panel's own background
        // setting, which can differ from the system theme.
        let dock_is_dark = match &applet.background {
            CosmicPanelBackground::Dark => true,
            CosmicPanelBackground::Light => false,
            // Custom colour: judge by perceived brightness.
            CosmicPanelBackground::Color([r, g, b]) => {
                0.2126 * *r + 0.7152 * *g + 0.0722 * *b < 0.5
            }
            // "Match desktop" (and anything else) follows the system theme.
            _ => self.core.system_is_dark(),
        };

        // Same window-size math libcosmic uses for every applet, so the
        // separator is exactly as thick as a regular applet cell.
        let (icon_w, icon_h) = applet.suggested_size(true);
        let (major_padding, minor_padding) = applet.suggested_padding(true);

        // Distance between the line's ends and the panel edge. Same rule the
        // upstream app tray uses for its own pinned/running divider.
        let inset: u16 = match applet.size {
            Size::Hardcoded(_) => 4,
            Size::PanelSize(ref s) => {
                let size = s.get_applet_icon_size_with_padding(false);
                let small_size_threshold = PanelSize::S.get_applet_icon_size_with_padding(false);

                if size <= small_size_threshold { 4 } else { 8 }
            }
        };

        // Breathing room on both sides of the line, along the panel's main axis.
        let gap: u16 = (major_padding / 2).max(2);

        let content: Element<'_, Message> = if is_horizontal {
            // Top/bottom panel: vertical line.
            let cell_height = f32::from(icon_h) + 2.0 * f32::from(minor_padding);
            container(vertical_line(dock_is_dark))
                .height(Length::Fixed(cell_height))
                .padding([inset, gap])
                .into()
        } else {
            // Left/right panel: horizontal line.
            let cell_width = f32::from(icon_w) + 2.0 * f32::from(minor_padding);
            container(horizontal_line(dock_is_dark))
                .width(Length::Fixed(cell_width))
                .padding([gap, inset])
                .into()
        };

        // Dragging the separator resizes the dock; show the resize cursor.
        let resize_cursor = if is_horizontal {
            mouse::Interaction::ResizingVertically
        } else {
            mouse::Interaction::ResizingHorizontally
        };
        let content = mouse_area(content)
            .on_press(Message::DragStarted)
            .interaction(resize_cursor);

        self.core.applet.autosize_window(content).into()
    }
}
