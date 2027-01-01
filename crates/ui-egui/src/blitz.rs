//! The quick launcher: a small dark window that a click on the tray (menu bar) icon opens. Every
//! app is one click, or a few letters and Enter, away.
//!
//! It is a window of its own, drawn by [`Blitz::ui`] whether or not the main window is on screen.
//! So it can't reach into [`LauncherUi`]: the launcher hands it what to show
//! ([`LauncherUi::logic`]) and takes what was clicked ([`LauncherUi::blitz_requests`]). The shell
//! owns the window: where it stands, when it shows and hides.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use artcraft_launcher_core::CraftApp;
use artcraft_launcher_core::protocol::{JobPhase, LicenseStatus};
use artcraft_launcher_core::status::AppStatus;
use egui::{Align, Color32, CornerRadius, Key, Modifiers, Rect, RichText, Sense, Stroke, Ui, Vec2, ViewportId, pos2, vec2};

use crate::app::{Dialog, LauncherUi};
use crate::i18n::tn;
use crate::icons::Icon;
use crate::model::AppEntry;
use crate::paint;
use crate::settings::Filter;
use crate::start::{Job, job_title, name_list};
use crate::theme::{self, Tokens};
use crate::widgets;

/// Dark in both appearances, like the bar at the foot of the start page.
const T: Tokens = Tokens::DARK;

const COLS: usize = 4;
const WIDTH: f32 = 476.0;
const PAD: f32 = 16.0;
const SEARCH_H: f32 = 54.0;
const ICON: f32 = 72.0;
const CELL_H: f32 = 118.0;
const CELL_GAP: f32 = 4.0;
const CARD_H: f32 = 72.0;
const FOOT_H: f32 = 48.0;
/// Between the search field, the apps, the card and the foot.
const GAP: f32 = 10.0;

/// The window's corners, where the system lets it have round ones.
pub const ROUND: f32 = 22.0;

/// The quick launcher's window.
pub fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("blitz")
}

/// How an app's icon looks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    Ready,
    Update,
    /// Not installed, or not available here: the main window takes it from there.
    Missing,
    /// Being installed for the first time; how far, where that is known.
    Arriving(Option<f32>),
}

/// The line of news above the foot.
#[derive(Clone, Debug, Default, PartialEq)]
enum Card {
    #[default]
    None,
    Job {
        title: String,
        text: String,
        fraction: Option<f32>,
    },
    Updates {
        title: String,
        names: String,
    },
    /// The trial is over, or never began.
    Locked(String),
}

