//! Small building blocks of the Koja look: soft round buttons, pills, cell groups, quiet small
//! print and the slanted progress bar.

use std::sync::Arc;

use egui::{Color32, CornerRadius, FontFamily, Galley, Rect, Response, RichText, Sense, Stroke, Ui, vec2};

use crate::icons::Icon;
use crate::model::Tone;
use crate::paint;
use crate::theme::{self, Tokens};

pub fn tone_color(t: &Tokens, tone: Tone) -> Color32 {
    match tone {
        Tone::Good => t.good,
        Tone::Warn => t.warn,
        Tone::Info => t.accent_ink,
        Tone::Neutral => t.muted,
        Tone::Faint => t.faint,
    }
}

/// One line of `text`, its letters `spacing` points apart (negative: closer), cut short with "…"
/// where it is wider than `max_width`.
pub fn line(ui: &Ui, text: &str, size: f32, family: FontFamily, spacing: f32, color: Color32, max_width: f32) -> Arc<Galley> {
    let format = egui::TextFormat { font_id: egui::FontId::new(size, family), color, extra_letter_spacing: spacing, ..Default::default() };
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_width.max(0.0));
    ui.painter().layout_job(job)
}

/// A line of small print.
pub fn small_galley(ui: &Ui, text: &str, color: Color32) -> Arc<Galley> {
    line(ui, text, theme::SMALL, theme::medium(), 0.0, color, f32::INFINITY)
}

fn button_galley(ui: &Ui, text: &str, size: f32, color: Color32) -> Arc<Galley> {
    line(ui, text, size, theme::semibold(), -0.05, color, f32::INFINITY)
}

/// Paints `galley` at the left of `rect`, centred vertically.
pub fn paint_left(ui: &Ui, rect: Rect, galley: Arc<Galley>, color: Color32) {
    let pos = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    ui.painter().galley_with_override_text_color(pos, galley, color);
}

/// Paints `galley` centred in `rect`.
pub fn paint_centred(ui: &Ui, rect: Rect, galley: Arc<Galley>, color: Color32) {
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, color);
}

/// A label in small print.
pub fn small(ui: &mut Ui, text: &str, color: Color32) -> Response {
    small_elided(ui, text, color, f32::INFINITY)
}

/// A label in small print, cut to one line with "…" where it is wider than `max_width`; the full
/// text shows on hover and is what screen readers read.
pub fn small_elided(ui: &mut Ui, text: &str, color: Color32, max_width: f32) -> Response {
    let galley = line(ui, text, theme::SMALL, theme::medium(), 0.0, color, max_width.min(ui.available_width()));
    let elided = galley.elided;
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    paint_left(ui, rect, galley, color);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
    if elided { resp.on_hover_text(text) } else { resp }
}

/// A heading over a part of a page or dialog.
pub fn section(ui: &mut Ui, text: &str) -> Response {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(text).size(17.0).family(theme::semibold()).color(t.ink_strong).extra_letter_spacing(-0.15))
}

/// A filled pill with a short word.
pub fn tag(ui: &mut Ui, text: &str, fill: Color32, ink: Color32) -> Response {
    let galley = line(ui, text, 12.5, theme::semibold(), 0.0, ink, f32::INFINITY);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(20.0, 10.0), Sense::hover());
    ui.painter().rect_filled(rect, theme::R_PILL, fill);
    paint_centred(ui, rect, galley, ink);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
    resp
}

/// A quiet pill saying how an app stands, in `color`.
pub fn badge(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let t = Tokens::get(ui.ctx());
    tag(ui, text, t.sunken, color)
}

/// A button with a symbol on a soft surface, `size` points wide and high. While `busy` it shows a
/// spinner and can't be clicked.
pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, size: f32, busy: bool) -> Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), if busy { Sense::hover() } else { Sense::click() });
    let fill = if resp.hovered() && !busy { t.sunken_hover } else { t.sunken };
    ui.painter().rect_filled(rect, theme::R_CONTROL, fill);
    let symbol = (size * 0.48).round();
    if busy {
        egui::Spinner::new().size(symbol).color(t.muted).paint_at(ui, Rect::from_center_size(rect.center(), vec2(symbol, symbol)));
    } else {
        icon.paint(ui, rect, symbol, if resp.hovered() { t.ink_strong } else { t.ink });
    }
    focus_ring(ui, &resp, theme::R_CONTROL);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, !busy, tip));
    let resp = resp.on_hover_text(tip);
    if busy { resp } else { resp.on_hover_cursor(egui::CursorIcon::PointingHand) }
}

