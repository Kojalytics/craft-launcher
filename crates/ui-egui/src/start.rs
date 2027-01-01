//! The start page: a big coloured tile for each office app, a row of icons for photo, graphics,
//! video and sound, and a dark bar for what is being installed or waiting to be.
//!
//! A click opens an app, or installs it where it is missing. Everything else an app can do is in
//! its "…" menu, which a right click opens too.

use artcraft_launcher_core::details::AppDetails;
use artcraft_launcher_core::protocol::{Command, JobPhase};
use artcraft_launcher_core::status::AppStatus;
use artcraft_launcher_core::{AppGroup, CraftApp};
use egui::{Align2, Color32, CornerRadius, Id, Rect, Response, Sense, Ui, pos2, vec2};

use crate::app::LauncherUi;
use crate::i18n::{current, fmt, tn, tr_ctx};
use crate::icons::Icon;
use crate::model::AppEntry;
use crate::paint;
use crate::settings::{Filter, ViewMode};
use crate::theme::{self, Tokens};
use crate::views::Primary;
use crate::widgets::{self, Kind};

/// Height of the dark bar, and the page between it and the footer.
pub(crate) const BAR_H: f32 = 72.0;
pub(crate) const BAR_GAP: f32 = 10.0;

const TILE_GAP: f32 = 16.0;
/// A tile is never narrower: they wrap onto a second row instead.
const TILE_MIN_W: f32 = 168.0;
const TILE_MIN_H: f32 = 196.0;
const TILE_MAX_H: f32 = 340.0;
/// On a wide window tiles grow with their width, up to this tall.
const TILE_LARGE_H: f32 = 450.0;
/// The size the tiles are drawn for; text and marks shrink with smaller ones.
const TILE_DESIGN_H: f32 = 326.0;

const ICON_MAX: f32 = 98.0;
/// The same on a wide window (the pictures are 256 px wide: sharp up to here on a fine screen).
const ICON_LARGE: f32 = 126.0;
/// An icon's cell is never narrower than this.
const CELL_MIN_W: f32 = 104.0;
/// From an icon to its name, and the name's own line.
const ICON_NAME_GAP: f32 = 8.0;
const ICON_NAME_H: f32 = 20.0;
const ICON_ROW_GAP: f32 = 20.0;

/// How long after a click the app counts as starting.
const LAUNCH_SECS: f64 = 2.5;

/// The page's margin left and right.
pub(crate) fn page_pad(width: f32) -> f32 {
    if width < 900.0 { 24.0 } else { 44.0 }
}

/// How a job stands, short: how far it is (where that is known) and in words.
pub(crate) struct Job {
    pub fraction: Option<f32>,
    pub text: String,
}

impl Job {
    pub(crate) fn of(phase: JobPhase) -> Self {
        let (fraction, text) = match phase {
            JobPhase::Downloading { done, total } | JobPhase::Reconnecting { done, total } if total > 0 => {
                let f = (done as f32 / total as f32).clamp(0.0, 1.0);
                (Some(f), percent(f))
            }
            JobPhase::Downloading { .. } => (None, tl!("Downloading…").to_string()),
            JobPhase::Reconnecting { .. } => (None, tl!("Reconnecting…").to_string()),
            JobPhase::Verifying => (None, tl!("Verifying…").to_string()),
            JobPhase::Waiting => (None, tl!("Waiting…").to_string()),
            JobPhase::Installing => (None, tl!("Installing…").to_string()),
            JobPhase::Removing => (None, tl!("Removing…").to_string()),
        };
        Self { fraction, text }
    }

    /// The filled part of its bar; it runs along where nobody knows how far the work is.
    pub(crate) fn span(&self, ui: &Ui) -> std::ops::RangeInclusive<f32> {
        self.fraction.map_or_else(|| paint::running(ui), |f| 0.0..=f)
    }
}

/// "64%", with a space where the language puts one.
fn percent(fraction: f32) -> String {
    fmt(tl!("{n}%"), &[("n", &format!("{:.0}", fraction * 100.0))])
}

/// "Koja Tables is being updated" and the like.
pub(crate) fn job_title(entry: &AppEntry, phase: JobPhase) -> String {
    let name = [("name", entry.app.name)];
    match phase {
        JobPhase::Removing => fmt(tl!("Removing {name}"), &name),
        _ if entry.installed.is_some() => fmt(tl!("Updating {name}"), &name),
        _ => fmt(tl!("Installing {name}"), &name),
    }
}

