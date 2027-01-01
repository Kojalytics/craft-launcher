//! macOS only: what winit leaves to the app about its windows and its menu. Safe AppKit calls;
//! all of them must run on the main thread, as the UI does, and do nothing elsewhere.

use std::ffi::CStr;

use artcraft_launcher_ui_egui::i18n::{self, Lang};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplication, NSColor, NSTitlebarSeparatorStyle, NSToolbar, NSWindow, NSWindowButton, NSWindowCollectionBehavior, NSWindowStyleMask,
    NSWindowToolbarStyle,
};
use objc2_foundation::{NSPoint, NSString};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::platform::macos::EventLoopBuilderExtMacOS;
use winit::platform::run_on_demand::EventLoopExtRunOnDemand;
use winit::window::WindowId;

/// Runs the app as `eframe::run_native` does, and calls `came_forward` each time it becomes the
/// active app: its Dock icon was clicked, or it was opened once more. winit says nothing of that,
/// and with its window put away the launcher would just sit there.
pub fn run(hidden: bool, options: eframe::NativeOptions, creator: eframe::AppCreator<'_>, came_forward: impl Fn()) -> Result<(), eframe::Error> {
    // Started with the computer, it stays in the background: winit would bring it forward.
    let mut event_loop = EventLoop::<eframe::UserEvent>::with_user_event().with_activate_ignoring_other_apps(!hidden).build()?;
    let app = eframe::create_native(crate::TITLE, options, creator, &event_loop);
    event_loop.run_app_on_demand(&mut Watched { app, active: false, came_forward })?;
    Ok(())
}

struct Watched<'a, F> {
    app: eframe::EframeWinitApplication<'a>,
    active: bool,
    came_forward: F,
}

impl<F: Fn()> ApplicationHandler<eframe::UserEvent> for Watched<'_, F> {
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Every event passes here, the one that makes the app active among them.
        let active = MainThreadMarker::new().is_some_and(|mtm| NSApplication::sharedApplication(mtm).isActive());
        if active && !self.active {
            (self.came_forward)();
        }
        self.active = active;
        self.app.about_to_wait(event_loop);
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.app.new_events(event_loop, cause);
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.app.resumed(event_loop);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: eframe::UserEvent) {
        self.app.user_event(event_loop, event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.app.window_event(event_loop, id, event);
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        self.app.device_event(event_loop, id, event);
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.app.suspended(event_loop);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.app.exiting(event_loop);
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.app.memory_warning(event_loop);
    }
}

/// The app's window with this title.
fn window(mtm: MainThreadMarker, title: &str) -> Option<Retained<NSWindow>> {
    NSApplication::sharedApplication(mtm).windows().iter().find(|w| w.title().to_string() == title)
}

/// Which desktop (Space) the window appears on when it's shown.
///
/// By default macOS switches to the desktop the window was last on, which is jarring when the
/// launcher is opened from the menu bar on another desktop. With "move to active space" set
/// (`true`), the window comes to the desktop you're on instead (and leaves the one it was on).
pub fn follow_current_desktop(title: &str, on: bool) {
    let Some(window) = MainThreadMarker::new().and_then(|mtm| window(mtm, title)) else { return };
    let mut behavior = window.collectionBehavior();
    behavior.set(NSWindowCollectionBehavior::MoveToActiveSpace, on);
    window.setCollectionBehavior(behavior);
}

/// Gives a borderless window round corners and a shadow, and lets it open on whatever desktop
/// you're on, over an app in full screen too.
pub fn dress_popup(title: &str, radius: f64) {
    let Some(window) = MainThreadMarker::new().and_then(|mtm| window(mtm, title)) else { return };
    window.setCollectionBehavior(NSWindowCollectionBehavior::MoveToActiveSpace | NSWindowCollectionBehavior::FullScreenAuxiliary);
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(true);
    if let Some(view) = window.contentView() {
        view.setWantsLayer(true);
        if let Some(layer) = view.layer() {
            layer.setCornerRadius(radius);
            layer.setMasksToBounds(true);
        }
    }
    window.invalidateShadow();
}

/// Hands the keyboard back to the app that had it before.
pub fn step_back() {
    if let Some(mtm) = MainThreadMarker::new() {
        NSApplication::sharedApplication(mtm).hide(None);
    }
}

/// Sets the close, minimize and zoom buttons on the middle line of the header, `middle` points
/// from the window's top. An empty toolbar makes the (see-through) title bar tall enough to hold
/// them there; in full screen there are no buttons, and a toolbar would cover the header.
pub fn centre_window_buttons(title: &str, left: f64, middle: f64) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let Some(window) = window(mtm, title) else { return };
    let full_screen = window.styleMask().contains(NSWindowStyleMask::FullScreen);
    if full_screen == window.toolbar().is_some() {
        if full_screen {
            window.setToolbar(None);
        } else {
            window.setToolbarStyle(NSWindowToolbarStyle::Unified);
            window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None);
            window.setToolbar(Some(&NSToolbar::new(mtm)));
        }
    }
    if full_screen {
        return;
    }
    let bar = window.frame().size.height - window.contentLayoutRect().size.height;
    for (i, which) in [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton].into_iter().enumerate() {
        let Some(button) = window.standardWindowButton(which) else { continue };
        let frame = button.frame();
        let at = NSPoint::new(left + 20.0 * i as f64, bar - middle - frame.size.height / 2.0);
        if (frame.origin.x - at.x).abs() > 0.1 || (frame.origin.y - at.y).abs() > 0.1 {
            button.setFrameOrigin(at);
        }
    }
}

/// The app menu's items by what they do, in English as winit makes them.
const MENU: [(&CStr, &str); 5] = [
    (c"orderFrontStandardAboutPanel:", "About {name}"),
    (c"hide:", "Hide {name}"),
    (c"hideOtherApplications:", "Hide Others"),
    (c"unhideAllApplications:", "Show All"),
    (c"terminate:", "Quit {name}"),
];

/// Puts the app menu into the launcher's language.
pub fn translate_menu(lang: Lang) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let Some(bar) = NSApplication::sharedApplication(mtm).mainMenu() else { return };
    for menu in bar.itemArray().iter().filter_map(|item| item.submenu()) {
        for item in menu.itemArray().iter() {
            let source = if item.submenu().is_some() {
                Some("Services")
            } else {
                item.action().and_then(|action| MENU.iter().find(|(name, _)| *name == action.name())).map(|(_, source)| *source)
            };
            if let Some(source) = source {
                item.setTitle(&NSString::from_str(&i18n::tr(lang, source).replace("{name}", crate::TITLE)));
            }
        }
    }
}
