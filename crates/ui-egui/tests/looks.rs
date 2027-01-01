//! The launcher as buyers see it, in German, light and dark and at several window sizes.
//! `ARTCRAFT_LAUNCHER_SNAPSHOTS=<dir>` saves the pictures (with `-- --test-threads=1`, see `ui.rs`).

use std::sync::{Arc, Mutex};

use artcraft_launcher_core::protocol::{Backend, Capabilities, Command, Event, JobPhase, LatestRelease, LicenseStatus, Origin, Source};
use artcraft_launcher_core::release::{Asset, Release};
use artcraft_launcher_core::status::InstallSource;
use artcraft_launcher_core::{Arch, Installed, Os, Platform, SUITE, version};
use artcraft_launcher_ui_egui::settings::ViewMode;
use artcraft_launcher_ui_egui::theme::ThemeChoice;
use artcraft_launcher_ui_egui::{BlitzRequest, Host, LauncherUi, Settings, TitleBar};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const NOW: i64 = 1_798_800_000;

/// What the launcher asked its backend for.
type Sent = Arc<Mutex<Vec<Command>>>;

struct Fake(Vec<Event>, Sent);

impl Backend for Fake {
    fn send(&mut self, command: Command) {
        self.1.lock().unwrap().push(command);
    }
    fn poll(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.0)
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities { manage_apps: true, self_update: true, reveal_label: "Show in Finder" }
    }
    fn platform(&self) -> Option<Platform> {
        Some(Platform { os: Os::MacOs, arch: Arch::Arm64 })
    }
    fn now(&self) -> i64 {
        NOW
    }
}

struct Window(TitleBar);
impl Host for Window {
    fn title_bar(&self) -> TitleBar {
        self.0
    }
    fn has_tray(&self) -> bool {
        true
    }
    fn login_item(&self) -> Option<bool> {
        Some(true)
    }
}

fn release(id: &str, v: &str) -> Event {
    let name = format!("{id}-{v}-macos-universal.dmg");
    let release = Release {
        tag: format!("v{v}"),
        version: version::parse(v),
        name: format!("v{v}"),
        published_at: Some(NOW - 9 * 86_400),
        html_url: format!("https://github.com/Kojalytics/{id}/releases/tag/v{v}"),
        notes: "* Faster".into(),
        prerelease: false,
        assets: vec![Asset { url: format!("https://dl.example/{name}"), name, size: 150 << 20, sha256: None }],
    };
    Event::Latest { app: id.into(), latest: LatestRelease::Found(release), from: Origin::KojalyticsApi }
}

/// Everything installed but Vector, with updates for `old`.
fn events(old: &[&str]) -> Vec<Event> {
    let mut all = Vec::new();
    for app in &SUITE {
        all.push(release(app.id, "0.6.0"));
        let v = if old.contains(&app.id) { "0.5.0" } else { "0.6.0" };
        let installed = (app.id != "vectorcraft").then(|| Installed {
            version: version::parse(v),
            source: InstallSource::MacApp,
            location: format!("/Applications/{}.app", app.name),
            package: None,
        });
        all.push(Event::Detected { app: app.id.into(), installed });
    }
    all.push(Event::License(LicenseStatus::Licensed { hint: "7Q2M".into() }));
    all.push(Event::CheckFinished { at: NOW - 180, source: Source::GitHubApi, rate_limited_until: None });
    all
}

type Launcher = Harness<'static, Option<LauncherUi>>;

