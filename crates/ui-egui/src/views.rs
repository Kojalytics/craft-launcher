//! The header, the notices under it, the footer and the list of all apps; what an app's buttons
//! and menu do. The start page is in `start.rs`.

use artcraft_launcher_core::details::AppDetails;
use artcraft_launcher_core::platform::pick_asset;
use artcraft_launcher_core::protocol::{Command, JobPhase, LicenseStatus};
use artcraft_launcher_core::status::AppStatus;
use artcraft_launcher_core::time;
use egui::{Color32, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

use crate::app::{Dialog, LauncherUi, TitleBar};
use crate::i18n::{current, fmt, t, tn, tr_ctx};
use crate::icons::Icon;
use crate::model::{self, AppEntry};
use crate::settings::{Filter, SortKey, ViewMode};
use crate::theme::{self, Tokens, rgb, tint};
use crate::widgets::{self, Cell, Kind};

/// Translate a relative timestamp ("just now", "5 min ago", …) into the current language.
fn ago_text(secs: i64, now: i64) -> String {
    match time::ago_kind(secs, now) {
        time::TimeAgo::JustNow => t("just now").to_string(),
        time::TimeAgo::Minutes(n) => tn(n, "{n} min ago", "{n} min ago"),
        time::TimeAgo::Hours(n) => tn(n, "{n} h ago", "{n} h ago"),
        time::TimeAgo::Yesterday => t("yesterday").to_string(),
        time::TimeAgo::Days(n) => tn(n, "{n} day ago", "{n} days ago"),
        time::TimeAgo::Date(secs) => {
            let (y, m, d) = time::civil_from_unix(secs);
            let month = tr_ctx(current(), "month", time::month_short_en(m));
            fmt(tl!("{month} {day}, {year}"), &[("month", month), ("day", &d.to_string()), ("year", &y.to_string())])
        }
    }
}

/// Translate an absolute date ("Oct 8, 2026" → "8 окт. 2026") into the current language.
pub(crate) fn date_text(secs: i64) -> String {
    let (y, m, d) = time::civil_from_unix(secs);
    let month = tr_ctx(current(), "month", time::month_short_en(m));
    fmt(tl!("{month} {day}, {year}"), &[("month", month), ("day", &d.to_string()), ("year", &y.to_string())])
}

/// What the main button of an app does.
pub(crate) enum Primary {
    Install,
    /// The download is already here; only the install step is left. Carries the button's label.
    Retry(String),
    Update(String),
    Open,
    Download(String),
    Unavailable(&'static str),
}

/// Height of the header.
pub(crate) const HEADER_H: f32 = 72.0;
/// Height of the footer.
pub(crate) const FOOTER_H: f32 = 36.0;
/// The footer drops its platform label rather than leave the status less room than this.
const FOOTER_MIN_STATUS_W: f32 = 300.0;
/// Height and width of the header's controls.
const HEADER_CONTROL: f32 = 42.0;
/// Room macOS's traffic lights take at the left of the header.
const TRAFFIC_LIGHTS_W: f32 = 82.0;

impl LauncherUi {
    /// The header; with a custom or macOS title bar it is also the window's title bar.
    pub(crate) fn header(&mut self, ui: &mut Ui, bar: TitleBar) {
        let t = Tokens::get(ui.ctx());
        let rect = ui.max_rect();
        if bar != TitleBar::Native {
            widgets::title_bar_drag(ui);
        }
        let mut right = rect.right() - 28.0;
        if bar == TitleBar::Custom {
            widgets::window_buttons(ui, rect);
            right = rect.right() - widgets::WINDOW_BUTTONS_W - 14.0;
        }
        let left = rect.left() + if bar == TitleBar::MacOs { TRAFFIC_LIGHTS_W + 18.0 } else { 28.0 };
        // Right to left: the settings, the other view, the search, each where it fits.
        let mut place = |w: f32| {
            let at = Rect::from_min_size(pos2(right - w, rect.center().y - HEADER_CONTROL / 2.0), vec2(w, HEADER_CONTROL));
            right = at.left() - 12.0;
            at
        };
        let settings = place(HEADER_CONTROL);
        let view = place(HEADER_CONTROL);
        // The K mark, then the product's name where the search leaves it room.
        let mark = vec2(26.0, 27.0);
        let name = widgets::line(ui, crate::app::SUITE_NAME, 17.0, theme::semibold(), -0.25, t.ink_strong, f32::INFINITY);
        let free = view.left() - 12.0 - left;
        let brand_w = mark.x + 12.0 + name.size().x + 20.0;
        let search_w = (free - brand_w).min(330.0);
        let (search_w, named) = if search_w < 190.0 { ((free - mark.x - 20.0).min(330.0), false) } else { (search_w, true) };
        let search = place(search_w.max(60.0));

        let icon_button = |ui: &mut Ui, at: Rect, icon: Icon, tip: &str| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| widgets::icon_button(ui, icon, tip, HEADER_CONTROL, false)).inner.clicked()
        };
        if icon_button(ui, settings, Icon::Settings, tl!("Settings")) {
            self.dialog = Some(Dialog::Settings);
        }
        let (other, icon, tip) = match self.settings.view {
            ViewMode::Grid => (ViewMode::Table, Icon::List, tl!("All apps as a list")),
            ViewMode::Table => (ViewMode::Grid, Icon::Tiles, tl!("Back to the start page")),
        };
        if icon_button(ui, view, icon, tip) {
            self.settings.view = other;
        }
        let field = widgets::search_field(ui, search, &mut self.search, 15.0, theme::R_CONTROL, &t);
        self.search_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && self.settings.view == ViewMode::Grid;

        let at = Rect::from_min_size(pos2(left, rect.center().y - mark.y / 2.0), mark);
        egui::Image::new(crate::icons::koja_k_mark(t.dark)).paint_at(ui, at);
        let mut brand = at;
        if named {
            let text = at.translate(vec2(mark.x + 12.0, 0.0)).with_max_x(search.left());
            brand = brand.with_max_x(text.left() + name.size().x);
            widgets::paint_left(ui, text, name, t.ink_strong);
        }
        let brand = ui.interact(brand, ui.id().with("brand"), Sense::hover());
        brand.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, crate::app::SUITE_NAME));
    }

    /// What the user should know before anything else: a new launcher, the license, the news.
    pub(crate) fn notices(&mut self, ui: &mut Ui) {
        self.launcher_row(ui);
        self.license_row(ui);
        self.announcements(ui);
    }

    /// A newer launcher, and how its own update stands.
    fn launcher_row(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        if self.dialog.is_some() {
            return;
        }
        let Some(r) = self.launcher_update.clone() else { return };
        notice_frame(tint(t.accent, if t.dark { 0.2 } else { 0.1 })).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.launcher_row_actions(ui, &r);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let text = fmt(tl!("Kojalytics Launcher {version} is available."), &[("version", &r.version_label())]);
                        ui.add(egui::Label::new(RichText::new(text).family(theme::semibold()).color(t.ink_strong)).truncate());
                    });
                });
            });
        });
        ui.add_space(10.0);
    }

    /// Right to left: how far the update is, or the buttons that start it.
    fn launcher_row_actions(&mut self, ui: &mut Ui, r: &artcraft_launcher_core::Release) {
        let t = Tokens::get(ui.ctx());
        if let Some(phase) = self.launcher_job {
            let (fraction, caption) = match phase {
                JobPhase::Downloading { done, total } if total > 0 => (
                    Some(done as f32 / total as f32),
                    fmt(tl!("Downloading {done} of {total}"), &[("done", &widgets::human_bytes(done)), ("total", &widgets::human_bytes(total))]),
                ),
                JobPhase::Downloading { .. } | JobPhase::Reconnecting { .. } => (None, tl!("Downloading…").to_string()),
                JobPhase::Verifying => (None, tl!("Verifying…").to_string()),
                JobPhase::Waiting => (None, tl!("Waiting for other installs…").to_string()),
                JobPhase::Installing | JobPhase::Removing => (None, tl!("Installing, then restarting…").to_string()),
            };
            // Another app's install can hang on a password prompt: the wait can be called off.
            if phase == JobPhase::Waiting
                && widgets::glyph_button(ui, Icon::Close, tl!("Cancel update"))
                    .on_hover_text(tl!("Stop waiting; the update can be started again later"))
                    .clicked()
            {
                self.send(Command::Cancel { app: artcraft_launcher_core::catalog::LAUNCHER_ID.to_string() });
            }
            widgets::progress(ui, fraction, &caption, t.accent_ink, 220.0);
            return;
        }
        if widgets::glyph_button(ui, Icon::Close, tl!("Dismiss")).clicked() {
            self.launcher_update = None;
        }
        if self.caps.self_update {
            if widgets::button(ui, tl!("Update and restart"), Kind::Accent, 0.0)
                .on_hover_text(tl!("Downloads the new version, replaces this one and opens it again"))
                .clicked()
            {
                self.send(Command::UpdateLauncher);
            }
        } else {
            let url = self
                .platform
                .and_then(|p| launcher_download(r, p, crate::settings::is_flatpak_sandbox()))
                .unwrap_or_else(|| r.html_url.clone());
            if widgets::button(ui, tl!("Download"), Kind::Accent, 0.0).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
        ui.add_space(8.0);
        widgets::small_link(ui, tl!("What's new"), &r.html_url);
    }

    /// Everything with an update, at once.
    pub(crate) fn update_all(&mut self) {
        let ids: Vec<&str> =
            self.entries.iter().filter(|e| self.in_filter(e, Filter::Updates) && e.job.is_none()).map(|e| e.app.id).collect();
        for id in ids {
            self.send(Command::Install { app: id.to_string() });
        }
    }

    /// The list page's heading, with its filters and what applies to all apps.
    pub(crate) fn toolbar(&mut self, ui: &mut Ui) {
        if self.settings.filter == Filter::Hidden && self.settings.hidden.is_empty() {
            self.settings.filter = Filter::All;
        }
        let t = Tokens::get(ui.ctx());
        let updates = self.count(Filter::Updates);
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(widgets::heading(tl!("All apps"), 32.0, t.ink_strong)).selectable(false));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.caps.manage_apps && updates > 0 {
                    let label = if updates == 1 {
                        tl!("Update 1 app").to_string()
                    } else {
                        fmt(tl!("Update all ({count})"), &[("count", &updates.to_string())])
                    };
                    if widgets::button(ui, &label, Kind::Accent, 0.0).clicked() {
                        self.update_all();
                    }
                }
            });
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            let mut filters = vec![
                (Filter::All, tl!("All"), tl!("Every Koja app"), None),
                // The tab names a group ("installed ones"); the status pill says "Installed".
                (Filter::Installed, tr_ctx(current(), "filter", "Installed"), tl!("Apps on this computer"), None),
                (Filter::Updates, tl!("Updates"), tl!("Installed apps with a newer version"), Some(t.accent_ink)),
                (Filter::NotInstalled, tl!("Not installed"), tl!("Apps you can install"), None),
            ];
            filters.retain(|(f, ..)| self.caps.manage_apps || *f == Filter::All);
            if !self.settings.hidden.is_empty() {
                filters.push((Filter::Hidden, tl!("Hidden Apps"), tl!("Apps you hid"), None));
            }
            let filters: Vec<(Filter, Cell<'_>)> =
                filters.into_iter().map(|(f, label, tip, highlight)| (f, Cell { label, tip, count: Some((self.count(f), highlight)) })).collect();
            widgets::cells(ui, &mut self.settings.filter, &filters);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let sorted = sort_label(self.settings.sort);
                let box_ = egui::ComboBox::from_id_salt("sort").selected_text(RichText::new(sorted).size(13.5)).width(150.0).show_ui(ui, |ui| {
                    for key in [SortKey::Suite, SortKey::Name, SortKey::Status, SortKey::Installed, SortKey::Latest, SortKey::Released] {
                        if ui.selectable_label(self.settings.sort == key, sort_label(key)).clicked() {
                            self.settings.sort = key;
                            self.settings.sort_descending = key.starts_descending();
                        }
                    }
                });
                // The caption only where it fits beside the filters (longer in some languages).
                let sort = tl!("Sort");
                box_.response.on_hover_text(sort);
                if widgets::small_galley(ui, sort, t.faint).size().x + ui.spacing().item_spacing.x <= ui.available_width() {
                    widgets::small(ui, sort, t.faint);
                }
            });
        });
    }

    /// Until this computer has a license: how the trial stands, and the way to the key field.
    fn license_row(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        let (text, color) = match &self.standing {
            Some(LicenseStatus::Trial { expires }) => {
                (fmt(tl!("Free trial: all apps until {date}."), &[("date", &date_text(*expires))]), t.ink_strong)
            }
            Some(LicenseStatus::TrialEnded) => (tl!("Your free trial on this computer has ended.").to_string(), t.bad),
            Some(LicenseStatus::Unlicensed) => (tl!("Start the free trial or enter your license key to install apps.").to_string(), t.ink_strong),
            _ => return,
        };
        if !self.caps.manage_apps {
            return;
        }
        notice_frame(t.sunken).show(ui, |ui| {
            // `horizontal` keeps the row one control high; `with_layout` alone would take the page.
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, tl!("Enter license key"), Kind::Accent, 0.0).clicked() {
                        self.dialog = Some(Dialog::Settings);
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(RichText::new(text).family(theme::semibold()).color(color)).truncate());
                    });
                });
            });
        });
        ui.add_space(10.0);
    }

    /// News from Kojalytics's release feed (and app renames), until the user dismisses each.
    fn announcements(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        let shown: Vec<artcraft_launcher_core::feed::Notice> =
            self.announcements.iter().filter(|n| !self.settings.dismissed_notices.contains(&n.id)).take(3).cloned().collect();
        for notice in shown {
            notice_frame(t.sunken).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if widgets::glyph_button(ui, Icon::Close, tl!("Dismiss")).clicked() {
                            self.settings.dismissed_notices.insert(notice.id.clone());
                        }
                        if let Some(link) = &notice.link {
                            widgets::small_link(ui, tl!("Learn more"), link);
                        }
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            if !notice.title.is_empty() {
                                ui.label(RichText::new(&notice.title).family(theme::semibold()).color(t.ink_strong));
                            }
                            if !notice.body.is_empty() {
                                ui.add(egui::Label::new(RichText::new(&notice.body).color(t.muted)).wrap());
                            }
                        });
                    });
                });
            });
            ui.add_space(10.0);
        }
    }

    pub(crate) fn footer(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        let now = self.backend.now();
        let status = if self.checking {
            tl!("Checking for updates…").to_string()
        } else if let Some(at) = self.settings.last_check {
            let ago = ago_text(at, now);
            match self.sources_label() {
                Some(using) => fmt(tl!("Checked {ago} · using {sources}"), &[("ago", &ago), ("sources", &using)]),
                None => fmt(tl!("Checked {ago}"), &[("ago", &ago)]),
            }
        } else {
            tl!("Not checked yet").to_string()
        };
        // The full notice, and a short one for a narrow window.
        let notice = self.rate_limited_until.filter(|u| *u > now).map(|until| {
            let min = ((until - now) / 60).max(1).to_string();
            let full = fmt(tl!("GitHub's hourly limit was reached; full details return in {min} min"), &[("min", &min)]);
            let short = fmt(tl!("GitHub limit hit; back in {min} min"), &[("min", &min)]);
            (format!("· {full}"), format!("· {short}"))
        });
        let platform = match self.platform {
            Some(p) if self.caps.manage_apps => fmt(tl!("Installing for {platform}"), &[("platform", &p.label())]),
            Some(p) => fmt(tl!("Downloads for {platform}"), &[("platform", &p.label())]),
            None => tl!("No downloads for this system").into(),
        };
        use artcraft_launcher_core::catalog::{SOCIAL, WEBSITE_URL};
        let website = tl!("Website");
        let icon = 13.0;
        // The links and icons on the right keep their size; the status on the left gets what is
        // left and is cut short with "…", never drawn under them. The platform is said only with
        // the list of all apps, and a narrow window drops it first.
        let spacing = ui.spacing().item_spacing.x;
        let icons_w = SOCIAL.len() as f32 * (icon + 8.0);
        let platform_w = widgets::small_galley(ui, &platform, t.faint).size().x + 16.0 + spacing;
        let left_w = ui.available_width() - icons_w - 12.0 - widgets::small_link_width(ui, website) - 16.0 - 3.0 * spacing;
        let show_platform = self.settings.view == ViewMode::Table && left_w - platform_w >= FOOTER_MIN_STATUS_W;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Right to left, so this reads: website, then the social icons.
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                widgets::social_icons(ui, icon);
            });
            ui.add_space(12.0);
            widgets::small_link(ui, website, WEBSITE_URL);
            ui.add_space(16.0);
            if show_platform {
                widgets::small(ui, &platform, t.faint);
                ui.add_space(16.0);
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if widgets::quiet_button(ui, Icon::Refresh, tl!("Check for updates"), self.checking).clicked() {
                    self.check_now();
                }
                // While GitHub is rate limited, saying so matters more than when we last checked.
                let avail = ui.available_width();
                let text = |s: &str| RichText::new(s).size(theme::SMALL).color(t.warn);
                let width = |ui: &Ui, s: &str| {
                    egui::WidgetText::from(text(s)).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body).size().x
                        + spacing
                };
                // The short notice once the full one would leave the status under a third.
                let notice = notice.map(|(full, short)| {
                    let w = width(ui, &full);
                    if w <= avail * 0.7 { (full, None, w) } else { (short.clone(), Some(full), width(ui, &short)) }
                });
                let notice_w = notice.as_ref().map_or(0.0, |(_, _, w)| *w);
                widgets::small_elided(ui, &status, t.faint, (avail - notice_w).max(avail * 0.3));
                if let Some((shown, full, _)) = notice {
                    let resp = ui.add(egui::Label::new(text(&shown)).truncate());
                    if let Some(full) = full {
                        resp.on_hover_text(full);
                    }
                }
            });
        });
    }

    // ---- table ---------------------------------------------------------------------------

    pub(crate) fn table(&mut self, ui: &mut Ui, ids: &[&'static str]) {
        use egui_extras::{Column, TableBuilder};
        let t = Tokens::get(ui.ctx());
        let now = self.backend.now();
        let mut sort_clicked = None;
        // The app column's name and tagline line heights, to centre them on the icon.
        const TITLE_SIZE: f32 = 17.0;
        const TAGLINE_SIZE: f32 = 13.0;
        let (title_h, tagline_h) = ui
            .ctx()
            .fonts_mut(|f| (f.row_height(&egui::FontId::new(TITLE_SIZE, theme::display())), f.row_height(&egui::FontId::proportional(TAGLINE_SIZE))));
        // The date goes first where there is little room, then the two versions.
        let width = ui.available_width();
        let (dates, versions) = (width >= 860.0, width >= 740.0);
        let actions_w = if width >= 980.0 { 240.0 } else { 212.0 };
        // Rows are divided by hairlines across the whole table, drawn from the first cell and
        // clipped to the scroll area.
        let clip = ui.clip_rect();
        let span = ui.available_rect_before_wrap().x_range();
        let rule = |ui: &Ui| {
            let y = ui.max_rect().bottom() + ui.spacing().item_spacing.y / 2.0;
            ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(clip).hline(span, y, t.hairline());
        };
        egui::Frame::new().show(ui, |ui| {
            let mut table = TableBuilder::new(ui)
                .striped(false)
                .vscroll(false)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::remainder().at_least(180.0).clip(true))
                .column(Column::exact(184.0));
            if versions {
                table = table.column(Column::exact(84.0)).column(Column::exact(84.0));
            }
            if dates {
                table = table.column(Column::exact(104.0));
            }
            table
                .column(Column::exact(actions_w))
                .header(42.0, |mut header| {
                    for (key, label) in [
                        (Some(SortKey::Name), tl!("App")),
                        (Some(SortKey::Status), tl!("Status")),
                        (Some(SortKey::Installed), tr_ctx(current(), "column", "Installed")),
                        (Some(SortKey::Latest), tr_ctx(current(), "column", "Latest")),
                        (Some(SortKey::Released), tr_ctx(current(), "column", "Released")),
                        (None, ""),
                    ] {
                        let shown = match key {
                            Some(SortKey::Installed | SortKey::Latest) => versions,
                            Some(SortKey::Released) => dates,
                            _ => true,
                        };
                        if !shown {
                            continue;
                        }
                        header.col(|ui| {
                            if key == Some(SortKey::Name) {
                                rule(ui);
                            }
                            let Some(k) = key else { return };
                            let active = k == self.settings.sort;
                            let tip = if active { tl!("Click to reverse the order") } else { tl!("Click to sort by this column") };
                            // Measure first so the whole header cell (label + arrow) is the target.
                            let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click());
                            let hovered = resp.hovered();
                            let color = if active || hovered { t.ink_strong } else { t.faint };
                            let galley = widgets::small_galley(ui, label, color);
                            let text_pos = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
                            let arrow_x = text_pos.x + galley.size().x + 4.0;
                            let p = ui.painter();
                            p.galley(text_pos, galley, color);
                            // ▲ / ▼ for the active column; a faint hint on hover.
                            let arrow = if active {
                                Some(self.settings.sort_descending)
                            } else if hovered {
                                Some(k.starts_descending())
                            } else {
                                None
                            };
                            if let Some(down) = arrow {
                                let c = egui::pos2(arrow_x + 4.0, rect.center().y);
                                let (tip_y, base_y) = if down { (c.y + 3.0, c.y - 2.0) } else { (c.y - 3.0, c.y + 2.0) };
                                let pts = vec![egui::pos2(c.x - 3.5, base_y), egui::pos2(c.x + 3.5, base_y), egui::pos2(c.x, tip_y)];
                                let arrow_color = if active { t.accent_ink } else { t.faint };
                                p.add(egui::Shape::convex_polygon(pts, arrow_color, Stroke::NONE));
                            }
                            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
                            if resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                sort_clicked = Some(k);
                            }
                        });
                    }
                })
                .body(|mut body| {
                    let last = ids.len().saturating_sub(1);
                    for (i, id) in ids.iter().enumerate() {
                        let Some(entry) = self.entry(id).cloned() else { continue };
                        let status = entry.status(self.platform, self.caps.manage_apps);
                        body.row(66.0, |mut row| {
                            row.col(|ui| {
                                if i < last {
                                    rule(ui);
                                }
                                // Clicking the app's cell opens its page (the content is added after, so it wins any hit).
                                if AppDetails::by_id(id).is_some() {
                                    let open = ui.interact(ui.max_rect(), ui.id().with(("row-open", id)), Sense::click());
                                    open.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::WidgetType::Button,
                                            true,
                                            fmt(tl!("{name} details"), &[("name", entry.app.name)]),
                                        )
                                    });
                                    if open.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        self.detail = Some(id.to_string());
                                    }
                                }
                                if let Some(icon) = crate::icons::app(entry.app.id) {
                                    ui.add(egui::Image::new(icon).fit_to_exact_size(vec2(42.0, 42.0)));
                                }
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    const GAP: f32 = 2.0;
                                    ui.spacing_mut().item_spacing.y = GAP;
                                    // Name and tagline as one block, centred on the icon.
                                    let block = title_h + GAP + tagline_h;
                                    ui.add_space(((ui.available_height() - block) / 2.0).max(0.0));
                                    widgets::wordmark(ui, entry.app, TITLE_SIZE);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(tr_ctx(current(), entry.app.id, entry.app.tagline)).size(TAGLINE_SIZE).color(t.muted),
                                        )
                                        .truncate(),
                                    );
                                });
                            });
                            row.col(|ui| {
                                let (text, tone) = model::entry_status_text(&entry, &status, self.caps.manage_apps);
                                let r = widgets::badge(ui, &text, widgets::tone_color(&t, tone));
                                if let Some(f) = entry.failure() {
                                    r.on_hover_text(fmt(tl!("Couldn't check for updates: {f}"), &[("f", f)]));
                                }
                            });
                            if versions {
                                row.col(|ui| {
                                    let installed = entry.installed_label();
                                    let color = if installed.is_some() { t.ink } else { t.faint };
                                    ui.label(RichText::new(installed.unwrap_or_else(|| "—".into())).color(color));
                                });
                                row.col(|ui| {
                                    let c = if status == AppStatus::UpdateAvailable { t.accent_ink } else { t.ink };
                                    ui.label(RichText::new(entry.latest_label().unwrap_or_else(|| "—".into())).color(c));
                                });
                            }
                            if dates {
                                row.col(|ui| {
                                    let when = entry.release().and_then(|r| r.published_at);
                                    let r = ui.label(RichText::new(when.map_or_else(|| "—".into(), date_text)).color(t.muted));
                                    if let Some(w) = when {
                                        r.on_hover_text(ago_text(w, now));
                                    }
                                });
                            }
                            row.col(|ui| self.actions(ui, &entry, &status, actions_w - 2.0));
                        });
                    }
                });
        });
        if let Some(k) = sort_clicked {
            if self.settings.sort == k {
                self.settings.sort_descending = !self.settings.sort_descending;
            } else {
                self.settings.sort = k;
                self.settings.sort_descending = k.starts_descending();
            }
        }
    }

    // ---- actions -------------------------------------------------------------------------

    pub(crate) fn primary_action(&self, entry: &AppEntry, status: &AppStatus) -> Primary {
        if !self.caps.manage_apps {
            let platform = self.platform;
            let url = entry.release().zip(platform).and_then(|(r, p)| {
                let stems: Vec<&str> = entry.app.stems().collect();
                pick_asset(r, &stems, p, p.download_kinds()).map(|(a, _)| a.url.clone())
            });
            return match (status, url) {
                (AppStatus::NoRelease, _) => Primary::Unavailable(tl!("Coming soon")),
                (AppStatus::Checking, _) => Primary::Unavailable(tl!("Checking…")),
                (_, Some(url)) => Primary::Download(url),
                (_, None) => Primary::Unavailable(tl!("Not available")),
            };
        }
        match status {
            AppStatus::Available if entry.ready => Primary::Retry(tl!("Retry install").into()),
            AppStatus::UpdateAvailable if entry.ready => {
                Primary::Retry(fmt(tl!("Retry update to {version}"), &[("version", &entry.latest_label().unwrap_or_default())]))
            }
            AppStatus::Available => Primary::Install,
            AppStatus::UpdateAvailable => Primary::Update(entry.latest_label().unwrap_or_default()),
            AppStatus::UpToDate | AppStatus::Installed => Primary::Open,
            AppStatus::Checking => Primary::Unavailable(tl!("Checking…")),
            AppStatus::NoRelease => Primary::Unavailable(tl!("Coming soon")),
            AppStatus::Unavailable => Primary::Unavailable(if entry.failure().is_some() { tl!("Offline") } else { tl!("Not available") }),
        }
    }

    /// The main button (or progress) and the … menu, within `width`.
    pub(crate) fn actions(&mut self, ui: &mut Ui, entry: &AppEntry, status: &AppStatus, width: f32) {
        self.actions_in(ui, entry, status, width, true);
    }

    /// The main button and the `⋯` menu beside it. `links_in_menu` is false where the page shows
    /// the website, GitHub and releases links as buttons of its own.
    pub(crate) fn actions_in(&mut self, ui: &mut Ui, entry: &AppEntry, status: &AppStatus, width: f32, links_in_menu: bool) {
        let t = Tokens::get(ui.ctx());
        let id = entry.app.id.to_string();
        // One square button (the menu) beside the main one.
        let gap = ui.spacing().item_spacing.x;
        let main_w = (width - theme::CONTROL_H - gap).max(120.0);
        if let Some(phase) = entry.job {
            // Two square buttons (pause, cancel) beside the bar while downloading.
            let bar_w = (width - 2.0 * (theme::CONTROL_H + gap) - 4.0).max(100.0);
            let short = bar_w < 200.0;
            let amount = |done: u64, total: u64| {
                if total > 0 {
                    fmt(tl!("{done} of {total}"), &[("done", &widgets::human_bytes(done)), ("total", &widgets::human_bytes(total))])
                } else {
                    widgets::human_bytes(done)
                }
            };
            let (fraction, caption, color) = match phase {
                JobPhase::Downloading { done, total } => {
                    let f = (total > 0).then(|| done as f32 / total as f32);
                    let pct = f.map(|f| format!(" · {:.0}%", f * 100.0)).unwrap_or_default();
                    let caption = if bar_w < 150.0 {
                        match f {
                            Some(f) => {
                                fmt(tl!("{done} of {total}"), &[("done", &format!("{:.0}%", f * 100.0)), ("total", &widgets::human_bytes(total))])
                            }
                            None => widgets::human_bytes(done),
                        }
                    } else if short {
                        format!("{}{pct}", amount(done, total))
                    } else {
                        format!("{} {}{pct}", tl!("Downloading"), amount(done, total))
                    };
                    (f, caption, rgb(entry.app.color))
                }
                JobPhase::Reconnecting { done, total } => {
                    let f = (total > 0).then(|| done as f32 / total as f32);
                    (f, if short { tl!("Reconnecting…").into() } else { format!("{} {}", tl!("Reconnecting…"), amount(done, total)) }, t.warn)
                }
                JobPhase::Verifying => (None, tl!("Verifying checksum…").into(), rgb(entry.app.color)),
                JobPhase::Waiting => (None, tl!("Waiting for another app…").into(), rgb(entry.app.color)),
                JobPhase::Installing => (None, tl!("Installing…").into(), rgb(entry.app.color)),
                JobPhase::Removing => (None, tl!("Removing…").into(), rgb(entry.app.color)),
            };
            let downloading = matches!(phase, JobPhase::Downloading { .. } | JobPhase::Reconnecting { .. });
            // A job waiting for the installer hasn't started it yet, so it can still be called off.
            let waiting = phase == JobPhase::Waiting;
            // Waiting has one square button beside the bar, like the menu otherwise.
            widgets::progress(ui, fraction, &caption, color, if downloading { bar_w } else { main_w });
            if downloading && widgets::glyph_button(ui, Icon::Pause, tl!("Pause download")).clicked() {
                self.send(Command::Pause { app: id.clone() });
            }
            if (downloading || waiting)
                && widgets::glyph_button(ui, Icon::Close, if waiting { tl!("Cancel") } else { tl!("Cancel download") }).clicked()
            {
                self.send(Command::Cancel { app: id });
            }
            return;
        }
        if let Some(p) = entry.paused
            && self.caps.manage_apps
        {
            let pct = if p.total > 0 { format!(" · {:.0}%", p.done as f32 / p.total as f32 * 100.0) } else { String::new() };
            // Resume, then discard and the menu (two squares).
            let resume_w = (width - 2.0 * (theme::CONTROL_H + gap)).max(90.0);
            // Narrow (the table): just tl!("Resume"); the tooltip says how far it got.
            let label = match resume_w {
                w if w < 150.0 => tl!("Resume").to_string(),
                w if w < 220.0 => format!("{}{pct}", tl!("Resume")),
                _ => format!("{}{pct}", tl!("Resume download")),
            };
            let resp = widgets::button(ui, &label, Kind::Primary, resume_w);
            let tip = if p.total > 0 {
                fmt(tl!("{done} of {total} downloaded"), &[("done", &widgets::human_bytes(p.done)), ("total", &widgets::human_bytes(p.total))])
            } else {
                fmt(tl!("{done} downloaded"), &[("done", &widgets::human_bytes(p.done))])
            };
            if resp.on_hover_text(tip).clicked() {
                self.install_app(&id);
            }
            if widgets::glyph_button(ui, Icon::Close, tl!("Discard download")).clicked() {
                self.send(Command::Cancel { app: id.clone() });
            }
            self.menu(ui, entry, status, links_in_menu);
            return;
        }
        match self.primary_action(entry, status) {
            Primary::Install => {
                if widgets::button(ui, tl!("Install"), Kind::Primary, main_w).clicked() {
                    self.install_app(&id);
                }
            }
            Primary::Retry(label) => {
                let tip = tl!("The download is still here. It's checked again, then installed.");
                if widgets::button(ui, &label, Kind::Primary, main_w).on_hover_text(tip).clicked() {
                    self.install_app(&id);
                }
            }
            Primary::Update(v) => {
                let full = fmt(tl!("Update to {v}"), &[("v", &v)]);
                // Where it doesn't fit (the table) just "Update", so the menu stays in view.
                let label = if widgets::button_width(ui, &full, 0.0) > main_w.max(0.0) { tl!("Update") } else { full.as_str() };
                if widgets::button(ui, label, Kind::Primary, main_w).on_hover_text(&full).clicked() {
                    self.install_app(&id);
                }
            }
            Primary::Open => {
                if widgets::button(ui, tl!("Open"), Kind::Secondary, main_w).clicked() {
                    self.send(Command::Launch { app: id.clone() });
                }
            }
            Primary::Download(url) => {
                let label = match self.platform {
                    Some(p) => fmt(tl!("Download for {os}"), &[("os", p.os.label())]),
                    None => tl!("Download").into(),
                };
                if widgets::button(ui, &label, Kind::Primary, main_w).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
            }
            Primary::Unavailable(label) => {
                ui.add_enabled_ui(false, |ui| widgets::button(ui, label, Kind::Secondary, main_w));
            }
        }
        self.menu(ui, entry, status, links_in_menu);
    }

    fn menu(&mut self, ui: &mut Ui, entry: &AppEntry, status: &AppStatus, links: bool) {
        widgets::more_menu(ui, |ui| self.menu_items(ui, entry, status, links));
    }

    /// The "…" menu's entries.
    pub(crate) fn menu_items(&mut self, ui: &mut Ui, entry: &AppEntry, status: &AppStatus, links: bool) {
        let id = entry.app.id.to_string();
        let manage = self.caps.manage_apps;
        let reveal = self.caps.reveal_label;
        {
            if entry.release().is_some() && ui.button(tl!("Release notes")).clicked() {
                self.dialog = Some(Dialog::Notes(id.clone()));
                ui.close();
            }
            // Only where Install would download: an up-to-date app would be reinstalled.
            let can_download_again =
                manage && entry.ready && entry.paused.is_none() && matches!(status, AppStatus::Available | AppStatus::UpdateAvailable);
            if can_download_again && ui.button(tl!("Download again")).clicked() {
                self.send(Command::Cancel { app: id.clone() });
                self.install_app(&id);
                ui.close();
            }
            if manage && status.is_installed() {
                if ui.button(tl!("Open")).clicked() {
                    self.send(Command::Launch { app: id.clone() });
                    ui.close();
                }
                if ui.button(t(reveal)).clicked() {
                    self.send(Command::Reveal { app: id.clone() });
                    ui.close();
                }
                if *status == AppStatus::UpToDate && ui.button(tl!("Reinstall")).clicked() {
                    self.install_app(&id);
                    ui.close();
                }
                ui.separator();
                if ui.button(RichText::new(tl!("Uninstall…")).color(Tokens::get(ui.ctx()).bad)).clicked() {
                    self.dialog = Some(Dialog::ConfirmUninstall(id.clone()));
                    ui.close();
                }
            }
            if !manage && let (Some(r), Some(p)) = (entry.release(), self.platform) {
                let stems: Vec<&str> = entry.app.stems().collect();
                let options: Vec<(String, String)> = p
                    .download_kinds()
                    .iter()
                    .filter_map(|k| {
                        pick_asset(r, &stems, p, &[*k])
                            .map(|(a, _)| (format!("{} · {}", crate::i18n::t(k.label()), widgets::human_bytes(a.size)), a.url.clone()))
                    })
                    .collect();
                if !options.is_empty() {
                    ui.separator();
                    for (label, url) in options {
                        if ui.button(label).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            ui.close();
                        }
                    }
                }
            }
            // The drawer shows the links as buttons, so its menu leaves them out (but keeps Hide).
            if links {
                ui.separator();
                let link = |ui: &mut Ui, label: &str, url: String| {
                    if ui.button(label).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        ui.close();
                    }
                };
                link(ui, tl!("Website"), entry.app.website());
            }
            ui.separator();
            let hidden = self.settings.hidden.contains(entry.app.id);
            if ui.button(if hidden { tl!("Unhide App") } else { tl!("Hide App") }).clicked() {
                if hidden {
                    self.settings.hidden.remove(entry.app.id);
                    if self.settings.hidden.is_empty() && self.settings.filter == Filter::Hidden {
                        self.settings.filter = Filter::All;
                    }
                } else {
                    self.settings.hidden.insert(id);
                }
                ui.close();
            }
        }
    }
}