/// What the window shows of the launcher.
#[derive(Clone, Debug, Default, PartialEq)]
struct Shown {
    apps: Vec<(&'static CraftApp, Look)>,
    card: Card,
    foot: String,
    /// Everything is up to date: the foot says so with a tick.
    fine: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Open(&'static str),
    /// What only the main window can do for an app, such as asking where to install it.
    Show(&'static str),
    UpdateAll,
    MainWindow,
    Settings,
    Close,
}

/// What the shell does about its windows after a click in the quick launcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlitzRequest {
    Hide,
    ShowMain,
}

#[derive(Default)]
struct State {
    open: bool,
    /// Just opened: an empty field and the first app.
    fresh: bool,
    had_focus: bool,
    /// The last window drawn was this one, not the main window.
    drawn_last: bool,
    search: String,
    selected: usize,
    shown: Shown,
    actions: Vec<Action>,
}

/// A handle on the quick launcher, shared with its window.
#[derive(Clone, Default)]
pub struct Blitz(Arc<Mutex<State>>);

impl Blitz {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_open(&self) -> bool {
        self.state().open
    }

    /// The window is going away.
    pub fn close(&self) {
        self.state().open = false;
    }

    /// Whether the last window drawn was this one.
    pub fn drawn_last(&self) -> bool {
        self.state().drawn_last
    }

    /// The main window is being drawn.
    pub fn main_drawn(&self) {
        self.state().drawn_last = false;
    }

    /// Takes in what there is to show. True when that is news.
    fn show(&self, shown: Shown) -> bool {
        let mut state = self.state();
        let news = state.shown != shown;
        state.shown = shown;
        news
    }

    /// Draws the window.
    pub fn ui(&self, ui: &mut Ui) {
        let mut state = self.state();
        state.drawn_last = true;
        ui.painter().rect_filled(ui.max_rect(), CornerRadius::ZERO, T.bg);
        if !state.open {
            return;
        }
        let before = state.actions.len();
        state.draw(ui);
        if state.actions.len() > before {
            ui.ctx().request_repaint_of(ViewportId::ROOT);
        }
    }
}

/// The window's height for `apps` apps.
fn height(apps: usize, card: bool) -> f32 {
    let rows = apps.div_ceil(COLS).max(1) as f32;
    PAD + SEARCH_H + GAP + rows * (CELL_H + CELL_GAP) - CELL_GAP + GAP + if card { CARD_H + GAP + 4.0 } else { 0.0 } + FOOT_H
}

/// Where the arrow keys lead from app `at` of `n`.
fn step(at: usize, n: usize, key: Key) -> usize {
    let last = n.saturating_sub(1);
    match key {
        Key::ArrowLeft => at.saturating_sub(1),
        Key::ArrowRight => (at + 1).min(last),
        Key::ArrowUp => at.checked_sub(COLS).unwrap_or(at),
        // Into a shorter last row: its last app.
        Key::ArrowDown if at / COLS < last / COLS => (at + COLS).min(last),
        _ => at,
    }
}

impl State {
    /// The apps whose name or work the search matches.
    fn found(&self) -> Vec<(&'static CraftApp, Look)> {
        self.shown.apps.iter().filter(|(app, _)| AppEntry::new(app).matches(&self.search)).copied().collect()
    }

    fn choose(&mut self, app: &'static CraftApp, look: Look) {
        self.actions.push(match look {
            Look::Ready | Look::Update => Action::Open(app.id),
            Look::Missing => Action::Show(app.id),
            Look::Arriving(_) => Action::MainWindow,
        });
    }

    fn draw(&mut self, ui: &mut Ui) {
        *ui.visuals_mut() = theme::visuals(&T);
        let window = ui.max_rect();
        let focused = ui.input(|i| i.viewport().focused);
        if std::mem::take(&mut self.fresh) {
            self.search.clear();
            self.selected = 0;
            self.had_focus = false;
        }
        // A click elsewhere puts it away, like any menu.
        if focused == Some(true) {
            self.had_focus = true;
        } else if focused == Some(false) && std::mem::take(&mut self.had_focus) {
            self.actions.push(Action::Close);
        }

        // The keys that move through the apps, before the search field sees them.
        let (mut moved, mut enter, mut escape) = (None, false, false);
        ui.input_mut(|i| {
            for key in [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown] {
                if i.consume_key(Modifiers::NONE, key) {
                    moved = Some(key);
                }
            }
            enter = i.consume_key(Modifiers::NONE, Key::Enter);
            escape = i.consume_key(Modifiers::NONE, Key::Escape);
        });
        if escape {
            if self.search.is_empty() {
                self.actions.push(Action::Close);
            }
            self.search.clear();
        }

        let inner = window.shrink2(vec2(PAD, 0.0));
        let field = Rect::from_min_size(pos2(inner.left(), window.top() + PAD), vec2(inner.width(), SEARCH_H));
        let typed = self.search.clone();
        let edit = widgets::search_field(ui, field, &mut self.search, 18.0, CornerRadius::same(15), &T);
        if !edit.has_focus() {
            edit.request_focus();
        }
        if self.search != typed {
            self.selected = 0;
        }

        let foot = Rect::from_min_max(pos2(window.left(), window.bottom() - FOOT_H), window.max);
        let mut bottom = foot.top() - GAP;
        if self.shown.card != Card::None {
            let card = Rect::from_min_max(pos2(inner.left(), bottom - 4.0 - CARD_H), pos2(inner.right(), bottom - 4.0));
            self.card(ui, card);
            bottom = card.top() - GAP;
        }
        self.foot(ui, foot);

        let found = self.found();
        if let Some(key) = moved {
            self.selected = step(self.selected, found.len(), key);
        }
        self.selected = self.selected.min(found.len().saturating_sub(1));
        if enter && let Some((app, look)) = found.get(self.selected) {
            self.choose(app, *look);
        }

        let area = Rect::from_min_max(pos2(inner.left(), field.bottom() + GAP), pos2(inner.right(), bottom));
        if found.is_empty() {
            let text = widgets::line(ui, tl!("No apps match"), 17.0, theme::semibold(), -0.1, T.muted, area.width());
            widgets::paint_centred(ui, area, text, T.muted);
            return;
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            ui.spacing_mut().scroll = theme::scroll_bar();
            // A screen too low for all apps: the rest is a turn of the wheel away.
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                let rows = found.len().div_ceil(COLS) as f32;
                let (grid, _) = ui.allocate_exact_size(vec2(area.width(), rows * (CELL_H + CELL_GAP) - CELL_GAP), Sense::hover());
                let w = (grid.width() - (COLS as f32 - 1.0) * CELL_GAP) / COLS as f32;
                for (i, (app, look)) in found.into_iter().enumerate() {
                    let at = vec2((i % COLS) as f32 * (w + CELL_GAP), (i / COLS) as f32 * (CELL_H + CELL_GAP));
                    let cell = Rect::from_min_size(grid.min + at, vec2(w, CELL_H));
                    self.cell(ui, app, look, cell, i, moved.is_some());
                }
            });
        });
    }

    fn cell(&mut self, ui: &mut Ui, app: &'static CraftApp, look: Look, cell: Rect, index: usize, moved: bool) {
        let resp = ui.interact(cell, ui.id().with(("blitz", app.id)), Sense::click());
        // The pointer chooses only where it moves: a window that opens under it keeps the first app.
        if resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
            self.selected = index;
        }
        let chosen = self.selected == index;
        if chosen {
            ui.painter().rect_filled(cell, CornerRadius::same(18), if resp.is_pointer_button_down_on() { T.line_strong } else { T.sunken_hover });
            if moved {
                ui.scroll_to_rect(cell, None);
            }
        }
        let missing = matches!(look, Look::Missing | Look::Arriving(_));
        let icon = Rect::from_center_size(pos2(cell.center().x, cell.top() + 12.0 + ICON / 2.0), vec2(ICON, ICON));
        if let Some(source) = crate::icons::app(app.id) {
            egui::Image::new(source).tint(Color32::WHITE.gamma_multiply(if missing { 0.32 } else { 1.0 })).paint_at(ui, icon);
        }
        match look {
            Look::Ready => {}
            Look::Update => {
                ui.painter().circle(
                    icon.left_top() + vec2(5.0, 5.0),
                    8.0,
                    T.bar_accent,
                    Stroke::new(3.0, if chosen { T.sunken_hover } else { T.bg }),
                );
            }
            Look::Missing => Icon::Download.paint(ui, icon, 26.0, T.ink_strong),
            Look::Arriving(fraction) => {
                let bar = Rect::from_center_size(icon.center(), vec2(ICON * 0.66, 8.0));
                let span = fraction.map_or_else(|| paint::running(ui), |f| 0.0..=f);
                paint::progress(ui.painter(), bar, span, T.line_strong, T.bar_accent);
            }
        }
        let color = if missing { T.faint } else { T.ink_strong };
        let name = widgets::line(ui, widgets::word(app), 14.0, theme::semibold(), -0.05, color, cell.width());
        widgets::paint_centred(ui, Rect::from_min_max(pos2(cell.left(), icon.bottom() + 5.0), pos2(cell.right(), cell.bottom() - 6.0)), name, color);
        let what = if missing { tl!("Install") } else { tl!("Open") };
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, chosen, format!("{}, {what}", app.name)));
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.choose(app, look);
        }
    }

    fn card(&mut self, ui: &mut Ui, rect: Rect) {
        ui.painter().rect_filled(rect, theme::R_CARD, T.sunken);
        let text = rect.shrink2(vec2(16.0, 13.0));
        let card = self.shown.card.clone();
        let (title, second, button) = match &card {
            Card::None => return,
            Card::Job { title, text: state, fraction } => {
                let state = widgets::line(ui, state, 14.5, theme::medium(), 0.0, T.muted, 160.0);
                let room = text.width() - state.size().x - 14.0;
                ui.painter().galley(pos2(text.right() - state.size().x, text.top() + 1.0), state, T.muted);
                let words = widgets::line(ui, title, 15.0, theme::semibold(), -0.1, T.ink_strong, room);
                ui.painter().galley(text.min, words, T.ink_strong);
                let bar = Rect::from_min_max(pos2(text.left(), text.bottom() - 11.0), pos2(text.right(), text.bottom() - 1.0));
                let span = fraction.map_or_else(|| paint::running(ui), |f| 0.0..=f);
                paint::progress(ui.painter(), bar, span, T.bar_line, T.bar_accent);
                let resp = ui.interact(rect, ui.id().with("blitz-job"), Sense::hover());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, title));
                return;
            }
            Card::Updates { title, names } => (title.as_str(), names.as_str(), (tl!("Update now"), Action::UpdateAll)),
            Card::Locked(why) => (why.as_str(), "", (tl!("License"), Action::Settings)),
        };
        let (label, action) = button;
        let size = vec2(widgets::button_width(ui, label, 0.0) + 8.0, 40.0);
        let at = Rect::from_min_size(pos2(text.right() + 2.0 - size.x, rect.center().y - size.y / 2.0), size);
        let resp = ui.interact(at, ui.id().with("blitz-card"), Sense::click());
        if widgets::paint_button(ui, label, widgets::Kind::Accent, at, resp).clicked() {
            self.actions.push(action);
        }
        let room = at.left() - 14.0 - text.left();
        let resp = ui.interact(rect.with_max_x(at.left() - 8.0), ui.id().with("blitz-news"), Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, title));
        if second.is_empty() {
            let words = ui.painter().layout(title.to_owned(), egui::FontId::new(14.5, theme::semibold()), T.ink_strong, room);
            ui.painter().galley(pos2(text.left(), rect.center().y - words.size().y / 2.0), words, T.ink_strong);
        } else {
            let one = widgets::line(ui, title, 15.0, theme::semibold(), -0.1, T.ink_strong, room);
            let two = widgets::line(ui, second, 13.5, theme::medium(), 0.0, T.muted, room);
            let top = rect.center().y - (one.size().y + two.size().y + 1.0) / 2.0;
            let below = top + one.size().y + 1.0;
            ui.painter().galley(pos2(text.left(), top), one, T.ink_strong);
            ui.painter().galley(pos2(text.left(), below), two, T.muted);
        }
    }

    fn foot(&mut self, ui: &mut Ui, rect: Rect) {
        ui.painter().hline(rect.x_range(), rect.top(), T.hairline());
        let mut right = rect.right() - 12.0;
        let mut button = |ui: &mut Ui, icon: Icon, tip: &str| {
            let at = Rect::from_center_size(pos2(right - 17.0, rect.center().y), vec2(34.0, 34.0));
            right = at.left() - 2.0;
            let resp = ui.interact(at, ui.id().with(("blitz-foot", tip)), Sense::click());
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(at, CornerRadius::same(10), T.sunken_hover);
            }
            icon.paint(ui, at, 17.0, if resp.hovered() { T.ink_strong } else { T.muted });
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
            resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked()
        };
        let settings = button(ui, Icon::Settings, tl!("Settings"));
        let main = button(ui, Icon::Window, tl!("Open the main window"));
        if settings {
            self.actions.push(Action::Settings);
        } else if main {
            self.actions.push(Action::MainWindow);
        }
        let mut left = rect.left() + PAD + 4.0;
        if self.shown.fine {
            Icon::Check.paint(ui, Rect::from_center_size(pos2(left + 7.0, rect.center().y), vec2(14.0, 14.0)), 14.0, T.muted);
            left += 22.0;
        }
        let room = Rect::from_min_max(pos2(left, rect.top()), pos2(right - 8.0, rect.bottom()));
        ui.scope_builder(egui::UiBuilder::new().max_rect(room).layout(egui::Layout::left_to_right(Align::Center)), |ui| {
            let text = RichText::new(&self.shown.foot).size(13.5).family(theme::medium()).color(T.muted);
            ui.add(egui::Label::new(text).truncate().selectable(false));
        });
    }
}

