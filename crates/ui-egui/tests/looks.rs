//! The launcher as buyers see it, in German, light and dark and at several window sizes.
//! `ARTCRAFT_LAUNCHER_SNAPSHOTS=<dir>` saves the pictures (with `-- --test-threads=1`, see `ui.rs`).

use artcraft_launcher_core::protocol::{Backend, Capabilities, Command, Event, JobPhase, LatestRelease, LicenseStatus, Origin, Source};
use artcraft_launcher_core::release::{Asset, Release};
use artcraft_launcher_core::status::InstallSource;
use artcraft_launcher_core::{Arch, Installed, Os, Platform, SUITE, version};
use artcraft_launcher_ui_egui::settings::ViewMode;
use artcraft_launcher_ui_egui::theme::ThemeChoice;
use artcraft_launcher_ui_egui::{Host, LauncherUi, Settings, TitleBar};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const NOW: i64 = 1_798_800_000;

struct Fake(Vec<Event>);

impl Backend for Fake {
    fn send(&mut self, _: Command) {}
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
    let mut backend = Some(Fake(events));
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
    }    for w in [720.0, 900.0] {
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