fn launcher(events: Vec<Event>, size: [f32; 2], dark: bool, view: ViewMode, bar: TitleBar) -> Launcher {
    artcraft_launcher_ui_egui::i18n::set_test_lang(artcraft_launcher_ui_egui::i18n::Lang::DE);
    let mut backend = Some(Fake(events, Sent::default()));
    let theme = if dark { ThemeChoice::Dark } else { ThemeChoice::Light };
    let mut h = Harness::builder().with_size(size).with_pixels_per_point(2.0).build_ui_state(
        move |ui, state: &mut Option<LauncherUi>| {
            if let Some(b) = backend.take() {
                *state = Some(LauncherUi::new(ui.ctx(), Box::new(b), Settings { view, theme, notify: false, ..Settings::default() }));
            }
            if let Some(l) = state {
                l.logic(&ui.ctx().clone(), &mut Window(bar));
                l.ui(ui, &mut Window(bar));
            }
        },
        None,
    );
    h.run_steps(4);
    h
}

fn picture(h: &mut Launcher, name: &str) {
    let Some(dir) = std::env::var_os("ARTCRAFT_LAUNCHER_SNAPSHOTS") else { return };
    h.render().unwrap().save(std::path::Path::new(&dir).join(format!("{name}.png"))).unwrap();
}

#[test]
fn the_start_page() {
    for (dark, name) in [(false, "start-hell"), (true, "start-dunkel")] {
        let mut h = launcher(events(&["gridcraft", "filmcraft"]), [1280.0, 820.0], dark, ViewMode::Grid, TitleBar::MacOs);
        h.get_by_label("Womit fängst du an?");
        h.get_by_label("2 Updates sind bereit: Koja Tables und Koja Video");
        picture(&mut h, name);
    }
}

#[test]
fn while_apps_install() {
    let mut all = events(&["gridcraft", "filmcraft"]);
    all.push(Event::Progress { app: "gridcraft".into(), phase: JobPhase::Downloading { done: 84 << 20, total: 131 << 20 } });
    all.push(Event::Progress { app: "vectorcraft".into(), phase: JobPhase::Downloading { done: 30 << 20, total: 120 << 20 } });
    let mut h = launcher(all, [1280.0, 820.0], false, ViewMode::Grid, TitleBar::Custom);
    h.get_by_label_contains("Koja Tables wird aktualisiert");
    picture(&mut h, "start-laeuft");
}

#[test]
fn a_new_computer_on_trial() {
    let mut all: Vec<Event> = SUITE.iter().flat_map(|a| [release(a.id, "0.6.0"), Event::Detected { app: a.id.into(), installed: None }]).collect();
    all.push(Event::License(LicenseStatus::Trial { expires: NOW + 3 * 86_400 }));
    let mut h = launcher(all, [1120.0, 760.0], false, ViewMode::Grid, TitleBar::MacOs);
    picture(&mut h, "start-neu");
}

#[test]
fn small_and_large_windows() {
    for (w, h) in [(720.0, 500.0), (900.0, 1100.0), (1900.0, 1060.0)] {
        let mut h_ = launcher(events(&["gridcraft"]), [w, h], false, ViewMode::Grid, TitleBar::Custom);
        picture(&mut h_, &format!("start-{w}x{h}"));
    }
}

#[test]
fn the_list() {
    for dark in [false, true] {
        let mut h = launcher(events(&["gridcraft", "filmcraft"]), [1280.0, 820.0], dark, ViewMode::Table, TitleBar::MacOs);
        picture(&mut h, if dark { "liste-dunkel" } else { "liste-hell" });
    }
    for w in [720.0, 900.0] {
        let mut h = launcher(events(&["gridcraft", "filmcraft"]), [w, 600.0], false, ViewMode::Table, TitleBar::Custom);
        picture(&mut h, &format!("liste-{w}"));
    }
}

#[test]
fn a_page_and_the_settings() {
    for dark in [false, true] {
        let mut h = launcher(events(&["gridcraft"]), [1280.0, 820.0], dark, ViewMode::Grid, TitleBar::MacOs);
        h.get_by_label("Koja Tables …").click();
        h.run_steps(3);
        picture(&mut h, if dark { "menue-dunkel" } else { "menue-hell" });
        h.get_by_label("Details zu Koja Tables").click();
        h.run_steps(8);
        picture(&mut h, if dark { "seite-dunkel" } else { "seite-hell" });
        h.key_press(egui::Key::Escape);
        h.run_steps(8);
        h.get_by_label("Einstellungen").click();
        h.run_steps(5);
        picture(&mut h, if dark { "einstellungen-dunkel" } else { "einstellungen-hell" });
    }
}