impl LauncherUi {
    /// The quick launcher, for the shell to draw in its own window.
    pub fn blitz(&self) -> Blitz {
        self.blitz.clone()
    }

    /// Readies the quick launcher to be shown, and says how large its window should be.
    pub fn open_blitz(&mut self, ctx: &egui::Context) -> Vec2 {
        self.prepare(ctx);
        let shown = self.blitz_shown();
        let size = vec2(WIDTH, height(shown.apps.len(), shown.card != Card::None));
        let mut state = self.blitz.state();
        state.shown = shown;
        state.open = true;
        state.fresh = true;
        state.actions.clear();
        size
    }

    /// Keeps an open quick launcher up to date.
    pub(crate) fn refresh_blitz(&mut self, ctx: &egui::Context) {
        if self.blitz.is_open() && self.blitz.show(self.blitz_shown()) {
            ctx.request_repaint_of(viewport_id());
        }
    }

    /// Does what was clicked in the quick launcher, and returns what that means for the windows.
    pub fn blitz_requests(&mut self, ctx: &egui::Context) -> Vec<BlitzRequest> {
        let actions = std::mem::take(&mut self.blitz.state().actions);
        let mut requests = Vec::new();
        for action in actions {
            match action {
                Action::Open(id) => {
                    self.click(ctx, id);
                    // Should it fail, the main window says why.
                    self.blitz_opened = Some(self.backend.now());
                    requests.push(BlitzRequest::Hide);
                }
                Action::Show(id) => {
                    self.click(ctx, id);
                    requests.extend([BlitzRequest::Hide, BlitzRequest::ShowMain]);
                }
                Action::UpdateAll => self.update_all(),
                Action::MainWindow => requests.extend([BlitzRequest::Hide, BlitzRequest::ShowMain]),
                Action::Settings => {
                    self.dialog = Some(Dialog::Settings);
                    requests.extend([BlitzRequest::Hide, BlitzRequest::ShowMain]);
                }
                Action::Close => requests.push(BlitzRequest::Hide),
            }
        }
        if std::mem::take(&mut self.blitz_failed) {
            requests.push(BlitzRequest::ShowMain);
        }
        requests
    }