/// The square button beside an app's main one: pause, cancel, dismiss.
pub fn glyph_button(ui: &mut Ui, icon: Icon, tip: &str) -> Response {
    icon_button(ui, icon, tip, theme::CONTROL_H, false)
}

/// A small symbol without a surface, for the footer. While `busy` it is a spinner.
pub fn quiet_button(ui: &mut Ui, icon: Icon, tip: &str, busy: bool) -> Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), if busy { Sense::hover() } else { Sense::click() });
    let color = if resp.hovered() { t.ink_strong } else { t.faint };
    if busy {
        egui::Spinner::new().size(14.0).color(color).paint_at(ui, Rect::from_center_size(rect.center(), vec2(14.0, 14.0)));
    } else {
        icon.paint(ui, rect, 15.0, color);
    }
    focus_ring(ui, &resp, theme::R_CONTROL);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, !busy, tip));
    resp.on_hover_text(tip)
}

/// A ring round whatever the keyboard is on.
pub fn focus_ring(ui: &Ui, resp: &Response, radius: CornerRadius) {
    if resp.has_focus() {
        let t = Tokens::get(ui.ctx());
        ui.painter().rect_stroke(resp.rect, radius, Stroke::new(2.0, t.accent_ink), egui::StrokeKind::Outside);
    }
}

/// A search field with its symbol, as wide as `rect`. Returns the text field's response.
pub fn search_field(ui: &mut Ui, rect: Rect, text: &mut String, font_size: f32, radius: CornerRadius, t: &Tokens) -> Response {
    ui.painter().rect_filled(rect, radius, t.sunken);
    let symbol = font_size * 1.2;
    let pad = (rect.height() - symbol) / 2.0;
    Icon::Search.paint(ui, Rect::from_min_size(rect.min, vec2(symbol + 2.0 * pad, rect.height())), symbol, t.muted);
    let field = rect.with_min_x(rect.left() + symbol + 1.7 * pad).with_max_x(rect.right() - pad);
    let edit = egui::TextEdit::singleline(text)
        .id_salt("search")
        .hint_text(RichText::new(tl!("Search apps")).size(font_size).family(theme::medium()).color(t.faint))
        .font(egui::FontId::new(font_size, theme::medium()))
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center);
    ui.put(field, edit)
}

/// A check box with its words: violet with a white tick when on.
pub fn check_box(ui: &mut Ui, on: &mut bool, text: &str) -> Response {
    const BOX: f32 = 20.0;
    const GAP: f32 = 11.0;
    let t = Tokens::get(ui.ctx());
    let font = egui::TextStyle::Body.resolve(ui.style());
    let words = ui.painter().layout(text.to_owned(), font, t.ink, (ui.available_width() - BOX - GAP).max(40.0));
    let size = vec2(BOX + GAP + words.size().x, words.size().y.max(BOX) + 8.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let square = Rect::from_center_size(egui::pos2(rect.left() + BOX / 2.0, rect.center().y), vec2(BOX, BOX));
    let round = CornerRadius::same(6);
    if *on {
        ui.painter().rect_filled(square, round, t.accent);
        Icon::Check.paint(ui, square, 13.0, Color32::WHITE);
    } else {
        let edge = if resp.hovered() { t.accent_ink } else { t.faint };
        ui.painter().rect_stroke(square, round, egui::Stroke::new(1.5, edge), egui::StrokeKind::Inside);
    }
    ui.painter().galley(egui::pos2(square.right() + GAP, rect.center().y - words.size().y / 2.0), words, t.ink);
    focus_ring(ui, &resp, round);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, text));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// How far in from the window's edges a custom title bar's window resizes ([`window_edges`]).
/// The title bar's own controls leave this band alone.
const RESIZE_EDGE: f32 = 5.0;