// ---- the quick launcher ------------------------------------------------------------------------

/// The quick launcher's window, opened, with what it asked for.
struct Quick {
    h: Harness<'static, Option<LauncherUi>>,
    sent: Sent,
    asked: Arc<Mutex<Vec<BlitzRequest>>>,
}

impl Quick {
    fn open(events: Vec<Event>) -> Self {
        Self::open_in(events, artcraft_launcher_ui_egui::i18n::Lang::DE, None)
    }

    fn open_in(events: Vec<Event>, lang: artcraft_launcher_ui_egui::i18n::Lang, height: Option<f32>) -> Self {
        let (sent, asked) = (Sent::default(), Arc::<Mutex<Vec<BlitzRequest>>>::default());
        let mut backend = Some(Fake(events, sent.clone()));
        let requests = asked.clone();
        let settings = Settings { language: lang.code().into(), notify: false, ..Settings::default() };
        let mut h = Harness::builder().with_size([476.0, 700.0]).with_pixels_per_point(2.0).build_ui_state(
            move |ui, state: &mut Option<LauncherUi>| {
                let ctx = ui.ctx().clone();
                let Some(launcher) = state else {
                    let mut launcher = LauncherUi::new(&ctx, Box::new(backend.take().unwrap()), settings.clone());
                    launcher.logic(&ctx, &mut Window(TitleBar::MacOs));
                    *state = Some(launcher);
                    return;
                };
                launcher.logic(&ctx, &mut Window(TitleBar::MacOs));
                launcher.blitz().ui(ui);
                requests.lock().unwrap().extend(launcher.blitz_requests(&ctx));
            },
            None,
        );
        h.run_steps(2);
        let ctx = h.ctx.clone();
        let size = h.state_mut().as_mut().unwrap().open_blitz(&ctx);
        // The harness keeps 8 points free on every side.
        h.set_size(egui::vec2(size.x, height.unwrap_or(size.y)) + egui::Vec2::splat(16.0));
        h.run_steps(4);
        sent.lock().unwrap().clear();
        Self { h, sent, asked }
    }

    fn key(&mut self, key: egui::Key) {
        self.h.key_press(key);
        self.h.run_steps(2);
    }

    fn asked(&self) -> Vec<BlitzRequest> {
        std::mem::take(&mut self.asked.lock().unwrap())
    }

    fn sent(&self) -> Vec<Command> {
        std::mem::take(&mut self.sent.lock().unwrap())
    }

    fn picture(&mut self, name: &str) {
        picture(&mut self.h, name);
    }
}

fn launch(id: &str) -> Command {
    Command::Launch { app: id.into() }
}

#[test]
fn the_quick_launcher_opens_apps_by_keyboard() {
    let mut q = Quick::open(events(&[]));
    q.h.get_by_label("Alle Apps sind aktuell");
    q.picture("blitz-ruhig");
    // The first app is chosen already.
    q.key(egui::Key::Enter);
    assert_eq!((q.sent(), q.asked()), (vec![launch("wordcraft")], vec![BlitzRequest::Hide]));
    // One down, one to the right.
    q.key(egui::Key::ArrowDown);
    q.key(egui::Key::ArrowRight);
    q.key(egui::Key::Enter);
    assert_eq!(q.sent(), [launch("photocraft")]);
    // A few letters find an app; the first one found is chosen.
    q.h.event(egui::Event::Text("tab".into()));
    q.h.run_steps(2);
    q.picture("blitz-suche");
    assert!(q.h.query_by_label_contains("Koja Write").is_none());
    q.key(egui::Key::Enter);
    assert_eq!(q.sent(), [launch("gridcraft")]);
    q.asked();
    // Esc empties the field first, then puts the window away.
    q.key(egui::Key::Escape);
    assert_eq!(q.asked(), []);
    q.h.get_by_label_contains("Koja Write");
    q.key(egui::Key::Escape);
    assert_eq!(q.asked(), [BlitzRequest::Hide]);
}