/// A rounded row across the page for something to know.
fn notice_frame(fill: Color32) -> egui::Frame {
    egui::Frame::new().fill(fill).corner_radius(theme::R_CARD).inner_margin(egui::Margin { left: 20, right: 12, top: 10, bottom: 10 })
}

fn sort_label(k: SortKey) -> &'static str {
    match k {
        SortKey::Suite => tl!("Suite order"),
        SortKey::Name => tl!("Name"),
        SortKey::Status => tl!("Status"),
        SortKey::Installed => tl!("Installed version"),
        SortKey::Latest => tl!("Latest version"),
        SortKey::Released => tl!("Newest release"),
    }
}

/// "0.4.1 installed → 0.5.0 released · Oct 8, 2026" and friends.
pub(crate) fn version_line(e: &AppEntry, status: &AppStatus) -> String {
    let released = e.release().and_then(|r| r.published_at).map(|at| format!(" · {}", date_text(at))).unwrap_or_default();
    let inst_ver = e.installed.as_ref().and_then(|i| i.version.as_ref().map(ToString::to_string));
    let latest = e.latest_label();
    match (status, inst_ver.as_deref(), latest.as_deref()) {
        (AppStatus::UpdateAvailable, Some(i), Some(l)) => {
            format!("{}{released}", fmt(tl!("{version} installed → {latest} released"), &[("version", i), ("latest", l)]))
        }
        (AppStatus::UpToDate, Some(i), _) => format!("{}{released}", fmt(tl!("Version {version}"), &[("version", i)])),
        (_, Some(i), Some(l)) => fmt(tl!("{installed} installed · latest {latest}"), &[("installed", i), ("latest", l)]),
        (_, None, Some(l)) if e.installed.is_some() => fmt(tl!("Installed · latest {latest}"), &[("latest", l)]),
        (_, Some(i), None) => fmt(tl!("Version {version} installed"), &[("version", i)]),
        (_, None, None) if e.installed.is_some() => tl!("Installed").to_string(),
        (_, None, Some(l)) => format!("{}{released}", fmt(tl!("Version {latest}"), &[("latest", l)])),
        (AppStatus::NoRelease, None, None) => tl!("No release published yet").to_string(),
        _ => " ".to_string(),
    }
}