/// "Koja Tables, Koja Mail and Koja Video".
pub(crate) fn name_list<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    let names: Vec<&str> = names.into_iter().collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => fmt(tl!("{a} and {b}"), &[("a", &rest.join(", ")), ("b", last)]),
        _ => names.concat(),
    }
}

/// What an office app is for, in the few words its tile has room for.
fn tile_line(app: &CraftApp) -> &'static str {
    match app.id {
        "wordcraft" => tl!("Texts and letters"),
        "gridcraft" => tl!("Tables and sums"),
        "deckcraft" => tl!("Presentations"),
        "mailcraft" => tl!("Email and calendar"),
        "pdfcraft" => tl!("Read and edit"),
        _ => tr_ctx(current(), app.id, app.tagline),
    }
}

/// The big letter on an app's tile: its first one, or all of an abbreviation (PDF).
fn tile_letter(app: &CraftApp) -> &'static str {
    let word = widgets::word(app);
    let first = word.chars().next().map_or(0, char::len_utf8);
    if word.chars().all(char::is_uppercase) { word } else { word.get(..first).unwrap_or(word) }
}

/// Splits `n` things into rows of at most `cols`, as evenly as they go.
fn rows_of(n: usize, cols: usize) -> Vec<usize> {
    let rows = n.div_ceil(cols.max(1));
    (0..rows).map(|row| n / rows + usize::from(row < n % rows)).collect()
}

impl LauncherUi {
    /// The bar's place is kept free only while it says something.
    pub(crate) fn bar_shown(&self) -> bool {
        self.settings.view == ViewMode::Grid
            && (self.entries.iter().any(|e| e.job.is_some()) || (self.caps.manage_apps && self.count(Filter::Updates) > 0))
    }