/// Custom title bars: dragging the header's empty space moves the window, and double-clicking it
/// maximizes or restores it. Call before drawing the header, so its controls stay on top.
pub fn title_bar_drag(ui: &mut Ui) {
    let r = ui.max_rect();
    let rect = Rect::from_min_max(r.min + vec2(RESIZE_EDGE, RESIZE_EDGE), r.max - vec2(RESIZE_EDGE, 0.0));
    let resp = ui.interact(rect, ui.id().with("title-bar"), Sense::click_and_drag());
    if resp.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if resp.double_clicked() {
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
}

/// A window button in a custom title bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindowButton {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// The size of one window button.
const WINDOW_BUTTON: egui::Vec2 = vec2(46.0, 38.0);
/// The room the three window buttons take at the header's right.
pub const WINDOW_BUTTONS_W: f32 = 3.0 * WINDOW_BUTTON.x;

/// Minimize, maximize (or restore) and close, in the top right corner of `header`.
pub fn window_buttons(ui: &mut Ui, header: Rect) {
    let ctx = ui.ctx().clone();
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let size = if maximized { WindowButton::Restore } else { WindowButton::Maximize };
    for (i, button) in [WindowButton::Close, size, WindowButton::Minimize].into_iter().enumerate() {
        let right = header.right() - i as f32 * WINDOW_BUTTON.x;
        let rect = Rect::from_min_size(egui::pos2(right - WINDOW_BUTTON.x, header.top()), WINDOW_BUTTON);
        if window_button(ui, button, rect).clicked() {
            ctx.send_viewport_cmd(match button {
                WindowButton::Close => egui::ViewportCommand::Close,
                WindowButton::Minimize => egui::ViewportCommand::Minimized(true),
                WindowButton::Maximize | WindowButton::Restore => egui::ViewportCommand::Maximized(!maximized),
            });
        }
    }
}

fn window_button(ui: &mut Ui, button: WindowButton, rect: Rect) -> Response {
    let t = Tokens::get(ui.ctx());
    // Clickable below the resize band along the top (and, for close, the right edge).
    let right = if button == WindowButton::Close { RESIZE_EDGE } else { 0.0 };
    let hit = Rect::from_min_max(rect.min + vec2(0.0, RESIZE_EDGE), rect.max - vec2(right, 0.0));
    let resp = ui.interact(hit, ui.id().with(("window-button", button as u8)), Sense::click());
    let (fill, ink) = match (button, resp.hovered()) {
        (WindowButton::Close, true) => (theme::window_close(), Color32::WHITE),
        (_, true) => (t.sunken_hover, t.ink_strong),
        (_, false) => (Color32::TRANSPARENT, t.muted),
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, fill);
    let c = rect.center();
    let stroke = Stroke::new(1.0, ink);
    let label = match button {
        WindowButton::Minimize => tl!("Minimize"),
        WindowButton::Maximize => tl!("Maximize"),
        WindowButton::Restore => tl!("Restore"),
        WindowButton::Close => tl!("Close"),
    };
    // Half the glyph's size: 10 px, like Windows' own caption buttons.
    let s = 5.0;
    let corner = CornerRadius::same(1);
    match button {
        WindowButton::Minimize => {
            p.hline(c.x - s..=c.x + s, c.y, stroke);
        }
        WindowButton::Maximize => {
            p.rect_stroke(Rect::from_center_size(c, vec2(2.0 * s, 2.0 * s)), corner, stroke, egui::StrokeKind::Inside);
        }
        WindowButton::Restore => {
            // A window in front of another.
            let front = Rect::from_min_size(c + vec2(-s, -s + 2.0), vec2(2.0 * s - 2.0, 2.0 * s - 2.0));
            p.rect_stroke(front, corner, stroke, egui::StrokeKind::Inside);
            p.hline(c.x - s + 2.0..=c.x + s, c.y - s, stroke);
            p.vline(c.x + s, c.y - s..=c.y + s - 2.0, stroke);
        }
        WindowButton::Close => {
            p.line_segment([c + vec2(-s, -s), c + vec2(s, s)], stroke);
            p.line_segment([c + vec2(-s, s), c + vec2(s, -s)], stroke);
        }
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    resp.on_hover_text(label)
}

/// Custom title bars: a hairline round the window, and resizing it from its edges and corners.
pub fn window_edges(ctx: &egui::Context) {
    use egui::CursorIcon as C;
    use egui::viewport::ResizeDirection as D;
    let (maximized, fullscreen) = ctx.input(|i| (i.viewport().maximized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false)));
    if maximized || fullscreen {
        return;
    }
    let t = Tokens::get(ctx);
    let r = ctx.content_rect();
    ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("window-border"))).rect_stroke(
        r,
        CornerRadius::ZERO,
        t.hairline(),
        egui::StrokeKind::Inside,
    );
    let Some(p) = ctx.input(|i| i.pointer.hover_pos()).filter(|p| r.contains(*p)) else { return };
    let near = |d: f32| d < RESIZE_EDGE;
    // A corner takes a little of each edge next to it.
    let corner = |d: f32| d < 3.0 * RESIZE_EDGE;
    let (left, right, top, bottom) = (p.x - r.left(), r.right() - p.x, p.y - r.top(), r.bottom() - p.y);
    let hit = if (near(top) && corner(left)) || (near(left) && corner(top)) {
        Some((D::NorthWest, C::ResizeNorthWest))
    } else if (near(top) && corner(right)) || (near(right) && corner(top)) {
        Some((D::NorthEast, C::ResizeNorthEast))
    } else if (near(bottom) && corner(left)) || (near(left) && corner(bottom)) {
        Some((D::SouthWest, C::ResizeSouthWest))
    } else if (near(bottom) && corner(right)) || (near(right) && corner(bottom)) {
        Some((D::SouthEast, C::ResizeSouthEast))
    } else if near(top) {
        Some((D::North, C::ResizeNorth))
    } else if near(bottom) {
        Some((D::South, C::ResizeSouth))
    } else if near(left) {
        Some((D::West, C::ResizeWest))
    } else if near(right) {
        Some((D::East, C::ResizeEast))
    } else {
        None
    };
    if let Some((direction, cursor)) = hit {
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
        }
    }
}