#[test]
fn the_quick_launcher_opens_apps_by_mouse() {
    let mut q = Quick::open(events(&["gridcraft", "filmcraft"]));
    q.picture("blitz-updates");
    // An app with an update waiting still opens.
    q.h.get_by_label_contains("Koja Video").click();
    q.h.run_steps(3);
    assert_eq!((q.sent(), q.asked()), (vec![launch("filmcraft")], vec![BlitzRequest::Hide]));
    q.h.get_by_label("Jetzt aktualisieren").click();
    q.h.run_steps(3);
    assert_eq!(q.sent(), ["gridcraft", "filmcraft"].map(|id| Command::Install { app: id.into() }));
    assert_eq!(q.asked(), [], "it stays to show how the updates go");
}

#[test]
fn the_quick_launcher_hands_the_rest_to_the_main_window() {
    for label in ["Koja Vector, Installieren", "Hauptfenster öffnen", "Einstellungen"] {
        let mut q = Quick::open(events(&[]));
        q.h.get_by_label(label).click();
        q.h.run_steps(3);
        assert_eq!(q.asked(), [BlitzRequest::Hide, BlitzRequest::ShowMain], "{label}");
        assert_eq!(q.sent(), [], "{label}");
    }
}

#[test]
fn the_quick_launcher_shows_what_is_going_on() {
    let mut all = events(&["gridcraft"]);
    all.push(Event::Progress { app: "gridcraft".into(), phase: JobPhase::Downloading { done: 84 << 20, total: 131 << 20 } });
    let mut q = Quick::open(all.clone());
    q.h.get_by_label("Koja Tables wird aktualisiert");
    q.h.get_by_label("Alle anderen Apps sind aktuell");
    q.picture("blitz-laeuft");
    all.push(Event::Progress { app: "vectorcraft".into(), phase: JobPhase::Waiting });
    Quick::open(all).picture("blitz-laeuft-2");

    let mut ended = events(&[]);
    ended.push(Event::License(LicenseStatus::TrialEnded));
    let mut q = Quick::open(ended);
    q.picture("blitz-testzeit-vorbei");
    q.h.get_by_label("Lizenz").click();
    q.h.run_steps(3);
    assert_eq!(q.asked(), [BlitzRequest::Hide, BlitzRequest::ShowMain]);
}

#[test]
fn the_quick_launcher_goes_away_with_a_click_elsewhere() {
    let mut q = Quick::open(events(&[]));
    let focus = |q: &mut Quick, on: bool| {
        q.h.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().focused = Some(on);
        q.h.run_steps(2);
    };
    // Not before it had the keyboard: it opens without it.
    focus(&mut q, false);
    assert_eq!(q.asked(), []);
    focus(&mut q, true);
    focus(&mut q, false);
    assert_eq!(q.asked(), [BlitzRequest::Hide], "once");
}

#[test]
fn the_quick_launcher_speaks_every_language_and_fits_low_screens() {
    for lang in artcraft_launcher_ui_egui::i18n::Lang::all() {
        let mut q = Quick::open_in(events(&["gridcraft"]), lang, None);
        q.picture(&format!("blitz-{}", lang.code()));
    }
    let mut q = Quick::open_in(events(&["gridcraft"]), artcraft_launcher_ui_egui::i18n::Lang::DE, Some(480.0));
    for _ in 0..3 {
        q.key(egui::Key::ArrowDown);
    }
    q.h.run_steps(20);
    q.picture("blitz-niedrig");
}