    /// The start page within `bottom`, the lowest point in view: the tiles take the height the
    /// rest leaves.
    pub(crate) fn start_page(&mut self, ui: &mut Ui, bottom: f32) {
        let t = Tokens::get(ui.ctx());
        let width = ui.available_width();
        if !self.search.trim().is_empty() {
            self.found(ui);
            return;
        }
        let (mut office, mut studio) = (Vec::new(), Vec::new());
        for e in self.entries.iter().filter(|e| self.in_filter(e, Filter::All)) {
            match e.app.group {
                AppGroup::Office => office.push(e.app.id),
                AppGroup::Studio => studio.push(e.app.id),
            }
        }
        let size = (width * 0.039).clamp(28.0, 47.0);
        ui.add_space(size * 0.3);
        ui.add(egui::Label::new(widgets::heading(tl!("Where do you want to start?"), size, t.ink_strong)).selectable(false));
        ui.add_space(size * 0.42);

        let cell_cols = ((width / CELL_MIN_W).floor() as usize).max(1);
        let cells = rows_of(studio.len(), cell_cols);
        let cell_w = width / cells.first().copied().unwrap_or(1).max(1) as f32;
        let tile_cols = (((width + TILE_GAP) / (TILE_MIN_W + TILE_GAP)).floor() as usize).max(1);
        let tiles = rows_of(office.len(), tile_cols);
        // A very large window gets larger icons and tiles instead of empty space.
        let studio_height = |icon: f32| 88.0 + cells.len() as f32 * (icon + ICON_NAME_GAP + ICON_NAME_H + ICON_ROW_GAP);
        let spare = bottom - ui.cursor().top() - studio_height(ICON_MAX) - tiles.len() as f32 * TILE_MAX_H;
        let icon = (cell_w * 0.74).clamp(60.0, egui::lerp(ICON_MAX..=ICON_LARGE, (spare / 200.0).clamp(0.0, 1.0)));
        let studio_h = if studio.is_empty() { 0.0 } else { studio_height(icon) };
        if !tiles.is_empty() {
            let rows = tiles.len() as f32;
            let left = bottom - ui.cursor().top() - studio_h;
            let tile_w = (width + TILE_GAP) / tiles[0] as f32 - TILE_GAP;
            let tile_max = (tile_w * 1.3).clamp(TILE_MAX_H, TILE_LARGE_H);
            let h = ((left - (rows - 1.0) * TILE_GAP) / rows).clamp(TILE_MIN_H, tile_max).round();
            let mut ids = office.iter();
            for (row, n) in tiles.iter().enumerate() {
                if row > 0 {
                    ui.add_space(TILE_GAP);
                }
                let (area, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
                let w = (width - (*n as f32 - 1.0) * TILE_GAP) / *n as f32;
                let row_ids: Vec<&'static str> = ids.by_ref().take(*n).copied().collect();
                // Names stand on one line across the row, also where one app needs two lines under it.
                let style = TileText::new(w, h);
                let lines = row_ids
                    .iter()
                    .filter_map(|id| self.entry(id))
                    .map(|e| style.about(ui, tile_line(e.app), w).rows.len())
                    .max()
                    .unwrap_or(1);
                for (i, id) in row_ids.into_iter().enumerate() {
                    let min = area.min + vec2(i as f32 * (w + TILE_GAP), 0.0);
                    self.tile(ui, id, Rect::from_min_size(min, vec2(w, h)), &style, lines);
                }
            }
        }

        if !studio.is_empty() {
            ui.add_space(30.0);
            let heading = egui::RichText::new(tl!("Photo, graphics, video and sound")).size(18.0).family(theme::semibold()).color(t.ink_strong);
            ui.add(egui::Label::new(heading.extra_letter_spacing(-0.18)).selectable(false));
            ui.add_space(18.0);
            self.icon_rows(ui, &studio, &cells, cell_w, icon, None);
        }
    }

    /// The apps a search finds, the first one marked: Enter opens it.
    fn found(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        let ids: Vec<&'static str> =
            self.entries.iter().filter(|e| self.in_filter(e, Filter::All) && e.matches(&self.search)).map(|e| e.app.id).collect();
        ui.add_space(16.0);
        let Some(first) = ids.first().copied() else {
            ui.add_space(64.0);
            ui.vertical_centered(|ui| ui.label(widgets::heading(tl!("No apps match"), 24.0, t.muted)));
            return;
        };
        if self.search_entered {
            self.search_entered = false;
            self.search.clear();
            self.click(ui.ctx(), first);
            return;
        }
        let width = ui.available_width();
        let cols = ((width / 142.0).floor() as usize).max(1);
        let rows: Vec<usize> = ids.chunks(cols).map(<[_]>::len).collect();
        self.icon_rows(ui, &ids, &rows, width / cols as f32, ICON_MAX, Some(first));
    }

    fn icon_rows(&mut self, ui: &mut Ui, ids: &[&'static str], rows: &[usize], cell_w: f32, icon: f32, marked: Option<&str>) {
        let mut rest = ids.iter();
        for n in rows {
            let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), icon + ICON_NAME_GAP + ICON_NAME_H), Sense::hover());
            for (i, id) in rest.by_ref().take(*n).enumerate() {
                let cell = Rect::from_min_size(area.min + vec2(i as f32 * cell_w, 0.0), vec2(cell_w, area.height()));
                self.icon_cell(ui, id, cell, icon, marked == Some(*id));
            }
            ui.add_space(ICON_ROW_GAP);
        }
    }

    // ---- one app -------------------------------------------------------------------------

    fn tile(&mut self, ui: &mut Ui, id: &str, rect: Rect, style: &TileText, lines: usize) {
        let Some(entry) = self.entry(id).cloned() else { return };
        let app = entry.app;
        let status = entry.status(self.platform, self.caps.manage_apps);
        let (main, more, lift) = self.surface(ui, &entry, &status, rect, rect.right_top() + vec2(-46.0, 12.0), 34.0);
        let rect = rect.translate(vec2(0.0, -4.0 * lift));
        if lift > 0.0 {
            ui.painter().add(theme::tile_glow(app, lift).as_shape(rect, theme::R_TILE));
        }
        paint::tile(ui, app, rect, 1.0);
        let white = theme::on_tile(1.0);

        let letter = tile_letter(app);
        let size = if letter.chars().count() > 1 { 66.0 } else { 104.0 } * style.scale;
        let galley = widgets::line(ui, letter, size, theme::letter(), -0.03 * size, white, f32::INFINITY);
        // By the letter itself, not its line: the same space above every one, and at its left.
        let middle = rect.top() + 60.0 * style.scale + 4.0;
        let at = pos2(rect.left() + style.pad - galley.mesh_bounds.left(), middle - galley.mesh_bounds.center().y);
        ui.painter().galley(at, galley, white);

        let about = style.about(ui, tile_line(app), rect.width());
        let about_top = rect.bottom() - ABOUT_BOTTOM - style.about_h * lines as f32;
        ui.painter().galley(pos2(rect.left() + style.pad, about_top), about, white);
        let name = widgets::line(ui, widgets::word(app), style.name, theme::display(), -0.02 * style.name, white, rect.width() - 2.0 * style.pad);
        let name_top = about_top - name.size().y - 5.0;
        ui.painter().galley(pos2(rect.left() + style.pad, name_top), name, white);

        if let Some(phase) = entry.job {
            let job = Job::of(phase);
            paint::tile_progress(ui, rect, job.span(ui));
            let text = widgets::line(ui, &job.text, 14.0, theme::semibold(), 0.0, white, rect.width() - 2.0 * style.pad);
            ui.painter().galley(pos2(rect.left() + style.pad, name_top - text.size().y - 8.0), text, white);
        } else {
            if let Some(p) = entry.paused.filter(|p| p.total > 0) {
                paint::tile_progress(ui, rect, 0.0..=(p.done as f32 / p.total as f32));
            }
            if let Some((word, full)) = self.pill(&entry, &status) {
                self.pill_button(ui, &entry, &status, pos2(rect.left() + style.pad, name_top - 8.0), &word, &full);
            }
        }
        if self.starting(ui, id) {
            let at = Rect::from_center_size(rect.right_top() + vec2(-29.0, 29.0), vec2(22.0, 22.0));
            egui::Spinner::new().size(22.0).color(white).paint_at(ui, at);
        } else if more.hovered() || more.has_focus() || main.hovered() || menu_open(ui, &more) {
            let at = more.rect.translate(vec2(0.0, -4.0 * lift));
            ui.painter().rect_filled(at, theme::R_CONTROL, theme::tile_shade(if more.hovered() { 0.34 } else { 0.18 }));
            Icon::More.paint(ui, at, 18.0, white);
        }
        widgets::focus_ring(ui, &main, theme::R_TILE);
    }

    fn icon_cell(&mut self, ui: &mut Ui, id: &str, cell: Rect, icon: f32, marked: bool) {
        let Some(entry) = self.entry(id).cloned() else { return };
        let t = Tokens::get(ui.ctx());
        let app = entry.app;
        let status = entry.status(self.platform, self.caps.manage_apps);
        let at = Rect::from_min_size(pos2(cell.center().x - icon / 2.0, cell.top()), vec2(icon, icon));
        // The icon and its name, not the space between two icons.
        let hit = at.expand2(vec2(((cell.width() - icon) / 2.0).min(10.0), 0.0)).with_max_y(cell.bottom());
        let (main, more, lift) = self.surface(ui, &entry, &status, hit, at.right_top() + vec2(-20.0, -6.0), 26.0);
        if marked {
            ui.painter().rect_filled(hit.expand(8.0), theme::R_CARD, t.sunken);
        }
        let painted = at.translate(vec2(0.0, -3.0 * lift));
        let here = status.is_installed() || !self.caps.manage_apps;
        let fading = !here || entry.job.is_some();
        if let Some(source) = crate::icons::app(app.id) {
            let image = egui::Image::new(source).tint(Color32::WHITE.gamma_multiply(if fading { 0.32 } else { 1.0 }));
            image.paint_at(ui, painted);
        }
        let middle = painted.translate(vec2(0.0, icon * 0.02));
        if let Some(phase) = entry.job {
            let job = Job::of(phase);
            let bar = Rect::from_center_size(middle.center() + vec2(0.0, 8.0), vec2(icon * 0.62, 8.0));
            paint::progress(ui.painter(), bar, job.span(ui), t.line_strong, t.accent_ink);
            if let Some(f) = job.fraction {
                let percent = widgets::line(ui, &percent(f), 14.0, theme::semibold(), 0.0, t.ink_strong, icon);
                widgets::paint_centred(ui, Rect::from_center_size(middle.center() - vec2(0.0, 8.0), vec2(icon, 18.0)), percent, t.ink_strong);
            }
        } else if let Some(p) = entry.paused {
            Icon::Pause.paint(ui, middle.translate(vec2(0.0, -icon * 0.08)), icon * 0.3, t.ink_strong);
            if p.total > 0 {
                let bar = Rect::from_center_size(middle.center() + vec2(0.0, icon * 0.2), vec2(icon * 0.62, 7.0));
                paint::progress(ui.painter(), bar, 0.0..=(p.done as f32 / p.total as f32), t.line_strong, t.accent_ink);
            }
        } else if self.starting(ui, id) {
            egui::Spinner::new().size(icon * 0.34).color(t.ink_strong).paint_at(ui, Rect::from_center_size(middle.center(), vec2(icon, icon) * 0.34));
        } else if !here && matches!(status, AppStatus::Available) {
            Icon::Download.paint(ui, middle, icon * 0.35, t.ink_strong);
        } else if status == AppStatus::UpdateAvailable {
            // A violet dot on the icon's corner; the bar below says what it means.
            let dot = Rect::from_center_size(painted.left_top() + vec2(6.0, 6.0), vec2(26.0, 26.0));
            ui.painter().circle(dot.center(), 13.0, t.accent, egui::Stroke::new(3.0, t.bg));
            Icon::Download.paint(ui, dot, 13.0, Color32::WHITE);
        }
        let color = if here { t.ink_strong } else { t.muted };
        let name = widgets::line(ui, widgets::word(app), 15.0, theme::semibold(), -0.1, color, cell.width());
        widgets::paint_centred(ui, Rect::from_min_max(pos2(cell.left(), at.bottom() + ICON_NAME_GAP), cell.max), name, color);

        if more.hovered() || more.has_focus() || main.hovered() || menu_open(ui, &more) {
            let center = more.rect.center() + vec2(0.0, -3.0 * lift);
            ui.painter().circle(center, 13.0, if more.hovered() { t.accent } else { t.bar }, egui::Stroke::new(2.0, t.bg));
            Icon::More.paint(ui, Rect::from_center_size(center, vec2(26.0, 26.0)), 14.0, t.bar_ink);
        }
        widgets::focus_ring(ui, &main, theme::R_CARD);
    }

    /// An app's clickable surface `rect` with its "…" button at `more_at`, both with the menu.
    /// Returns their responses and how far the surface has risen under the pointer (0 to 1).
    fn surface(&mut self, ui: &mut Ui, entry: &AppEntry, status: &AppStatus, rect: Rect, more_at: egui::Pos2, more: f32) -> (Response, Response, f32) {
        let id = entry.app.id;
        let main = ui.interact(rect, ui.id().with(("app", id)), Sense::click());
        let more = ui.interact(Rect::from_min_size(more_at, vec2(more, more)), ui.id().with(("app-more", id)), Sense::click());
        let time = if self.reduce_motion { 0.0 } else { 0.16 };
        let lift = ui.ctx().animate_bool_with_time(ui.id().with(("app-lift", id)), main.hovered() || more.hovered(), time);
        let label = format!("{}, {}", entry.app.name, self.click_label(entry, status));
        main.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
        more.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{} …", entry.app.name)));
        let main = main.on_hover_cursor(egui::CursorIcon::PointingHand);
        if main.clicked() {
            self.click(ui.ctx(), id);
        }
        widgets::menu_under(&more, |ui| self.start_menu(ui, entry, status));
        widgets::context_menu(&main, |ui| self.start_menu(ui, entry, status));
        let tip = format!("{}\n{}", tr_ctx(current(), id, entry.app.tagline), crate::views::version_line(entry, status));
        (main.on_hover_text(tip.trim_end()), more.on_hover_cursor(egui::CursorIcon::PointingHand), lift)
    }

    /// What a click on an app does, in a word.
    pub(crate) fn click_label(&self, entry: &AppEntry, status: &AppStatus) -> String {
        if let Some(phase) = entry.job {
            return Job::of(phase).text;
        }
        if self.caps.manage_apps && status.is_installed() {
            return tl!("Open").to_string();
        }
        match self.pill(entry, status) {
            Some((_, full)) => full,
            None => match self.primary_action(entry, status) {
                Primary::Unavailable(why) => why.to_string(),
                _ => tl!("Open").to_string(),
            },
        }
    }

    /// A click on an app: opens it, installs it where it is missing, or shows its page while
    /// there is nothing to start.
    pub(crate) fn click(&mut self, ctx: &egui::Context, id: &str) {
        let Some(entry) = self.entry(id).cloned() else { return };
        let status = entry.status(self.platform, self.caps.manage_apps);
        let page = |ui: &mut Self| {
            if AppDetails::by_id(id).is_some() {
                ui.detail = Some(id.to_string());
            }
        };
        if entry.job.is_some() {
            page(self);
        } else if self.caps.manage_apps && status.is_installed() {
            self.send(Command::Launch { app: id.to_string() });
            self.launched = Some((id.to_string(), ctx.input(|i| i.time) + LAUNCH_SECS));
        } else {
            match self.primary_action(&entry, &status) {
                Primary::Install | Primary::Retry(_) | Primary::Update(_) => self.install_app(id),
                Primary::Open => self.send(Command::Launch { app: id.to_string() }),
                Primary::Download(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
                Primary::Unavailable(_) => page(self),
            }
        }
    }

    /// Whether the app was just opened and is probably still starting.
    fn starting(&self, ui: &Ui, id: &str) -> bool {
        let now = ui.input(|i| i.time);
        self.launched.as_ref().is_some_and(|(app, until)| app == id && now < *until)
    }

    /// The button on a tile for what is not simply opening the app: a word, and the same in full.
    fn pill(&self, entry: &AppEntry, status: &AppStatus) -> Option<(String, String)> {
        let word = |w: &str| (w.to_string(), w.to_string());
        if entry.paused.is_some() && self.caps.manage_apps {
            return Some((tl!("Resume").to_string(), tl!("Resume download").to_string()));
        }
        match self.primary_action(entry, status) {
            Primary::Install => Some(word(tl!("Install"))),
            Primary::Retry(full) => Some((tl!("Install").to_string(), full)),
            Primary::Update(v) => Some((tl!("Update").to_string(), fmt(tl!("Update to {v}"), &[("v", &v)]))),
            Primary::Download(_) => Some(word(tl!("Download"))),
            Primary::Open | Primary::Unavailable(_) => None,
        }
    }

    /// The pill, standing on `at`.
    fn pill_button(&mut self, ui: &mut Ui, entry: &AppEntry, status: &AppStatus, at: egui::Pos2, word: &str, full: &str) {
        let deep = theme::rgb(entry.app.deep);
        let galley = widgets::line(ui, word, 13.5, theme::semibold(), 0.0, deep, f32::INFINITY);
        let size = galley.size() + vec2(26.0, 12.0);
        let rect = Align2::LEFT_BOTTOM.anchor_size(at, size);
        let resp = ui.interact(rect, ui.id().with(("app-pill", entry.app.id)), Sense::click());
        ui.painter().rect_filled(rect, theme::R_PILL, theme::on_tile(if resp.hovered() { 1.0 } else { 0.92 }));
        widgets::paint_centred(ui, rect, galley, deep);
        widgets::focus_ring(ui, &resp, theme::R_PILL);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, full));
        if resp.on_hover_text(full).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            match self.primary_action(entry, status) {
                Primary::Download(url) => ui.ctx().open_url(egui::OpenUrl::new_tab(url)),
                _ => self.install_app(entry.app.id),
            }
        }
    }

    /// Everything about an app, for its "…" button and a right click.
    fn start_menu(&mut self, ui: &mut Ui, entry: &AppEntry, status: &AppStatus) {
        let id = entry.app.id.to_string();
        if let Some(phase) = entry.job {
            let downloading = matches!(phase, JobPhase::Downloading { .. } | JobPhase::Reconnecting { .. });
            if downloading && ui.button(tl!("Pause download")).clicked() {
                self.send(Command::Pause { app: id.clone() });
                ui.close();
            }
            if (downloading || phase == JobPhase::Waiting)
                && ui.button(if downloading { tl!("Cancel download") } else { tl!("Cancel") }).clicked()
            {
                self.send(Command::Cancel { app: id.clone() });
                ui.close();
            }
        } else if let Some((_, full)) = self.pill(entry, status)
            && self.caps.manage_apps
        {
            if ui.button(full).clicked() {
                self.install_app(&id);
                ui.close();
            }
            if entry.paused.is_some() && ui.button(tl!("Discard download")).clicked() {
                self.send(Command::Cancel { app: id.clone() });
                ui.close();
            }
        }
        if AppDetails::by_id(&id).is_some() && ui.button(fmt(tl!("{name} details"), &[("name", entry.app.name)])).clicked() {
            self.detail = Some(id);
            ui.close();
        }
        self.menu_items(ui, entry, status, true);
    }

    // ---- the bar -------------------------------------------------------------------------

    /// The dark bar: the download or install that is running, or the updates that are waiting.
    pub(crate) fn bar(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, CornerRadius::same(20), t.bar);
        let symbol = Rect::from_min_size(rect.min + vec2(20.0, 0.0), vec2(26.0, rect.height()));
        let text_left = symbol.right() + 14.0;

        let jobs: Vec<AppEntry> = self.entries.iter().filter(|e| e.job.is_some()).cloned().collect();
        // The one that is loading, rather than one that waits for it.
        let front = jobs.iter().find(|e| matches!(e.job, Some(JobPhase::Downloading { .. }))).or_else(|| jobs.first());
        if let Some(entry) = front
            && let Some(phase) = entry.job
        {
            let job = Job::of(phase);
            let id = entry.app.id;
            if let Some(source) = crate::icons::app(id) {
                egui::Image::new(source).paint_at(ui, Rect::from_center_size(symbol.center(), vec2(36.0, 36.0)));
            }
            let mut right = rect.right() - 16.0;
            let downloading = matches!(phase, JobPhase::Downloading { .. } | JobPhase::Reconnecting { .. });
            if downloading || phase == JobPhase::Waiting {
                let tip = if downloading { tl!("Cancel download") } else { tl!("Cancel") };
                if bar_button(ui, Icon::Close, tip, &mut right, rect).clicked() {
                    self.send(Command::Cancel { app: id.to_string() });
                }
            }
            if downloading && bar_button(ui, Icon::Pause, tl!("Pause download"), &mut right, rect).clicked() {
                self.send(Command::Pause { app: id.to_string() });
            }
            let amount = match phase {
                JobPhase::Downloading { done, total } | JobPhase::Reconnecting { done, total } if total > 0 => {
                    fmt(tl!("{done} of {total}"), &[("done", &widgets::human_bytes(done)), ("total", &widgets::human_bytes(total))])
                }
                _ => String::new(),
            };
            let others = name_list(jobs.iter().filter(|e| e.app.id != id).map(|e| e.app.name));
            let second = match (amount.is_empty(), others.is_empty()) {
                (false, false) => format!("{amount}  ·  + {others}"),
                (true, false) => format!("+ {others}"),
                (_, true) => amount,
            };
            let width = ((right - text_left) * 0.46).clamp(90.0, 440.0);
            let bar = Rect::from_center_size(pos2(right - 12.0 - width / 2.0, rect.center().y), vec2(width, 9.0));
            let percent = widgets::line(ui, &job.text, 14.5, theme::semibold(), 0.0, t.bar_ink, 160.0);
            let percent_at = pos2(bar.left() - 16.0 - percent.size().x, rect.center().y - percent.size().y / 2.0);
            paint::progress(ui.painter(), bar, job.span(ui), t.bar_line, t.bar_accent);
            ui.painter().galley(percent_at, percent, t.bar_ink);
            let text = Rect::from_min_max(pos2(text_left + 6.0, rect.top()), pos2(percent_at.x - 16.0, rect.bottom()));
            bar_text(ui, text, &job_title(entry, phase), &second);
            return;
        }

        let waiting: Vec<&'static CraftApp> = self.entries.iter().filter(|e| self.in_filter(e, Filter::Updates)).map(|e| e.app).collect();
        Icon::Download.paint(ui, symbol, 22.0, t.bar_ink);
        let label = tl!("Update now");
        let size = vec2(widgets::button_width(ui, label, 0.0) + 22.0, 46.0);
        let at = Rect::from_min_size(pos2(rect.right() - 14.0 - size.x, rect.center().y - size.y / 2.0), size);
        let resp = ui.interact(at, ui.id().with("update-all"), Sense::click());
        if widgets::paint_button(ui, label, Kind::Accent, at, resp).clicked() {
            self.update_all();
        }
        let text = Rect::from_min_max(pos2(text_left, rect.top()), pos2(at.left() - 16.0, rect.bottom()));
        let n = waiting.len();
        bar_text(ui, text, &tn(n as u64, "{n} update is ready", "{n} updates are ready"), &name_list(waiting.iter().map(|a| a.name)));
    }
}