/// How wide [`small_link`] is.
pub fn small_link_width(ui: &Ui, text: &str) -> f32 {
    small_galley(ui, text, Color32::PLACEHOLDER).size().x + LINK_ARROW
}

/// The arrow after a link that leaves the launcher.
const LINK_ARROW: f32 = 16.0;

/// A quiet link with an arrow. Opens `url` in the browser.
pub fn small_link(ui: &mut Ui, text: &str, url: &str) -> Response {
    let t = Tokens::get(ui.ctx());
    let galley = small_galley(ui, text, t.muted);
    let size = galley.size();
    let (rect, resp) = ui.allocate_exact_size(size + vec2(LINK_ARROW, 0.0), Sense::click());
    let color = if resp.hovered() || resp.has_focus() { t.ink_strong } else { t.muted };
    paint_left(ui, rect, galley, color);
    Icon::Link.paint(ui, rect.with_min_x(rect.left() + size.x), 14.0, color);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, true, text));
    let resp = resp.on_hover_text(url).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
    resp
}

/// Which kind of button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The one thing to do: black on white pages, white on dark ones.
    Primary,
    /// The same in violet, where the surface is dark either way.
    Accent,
    /// Everything else: soft grey.
    Secondary,
    /// Something that can't be taken back.
    Danger,
}

/// The natural width of a button, including its horizontal padding.
pub fn button_width(ui: &Ui, text: &str, minimum: f32) -> f32 {
    (button_galley(ui, text, 14.0, Color32::PLACEHOLDER).size().x + 32.0).max(minimum)
}

/// A button at least `width` wide.
pub fn button(ui: &mut Ui, text: &str, kind: Kind, width: f32) -> Response {
    let size = vec2(button_width(ui, text, width), theme::CONTROL_H);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    paint_button(ui, text, kind, rect, resp)
}

