//! The quick launcher's window: where it stands, when it shows and when it goes. What it shows is
//! `artcraft_launcher_ui_egui::blitz`.
//!
//! The window is made once, hidden, and then only shown and hidden, so it is there at once.

use std::time::{Duration, Instant};

use artcraft_launcher_ui_egui::blitz::viewport_id;
use artcraft_launcher_ui_egui::{Blitz, LauncherUi};
use egui::{Vec2, ViewportBuilder, ViewportCommand, pos2};

/// Never seen, the window has no title bar. macOS finds the window by it.
pub const TITLE: &str = "Koja Office";

/// Kept free around the window, in points.
const MARGIN: f64 = 8.0;

/// A click on the tray icon takes the focus from the window, which closes it before the click
/// arrives. Closed that recently, the same click doesn't open it again.
const SAME_CLICK: Duration = Duration::from_millis(300);

/// A rectangle on the desktop, in physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub area: Area,
    pub scale: f64,
}

/// A click on the tray icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Click {
    /// The icon, where the system says.
    pub icon: Option<Area>,
    pub pressed: Instant,
}

/// Where a window of `size` points goes, next to the tray icon and within the screen: its place
/// in physical pixels, its height in points, and the screen.
fn place(size: Vec2, icon: Option<Area>, screens: &[Screen]) -> Option<(f64, f64, f64, Screen)> {
    let middle = |a: Area| (a.x + a.w / 2.0, a.y + a.h / 2.0);
    let holds = |a: Area, (x, y): (f64, f64)| (a.x..a.x + a.w).contains(&x) && (a.y..a.y + a.h).contains(&y);
    let found = icon.and_then(|icon| Some((icon, *screens.iter().find(|s| holds(s.area, middle(icon)))?)));
    let screen = found.map(|(_, screen)| screen).or_else(|| screens.first().copied())?;
    let (area, margin) = (screen.area, MARGIN * screen.scale);
    let (w, h) = (f64::from(size.x) * screen.scale, f64::from(size.y) * screen.scale);
    let (x, y, h) = match found {
        Some((icon, _)) => {
            let x = (middle(icon).0 - w / 2.0).min(area.x + area.w - margin - w).max(area.x + margin);
            // Below a menu bar, above a taskbar.
            if middle(icon).1 < area.y + area.h / 2.0 {
                let top = icon.y + icon.h + margin;
                (x, top, h.min(area.y + area.h - margin - top))
            } else {
                let h = h.min(icon.y - margin - (area.y + margin));
                (x, icon.y - margin - h, h)
            }
        }
        None => {
            let h = h.min(area.h - 2.0 * margin);
            (area.x + (area.w - w) / 2.0, area.y + (area.h - h) / 2.0, h)
        }
    };
    Some((x.round(), y.round(), (h / screen.scale).max(1.0), screen))
}

/// The quick launcher's window.
#[derive(Default)]
pub struct Quick {
    closed: Option<Instant>,
}

impl Quick {
    /// Keeps the window in being. Called with every pass of the main window, which it belongs to.
    pub fn keep(ctx: &egui::Context, blitz: Blitz) {
        // The same every time: a change would be carried out on the window.
        let window = ViewportBuilder::default()
            .with_title(TITLE)
            .with_app_id(crate::APP_ID)
            .with_inner_size([476.0, 640.0])
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_always_on_top()
            .with_visible(false);
        ctx.show_viewport_deferred(viewport_id(), window, move |ui, _| blitz.ui(ui));
    }

    /// Whether `click` is the one that just closed the window.
    pub fn closed_by(&self, click: &Click) -> bool {
        self.closed.is_some_and(|at| at + SAME_CLICK > click.pressed)
    }