/// Two lines in the bar, the second one quieter; both cut short where there is no room.
fn bar_text(ui: &mut Ui, rect: Rect, first: &str, second: &str) {
    let t = Tokens::get(ui.ctx());
    let one = widgets::line(ui, first, 16.0, theme::semibold(), -0.1, t.bar_ink, rect.width());
    let two = (!second.is_empty()).then(|| widgets::line(ui, second, 14.0, theme::medium(), 0.0, t.bar_muted, rect.width()));
    let height = one.size().y + two.as_ref().map_or(0.0, |g| g.size().y + 1.0);
    let top = rect.center().y - height / 2.0;
    let below = top + one.size().y + 1.0;
    ui.painter().galley(pos2(rect.left(), top), one, t.bar_ink);
    if let Some(two) = two {
        ui.painter().galley(pos2(rect.left(), below), two, t.bar_muted);
    }
    let all = if second.is_empty() { first.to_string() } else { format!("{first}: {second}") };
    let resp = ui.interact(rect, ui.id().with("bar-text"), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &all));
}

/// A square button on the bar, left of `right`, which moves on to the button's own left.
fn bar_button(ui: &mut Ui, icon: Icon, tip: &str, right: &mut f32, bar: Rect) -> Response {
    let t = Tokens::get(ui.ctx());
    let rect = Rect::from_min_size(pos2(*right - 40.0, bar.center().y - 20.0), vec2(40.0, 40.0));
    *right = rect.left() - 8.0;
    let resp = ui.interact(rect, Id::new(("bar-button", tip)), Sense::click());
    ui.painter().rect_filled(rect, theme::R_CONTROL, if resp.hovered() { t.accent } else { t.bar_line });
    icon.paint(ui, rect, 18.0, t.bar_ink);
    widgets::focus_ring(ui, &resp, theme::R_CONTROL);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
    resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn menu_open(ui: &Ui, button: &Response) -> bool {
    egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(button))
}

