//! The tray (menu bar) icon. A click opens the quick launcher; its menu shows the main window,
//! checks for updates and quits.

use artcraft_launcher_ui_egui::i18n;

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use crate::quick::{Area, Click};

use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum TrayAction {
    Click(Click),
    Show,
    Check,
    Open(&'static str),
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    show: MenuId,
    check: MenuId,
    quit: MenuId,
    rx: Receiver<TrayAction>,
    tooltip: String,
    language: String,
    labels: Vec<(MenuItem, &'static str)>,
}

fn load_icon() -> Result<tray_icon::Icon, String> {
    // The Kojalytics "K" mark (a Kojalytics trademark, not MIT/Apache).
    // macOS tints the black mark to the menu bar's colours as a template image; elsewhere the
    // blue mark is shown as supplied.
    let bytes: &[u8] = if cfg!(target_os = "macos") {
        include_bytes!("../../../docs/brand/kojalytics-mark-black-44.png")
    } else {
        include_bytes!("../../../docs/brand/kojalytics-mark-64.png")
    };
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).map_err(|e| e.to_string())?.into_rgba8();
    let (w, h) = img.dimensions();
    tray_icon::Icon::from_rgba(img.into_raw(), w, h).map_err(|e| e.to_string())
}

/// Names the icon for Linux and the BSDs. tray-icon's default id is "<pid>-<n>" and the title is
/// empty, and StatusNotifierItem hosts (KDE, GNOME's AppIndicator extension) fall back to the id
/// when there is no title, so the tray showed a number like "61965-1" instead of the app name.
/// Windows and macOS keep tray-icon's defaults: there the title is drawn next to the icon (macOS)
/// or unsupported (Windows), and the id never reaches the user.
fn identity(builder: TrayIconBuilder) -> TrayIconBuilder {
    if cfg!(any(target_os = "macos", target_os = "windows")) {
        builder
    } else {
        builder.with_id("artcraft-launcher").with_title("Kojalytics Launcher")
    }
}

/// Where the icon is. Linux knows only where the click was, and some desktops not even that.
fn icon_area(rect: tray_icon::Rect, click: tray_icon::dpi::PhysicalPosition<f64>) -> Option<Area> {
    if rect.size.width > 0 && rect.size.height > 0 {
        Some(Area { x: rect.position.x, y: rect.position.y, w: rect.size.width.into(), h: rect.size.height.into() })
    } else {
        (click.x != 0.0 || click.y != 0.0).then_some(Area { x: click.x, y: click.y, w: 0.0, h: 0.0 })
    }
}

impl Tray {
    /// Creates the tray icon. `wake` repaints the UI so it sees the action, even when hidden.
    /// `on_quit` runs when Quit is picked, before the UI can see it: the UI may never get to.
    pub fn new(wake: impl Fn() + Send + Sync + Clone + 'static, on_quit: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        let show = MenuItem::new(i18n::t("Show Kojalytics Launcher"), true, None);
        let check = MenuItem::new(i18n::t("Check for Updates"), true, None);
        use artcraft_launcher_core::catalog::WEBSITE_URL;
        let website = MenuItem::new(i18n::t("Visit kojalytics.com"), true, None);
        let quit = MenuItem::new(i18n::t("Quit Kojalytics Launcher"), true, None);
        let menu = Menu::new();
        menu.append_items(&[&show, &check, &PredefinedMenuItem::separator(), &website, &PredefinedMenuItem::separator(), &quit])
            .map_err(|e| e.to_string())?;
        let links = [(website.id().clone(), WEBSITE_URL)];
        let icon = identity(TrayIconBuilder::new())
            .with_menu(Box::new(menu))
            .with_icon(load_icon()?)
            .with_icon_as_template(cfg!(target_os = "macos"))
            .with_menu_on_left_click(false)
            .with_tooltip("Kojalytics Launcher")
            .build()
            .map_err(|e| e.to_string())?;
        let (tx, rx): (Sender<TrayAction>, Receiver<TrayAction>) = channel();
        let (show_id, check_id, quit_id) = (show.id().clone(), check.id().clone(), quit.id().clone());
        {
            let tx = tx.clone();
            let wake = wake.clone();
            let ids = (show_id.clone(), check_id.clone(), quit_id.clone());
            MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
                let action = if e.id == ids.0 {
                    TrayAction::Show
                } else if e.id == ids.1 {
                    TrayAction::Check
                } else if e.id == ids.2 {
                    TrayAction::Quit
                } else if let Some((_, url)) = links.iter().find(|(id, _)| *id == e.id) {
                    TrayAction::Open(url)
                } else {
                    return;
                };
                if matches!(action, TrayAction::Quit) {
                    on_quit();
                }
                let _ = tx.send(action);
                wake();
            }));
        }
        let pressed = Mutex::new(None::<Instant>);
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            let TrayIconEvent::Click { button: MouseButton::Left, button_state, rect, position, .. } = e else { return };
            let mut pressed = pressed.lock().unwrap_or_else(PoisonError::into_inner);
            match button_state {
                MouseButtonState::Down => *pressed = Some(Instant::now()),
                MouseButtonState::Up => {
                    let pressed = pressed.take().unwrap_or_else(Instant::now);
                    let _ = tx.send(TrayAction::Click(Click { icon: icon_area(rect, position), pressed }));
                    wake();
                }
            }
        }));
        let labels = vec![
            (show, "Show Kojalytics Launcher"),
            (check, "Check for Updates"),
            (website, "Visit kojalytics.com"),
            (quit, "Quit Kojalytics Launcher"),
        ];
        Ok(Self { icon, show: show_id, check: check_id, quit: quit_id, rx, tooltip: String::new(), language: String::new(), labels })
    }

    pub fn actions(&self) -> Vec<TrayAction> {
        self.rx.try_iter().collect()
    }

    pub fn set_updates(&mut self, count: usize) {
        let lang = i18n::current();
        if self.language != lang.code() {
            for (item, source) in &self.labels {
                item.set_text(i18n::tr(lang, source));
            }
            self.language = lang.code().to_string();
        }
        let tip = if count == 0 {
            "Kojalytics Launcher".to_string()
        } else {
            i18n::trn(lang, count as u64, "Kojalytics Launcher · {n} update available", "Kojalytics Launcher · {n} updates available")
        };
        if tip != self.tooltip {
            let _ = self.icon.set_tooltip(Some(&tip));
            self.tooltip = tip;
        }
    }

    #[allow(dead_code)]
    pub fn ids(&self) -> (&MenuId, &MenuId, &MenuId) {
        (&self.show, &self.check, &self.quit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_tray_has_a_stable_id_not_the_process_id() {
        let id = identity(TrayIconBuilder::new()).id().clone();
        let pid = std::process::id().to_string();
        if cfg!(any(target_os = "macos", target_os = "windows")) {
            // Left as tray-icon picks it there: "<pid>-<n>".
            assert!(id.as_ref().starts_with(&pid), "{id:?}");
        } else {
            assert_eq!(id.as_ref(), "artcraft-launcher");
        }
    }
}