    pub fn open(&mut self, ctx: &egui::Context, ui: &mut LauncherUi, icon: Option<Area>, screens: &[Screen]) {
        let mut size = ui.open_blitz(ctx);
        let mut at = None;
        let zoom = f64::from(ctx.zoom_factor());
        if let Some((x, y, h, screen)) = place(size * ctx.zoom_factor(), icon, screens) {
            size.y = (h / zoom) as f32;
            // macOS lays all screens out in points; elsewhere a place is given in the window's own pixels.
            let scale = if cfg!(target_os = "macos") {
                screen.scale
            } else {
                let own = ctx.input(|i| i.raw.viewports.get(&viewport_id()).and_then(|v| v.native_pixels_per_point));
                own.map_or(screen.scale, f64::from)
            };
            at = Some(pos2((x / scale / zoom) as f32, (y / scale / zoom) as f32));
        }
        // The size first: macOS changes it from the window's lower left corner.
        ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::InnerSize(size));
        if let Some(at) = at {
            ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::OuterPosition(at));
        }
        #[cfg(target_os = "macos")]
        crate::macos::dress_popup(TITLE, f64::from(artcraft_launcher_ui_egui::blitz::ROUND));
        ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::Visible(true));
        ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::Focus);
        ctx.request_repaint_of(viewport_id());
    }

    pub fn close(&mut self, ctx: &egui::Context, blitz: &Blitz) {
        if blitz.is_open() {
            blitz.close();
            self.closed = Some(Instant::now());
            ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::Visible(false));
        }
    }
}

#[cfg(test)]
mod tests {
    use egui::vec2;

    use super::*;

    const SIZE: Vec2 = vec2(476.0, 700.0);

    fn screen(x: f64, y: f64, w: f64, h: f64, scale: f64) -> Screen {
        Screen { area: Area { x, y, w, h }, scale }
    }

    #[test]
    fn it_hangs_from_the_menu_bar() {
        let screens = [screen(0.0, 0.0, 2880.0, 1800.0, 2.0)];
        let icon = Area { x: 2000.0, y: 0.0, w: 48.0, h: 48.0 };
        assert_eq!(place(SIZE, Some(icon), &screens), Some((1548.0, 64.0, 700.0, screens[0])));
        // At the right end it stays on the screen.
        let icon = Area { x: 2820.0, ..icon };
        assert_eq!(place(SIZE, Some(icon), &screens).map(|p| p.0), Some(2880.0 - 16.0 - 952.0));
    }

    #[test]
    fn it_stands_on_the_taskbar() {
        let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0)];
        let icon = Area { x: 1700.0, y: 1040.0, w: 24.0, h: 40.0 };
        assert_eq!(place(SIZE, Some(icon), &screens), Some((1436.0, 332.0, 700.0, screens[0])));
    }

    #[test]
    fn a_low_screen_makes_it_lower() {
        let screens = [screen(0.0, 0.0, 1366.0, 600.0, 1.0)];
        let icon = Area { x: 1200.0, y: 560.0, w: 24.0, h: 40.0 };
        assert_eq!(place(SIZE, Some(icon), &screens).map(|p| (p.1, p.2)), Some((8.0, 544.0)));
        let icon = Area { y: 0.0, h: 24.0, ..icon };
        assert_eq!(place(SIZE, Some(icon), &screens).map(|p| (p.1, p.2)), Some((32.0, 560.0)));
    }

    #[test]
    fn it_opens_on_the_screen_of_the_icon() {
        let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0), screen(-2560.0, 0.0, 2560.0, 1440.0, 1.5)];
        let icon = Area { x: -200.0, y: 1390.0, w: 36.0, h: 50.0 };
        let Some((x, y, _, on)) = place(SIZE, Some(icon), &screens) else { panic!("a place") };
        assert_eq!(on, screens[1]);
        assert!(x >= -2560.0 && x + 476.0 * 1.5 <= -12.0 && y >= 12.0, "{x} {y}");
    }

    #[test]
    fn with_no_icon_to_go_by_it_opens_in_the_middle() {
        let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0)];
        assert_eq!(place(SIZE, None, &screens), Some((722.0, 190.0, 700.0, screens[0])));
        // An icon on no screen is no help either.
        assert_eq!(place(SIZE, Some(Area { x: 9000.0, ..Area::default() }), &screens), place(SIZE, None, &screens));
        assert_eq!(place(SIZE, None, &[]), None);
    }

    #[test]
    fn the_click_that_closed_it_does_not_open_it() {
        let now = Instant::now();
        let click = |pressed| Click { icon: None, pressed };
        assert!(!Quick::default().closed_by(&click(now)));
        let quick = Quick { closed: Some(now) };
        assert!(quick.closed_by(&click(now)));
        assert!(quick.closed_by(&click(now + Duration::from_millis(50))));
        assert!(!quick.closed_by(&click(now + Duration::from_secs(1))));
    }
}