/// From the words under a tile's name to its bottom edge.
const ABOUT_BOTTOM: f32 = 21.0;

/// The sizes of a tile's text, for its width and height.
struct TileText {
    h: f32,
    scale: f32,
    pad: f32,
    name: f32,
    about: f32,
    about_h: f32,
}

impl TileText {
    fn new(w: f32, h: f32) -> Self {
        let scale = (h / TILE_DESIGN_H).min(w / 190.0).clamp(0.6, 1.1);
        let small = w < 212.0;
        let about = if small { 13.0 } else { 14.5 };
        Self { h, scale, pad: if small { 18.0 } else { 22.0 }, name: if small { 22.0 } else { 25.0 }, about, about_h: (about * 1.22_f32).round() }
    }

    /// The words under the name, clear of the white stroke: on two lines if need be.
    fn about(&self, ui: &Ui, text: &str, w: f32) -> std::sync::Arc<egui::Galley> {
        let color = theme::on_tile(0.92);
        let format = egui::TextFormat {
            font_id: egui::FontId::new(self.about, theme::medium()),
            color,
            line_height: Some(self.about_h),
            ..Default::default()
        };
        let layout = |lines: usize| {
            let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format.clone());
            // The stroke leans away from the text: a single line, lower down, has more room.
            let up = ABOUT_BOTTOM + self.about_h * (lines as f32 - 0.5);
            job.wrap.max_width = (paint::slash_left(w, self.h, up) - self.pad - 5.0).max(60.0);
            job.wrap.max_rows = 2;
            ui.painter().layout_job(job)
        };
        let one = layout(1);
        if one.rows.len() > 1 { layout(2) } else { one }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use artcraft_launcher_core::SUITE;