/// The launcher's own download for this platform. `flatpak` is whether this copy runs as a
/// Flatpak; such a copy's download stays the `.flatpak` bundle — offering it an AppImage (or a
/// `.deb`) would point at replacing the sandboxed install with a different one.
pub(crate) fn launcher_download(r: &artcraft_launcher_core::Release, p: artcraft_launcher_core::Platform, flatpak: bool) -> Option<String> {
    use artcraft_launcher_core::PackageKind;
    let kinds: &[PackageKind] = match p.os {
        artcraft_launcher_core::Os::Linux if flatpak => &[PackageKind::Flatpak],
        artcraft_launcher_core::Os::Linux => &[PackageKind::AppImage, PackageKind::Deb],
        _ => p.default_kinds(),
    };
    pick_asset(r, &[artcraft_launcher_core::catalog::LAUNCHER_ID], p, kinds).map(|(a, _)| a.url.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use artcraft_launcher_core::catalog::LAUNCHER_ID;
    use artcraft_launcher_core::{Arch, Asset, Platform, Release};

    fn release() -> Release {
        let asset = |name: &str| Asset { name: name.into(), size: 0, url: format!("https://dl.example/{name}"), sha256: None };
        Release {
            tag: "v0.4.1".into(),
            version: None,
            name: "Kojalytics Launcher v0.4.1".into(),
            published_at: None,
            html_url: "https://github.com/Kojalytics/craft-launcher/releases/tag/v0.4.1".into(),
            notes: String::new(),
            prerelease: false,
            assets: vec![
                asset(&format!("{LAUNCHER_ID}-0.4.1-linux-x86_64.flatpak")),
                asset(&format!("{LAUNCHER_ID}-0.4.1-linux-x86_64.AppImage")),
                asset(&format!("{LAUNCHER_ID}-0.4.1-linux-x86_64.deb")),
            ],
        }
    }

    fn platform() -> Platform {
        Platform { os: artcraft_launcher_core::Os::Linux, arch: Arch::X64 }
    }

    #[test]
    fn a_flatpak_copy_of_the_launcher_gets_the_bundle() {
        let url = launcher_download(&release(), platform(), true).unwrap();
        assert_eq!(url, format!("https://dl.example/{LAUNCHER_ID}-0.4.1-linux-x86_64.flatpak"));
    }

    #[test]
    fn a_plain_linux_copy_still_gets_the_appimage() {
        let url = launcher_download(&release(), platform(), false).unwrap();
        assert_eq!(url, format!("https://dl.example/{LAUNCHER_ID}-0.4.1-linux-x86_64.AppImage"));
    }
}