/// Draws a button over `rect`, whose response is `resp`.
pub fn paint_button(ui: &Ui, text: &str, kind: Kind, rect: Rect, resp: Response) -> Response {
    let t = Tokens::get(ui.ctx());
    let enabled = ui.is_enabled();
    let hovered = resp.hovered() && enabled;
    let soften = |c: Color32| if hovered { c.lerp_to_gamma(t.bg, 0.16) } else { c };
    let (fill, color) = match kind {
        Kind::Primary => (soften(t.invert_bg), t.invert_fg),
        Kind::Accent => (if hovered { t.accent.lerp_to_gamma(Color32::WHITE, 0.1) } else { t.accent }, Color32::WHITE),
        Kind::Danger => (soften(t.bad), if t.dark { t.invert_fg } else { Color32::WHITE }),
        Kind::Secondary => (if hovered { t.sunken_hover } else { t.sunken }, t.ink),
    };
    // Disabled: the whole button at half strength.
    let fade = |c: Color32| if enabled { c } else { c.gamma_multiply(0.5) };
    ui.painter().rect_filled(rect, theme::R_CONTROL, fade(fill));
    // A taller button has bigger words.
    let size = if rect.height() > 42.0 { 15.5 } else { 14.0 };
    paint_centred(ui, rect, button_galley(ui, text, size, color), fade(color));
    focus_ring(ui, &resp, theme::R_CONTROL);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
    if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

/// One option in a [`cells`] group.
pub struct Cell<'a> {
    pub label: &'a str,
    pub tip: &'a str,
    /// A count after the label, and the colour it takes when it isn't zero.
    pub count: Option<(usize, Option<Color32>)>,
}

/// Mutually exclusive options side by side on one soft surface; the chosen one stands out.
/// Returns whether the choice changed.
pub fn cells<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, Cell<'_>)]) -> bool {
    let t = Tokens::get(ui.ctx());
    let mut changed = false;
    // In a right-to-left parent the row fills from the right: keep the options' order.
    let rtl = ui.layout().prefer_right_to_left();
    let ordered: Vec<&(T, Cell<'_>)> = if rtl { options.iter().rev().collect() } else { options.iter().collect() };
    let surface = ui.painter().add(egui::Shape::Noop);
    let mut whole = Rect::NOTHING;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (opt, cell) in ordered {
            let on = *value == *opt;
            let label = line(ui, cell.label, 13.5, theme::medium(), 0.0, t.ink, f32::INFINITY);
            let count = cell.count.map(|(n, highlight)| {
                let c = if on { t.invert_fg.gamma_multiply(0.65) } else { highlight.filter(|_| n > 0).unwrap_or(t.faint) };
                (line(ui, &n.to_string(), 13.5, theme::medium(), 0.0, c, f32::INFINITY), c)
            });
            let w = label.size().x + count.as_ref().map_or(0.0, |(g, _)| g.size().x + 7.0) + 26.0;
            let (rect, resp) = ui.allocate_exact_size(vec2(w, theme::CONTROL_H), Sense::click());
            whole = whole.union(rect);
            let (fill, ink) = match (on, resp.hovered()) {
                (true, _) => (t.invert_bg, t.invert_fg),
                (false, true) => (t.sunken_hover, t.ink_strong),
                (false, false) => (Color32::TRANSPARENT, t.muted),
            };
            ui.painter().rect_filled(rect.shrink(3.0), CornerRadius::same(8), fill);
            let text_rect = rect.shrink2(vec2(13.0, 0.0));
            let label_w = label.size().x;
            paint_left(ui, text_rect, label, ink);
            if let Some((g, c)) = count {
                paint_left(ui, text_rect.with_min_x(text_rect.left() + label_w + 7.0), g, c);
            }
            let name = match cell.count {
                Some((n, _)) => format!("{} {n}", cell.label),
                None => cell.label.to_string(),
            };
            focus_ring(ui, &resp, theme::R_CONTROL);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, &name));
            if resp.on_hover_text(cell.tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
                *value = *opt;
                changed = true;
            }
        }
    });
    if whole.is_positive() {
        ui.painter().set(surface, egui::epaint::RectShape::filled(whole, theme::R_CONTROL, t.sunken));
    }
    changed
}

/// A caption over a slanted progress bar, one control high. Without a `fraction` the bar runs
/// along to say that work is going on.
pub fn progress(ui: &mut Ui, fraction: Option<f32>, caption: &str, color: Color32, width: f32) {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(width, theme::CONTROL_H), Sense::hover());
    let bar = Rect::from_min_size(egui::pos2(rect.left(), rect.bottom() - 8.0), vec2(width, 6.0));
    let span = fraction.map_or_else(|| paint::running(ui), |f| 0.0..=f);
    paint::progress(ui.painter(), bar, span, t.line, color);
    let text = line(ui, caption, theme::SMALL, theme::medium(), 0.0, t.muted, width);
    ui.painter().galley(egui::pos2(rect.left(), rect.top() + 3.0), text, t.muted);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ProgressIndicator, true, caption));
}