    fn blitz_shown(&self) -> Shown {
        let listed: Vec<(&AppEntry, AppStatus)> =
            self.entries.iter().filter(|e| self.in_filter(e, Filter::All)).map(|e| (e, e.status(self.platform, self.caps.manage_apps))).collect();
        let apps = listed
            .iter()
            .map(|(e, status)| {
                let look = match (e.job, status) {
                    (Some(phase), _) if e.installed.is_none() => Look::Arriving(Job::of(phase).fraction),
                    (_, AppStatus::UpdateAvailable) => Look::Update,
                    (_, status) if status.is_installed() || *status == AppStatus::Checking => Look::Ready,
                    _ => Look::Missing,
                };
                (e.app, look)
            })
            .collect();

        let jobs: Vec<(&AppEntry, JobPhase)> = self.entries.iter().filter_map(|e| Some((e, e.job?))).collect();
        let waiting: Vec<&AppEntry> = self.entries.iter().filter(|e| self.in_filter(e, Filter::Updates) && e.job.is_none()).collect();
        let front = jobs.iter().find(|(_, phase)| matches!(phase, JobPhase::Downloading { .. })).or_else(|| jobs.first());
        let card = if let Some((entry, phase)) = front {
            let Job { fraction, text } = Job::of(*phase);
            Card::Job { title: job_title(entry, *phase), text, fraction }
        } else if let Some(LicenseStatus::TrialEnded | LicenseStatus::Unlicensed) = self.standing {
            let why = if self.standing == Some(LicenseStatus::TrialEnded) {
                tl!("Your free trial on this computer has ended.")
            } else {
                tl!("Start the free trial or enter your license key to install apps.")
            };
            Card::Locked(why.to_string())
        } else if waiting.is_empty() {
            Card::None
        } else {
            Card::Updates {
                title: tn(waiting.len() as u64, "{n} update is ready", "{n} updates are ready"),
                names: name_list(waiting.iter().map(|e| e.app.name)),
            }
        };

        let any = listed.iter().any(|(_, status)| status.is_installed());
        let fine = any && waiting.is_empty() && !self.checking && self.settings.last_check.is_some();
        let foot = if self.checking {
            tl!("Checking for updates…").to_string()
        } else if fine {
            (if jobs.is_empty() { tl!("All apps are up to date") } else { tl!("All other apps are up to date") }).to_string()
        } else if !waiting.is_empty() && !jobs.is_empty() {
            tn(waiting.len() as u64, "{n} update is ready", "{n} updates are ready")
        } else {
            crate::app::SUITE_NAME.to_string()
        };
        Shown { apps, card, foot, fine }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_stay_among_the_apps() {
        // Fourteen apps: three rows of four and two more.
        assert_eq!(step(0, 14, Key::ArrowLeft), 0);
        assert_eq!(step(13, 14, Key::ArrowRight), 13);
        assert_eq!(step(2, 14, Key::ArrowUp), 2);
        assert_eq!(step(1, 14, Key::ArrowDown), 5);
        assert_eq!(step(9, 14, Key::ArrowDown), 13);
        assert_eq!(step(11, 14, Key::ArrowDown), 13, "the last row is shorter");
        assert_eq!(step(12, 14, Key::ArrowDown), 12);
        assert_eq!(step(0, 0, Key::ArrowRight), 0);
    }

    #[test]
    fn the_window_is_as_tall_as_its_apps() {
        assert_eq!(height(13, false), height(16, false));
        assert!(height(17, false) > height(16, false));
        assert!(height(14, true) > height(14, false));
        // It fits a small laptop's screen with its menu bar.
        assert!(height(16, true) < 740.0, "{}", height(16, true));
    }
}