    #[test]
    fn rows_are_even_and_hold_everything() {
        assert_eq!(rows_of(5, 6), [5]);
        assert_eq!(rows_of(5, 4), [3, 2]);
        assert_eq!(rows_of(9, 4), [3, 3, 3]);
        assert_eq!(rows_of(6, 1), [1; 6]);
        assert!(rows_of(0, 3).is_empty());
        for n in 1..20 {
            for cols in 1..20 {
                let rows = rows_of(n, cols);
                assert_eq!(rows.iter().sum::<usize>(), n);
                assert!(rows.iter().all(|r| *r <= cols), "{n} in {cols}: {rows:?}");
            }
        }
    }

    #[test]
    fn every_office_app_has_a_letter_and_a_line() {
        let letters: Vec<&str> = SUITE.iter().filter(|a| a.group == AppGroup::Office).map(tile_letter).collect();
        assert_eq!(letters, ["W", "T", "P", "M", "PDF"]);
        for app in SUITE.iter().filter(|a| a.group == AppGroup::Office) {
            assert!(tile_line(app).chars().count() < 24, "{}", tile_line(app));
        }
    }

    #[test]
    fn names_are_joined_like_a_sentence() {
        assert_eq!(name_list([]), "");
        assert_eq!(name_list(["Koja Write"]), "Koja Write");
        assert_eq!(name_list(["Koja Write", "Koja Mail"]), "Koja Write and Koja Mail");
        assert_eq!(name_list(["A", "B", "C"]), "A, B and C");
    }
}