pub fn human_bytes(n: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let n = n as f64;
    if n >= 1024.0 * MB {
        format!("{:.1} GB", n / (1024.0 * MB))
    } else if n >= MB {
        format!("{:.0} MB", n / MB)
    } else {
        format!("{:.0} KB", (n / 1024.0).max(1.0))
    }
}

/// The "…" button that opens an app's menu.
pub fn more_menu<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) {
    let resp = icon_button(ui, Icon::More, "…", theme::CONTROL_H, false);
    menu_under(&resp, add_contents);
}

/// The menu a click on `button` opens.
pub fn menu_under<R>(button: &Response, add_contents: impl FnOnce(&mut Ui) -> R) {
    egui::Popup::menu(button).show(|ui| {
        ui.set_min_width(210.0);
        add_contents(ui)
    });
}

/// The same menu, for a right click anywhere on `surface`.
pub fn context_menu<R>(surface: &Response, add_contents: impl FnOnce(&mut Ui) -> R) {
    egui::Popup::context_menu(surface).show(|ui| {
        ui.set_min_width(210.0);
        add_contents(ui)
    });
}

/// Kojalytics's social accounts as a row of small monochrome icons (faint, brighter on hover).
/// In a right-to-left layout they still read left to right.
pub fn social_icons(ui: &mut Ui, size: f32) {
    let t = Tokens::get(ui.ctx());
    let rtl = ui.layout().prefer_right_to_left();
    let services = artcraft_launcher_core::catalog::SOCIAL;
    let ordered: Vec<&(&str, &str)> = if rtl { services.iter().rev().collect() } else { services.iter().collect() };
    for (name, url) in ordered {
        let Some(icon) = crate::icons::social(name) else { continue };
        let pad = 4.0;
        let (rect, resp) = ui.allocate_exact_size(vec2(size + 2.0 * pad, size + 2.0 * pad), Sense::click());
        let color = if resp.hovered() { t.ink_strong } else { t.faint };
        egui::Image::new(icon).tint(color).paint_at(ui, rect.shrink(pad));
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, true, *name));
        let resp =
            resp.on_hover_text(crate::i18n::fmt(tl!("Kojalytics on {name}"), &[("name", name)])).on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(*url));
        }
    }
}

/// An app's word without the "Koja" before it: "Write".
pub fn word(app: &artcraft_launcher_core::CraftApp) -> &'static str {
    app.name.strip_prefix("Koja ").unwrap_or(app.name)
}

/// An app's name as kojalytics.com sets it: the K mark, as tall as a capital letter and standing on
/// the baseline, then the app's word: "Koja Write" shows as K Write. Screen readers get the name in
/// words.
pub fn wordmark(ui: &mut Ui, app: &artcraft_launcher_core::CraftApp, size: f32) -> Response {
    let t = Tokens::get(ui.ctx());
    let galley = line(ui, word(app), size, theme::display(), -0.03 * size, t.ink_strong, f32::INFINITY);
    // The site's .kmark: 0.7em × 0.72em, then 0.24em of space before the word.
    let (mark, gap) = (vec2(0.7 * size, 0.72 * size), 0.24 * size);
    let (rect, resp) = ui.allocate_exact_size(vec2(mark.x + gap + galley.size().x, galley.size().y), Sense::hover());
    let text_pos = egui::pos2(rect.left() + mark.x + gap, rect.top());
    let baseline = galley.rows.first().and_then(|r| r.row.glyphs.first().map(|g| r.pos.y + g.pos.y)).unwrap_or(galley.size().y * 0.8);
    let mark_rect = Rect::from_min_size(egui::pos2(rect.left(), rect.top() + baseline - mark.y), mark);
    egui::Image::new(crate::icons::koja_k_mark(t.dark)).paint_at(ui, mark_rect);
    ui.painter().galley(text_pos, galley, t.ink_strong);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, app.name));
    resp
}

/// A heading in the display face, its letters a little closer.
pub fn heading(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text).size(size).family(theme::display()).color(color).extra_letter_spacing(-0.03 * size)
}
