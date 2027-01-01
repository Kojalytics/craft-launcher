//! Shapes egui doesn't have: an app's coloured tile with the slanted stroke of the K, and the
//! slanted progress bar. Everything is a few triangles and one tiny texture per tile, so a frame
//! costs next to nothing.

use artcraft_launcher_core::CraftApp;
use egui::epaint::{Mesh, RectShape};
use egui::{Color32, Painter, Pos2, Rect, Shape, TextureHandle, TextureOptions, Ui, pos2, vec2};

use crate::theme;

/// The stroke's corners in a 150-point square at the tile's bottom right.
const SLASH: [[f32; 2]; 4] = [[62.0, 62.0], [106.0, 62.0], [158.0, 150.0], [114.0, 150.0]];
const SLASH_BOX: f32 = 150.0;
/// How far a progress bar's end leans, per point of its height.
const LEAN: f32 = 0.55;

/// An app's tile: its colour from light to deep, leaning a little, and the K's stroke in white at
/// the bottom right, as strong as `slash` (0–1).
pub(crate) fn tile(ui: &Ui, app: &CraftApp, rect: Rect, slash: f32) {
    let texture = ramp(ui.ctx(), app);
    // Half a texel in from the edges, so the colour there doesn't wander.
    let uv = Rect::from_min_max(pos2(0.5 / RAMP_W as f32, 0.5 / RAMP_H as f32), pos2(1.0 - 0.5 / RAMP_W as f32, 1.0 - 0.5 / RAMP_H as f32));
    let painter = ui.painter();
    painter.add(RectShape::filled(rect, theme::R_TILE, Color32::WHITE).with_texture(texture.id(), uv));
    if slash <= 0.0 {
        return;
    }
    let scale = slash_scale(rect.width(), rect.height());
    let origin = rect.max - vec2(SLASH_BOX, SLASH_BOX) * scale;
    let stroke: Vec<Pos2> = SLASH.iter().map(|&[x, y]| origin + vec2(x, y) * scale).collect();
    let (top, bottom) = (origin.y + 62.0 * scale, rect.bottom());
    let shade = |p: Pos2| {
        let down = ((p.y - top) / (bottom - top)).clamp(0.0, 1.0);
        theme::on_tile(slash * egui::lerp(0.96..=0.22, down))
    };
    painter.add(convex(&clip(&stroke, &rounded(rect, f32::from(theme::R_TILE.se))), 1.0 / ui.ctx().pixels_per_point(), shade));
}

fn slash_scale(width: f32, height: f32) -> f32 {
    (width / 241.0).min(height / 326.0).clamp(0.5, 1.4)
}

/// How far from a tile's left edge its white stroke starts, `up` points above the bottom edge.
pub(crate) fn slash_left(width: f32, height: f32, up: f32) -> f32 {
    let scale = slash_scale(width, height);
    let [[left, top], _, _, [foot, bottom]] = SLASH;
    let down = ((SLASH_BOX - up / scale - top) / (bottom - top)).clamp(0.0, 1.0);
    width - (SLASH_BOX - egui::lerp(left..=foot, down)) * scale
}

/// The same colours over another shape (the top of an app's page).
pub(crate) fn wash(ctx: &egui::Context, app: &CraftApp, rect: Rect, radius: egui::CornerRadius) -> Shape {
    let uv = Rect::from_min_max(pos2(0.02, 0.02), pos2(0.98, 0.98));
    RectShape::filled(rect, radius, Color32::WHITE).with_texture(ramp(ctx, app).id(), uv).into()
}

/// A tile's progress along its bottom edge, following its round corners.
pub(crate) fn tile_progress(ui: &Ui, rect: Rect, span: std::ops::RangeInclusive<f32>) {
    let height = 9.0;
    let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - height), rect.max);
    let corner = rounded(rect, f32::from(theme::R_TILE.se));
    let feather = 1.0 / ui.ctx().pixels_per_point();
    let (track, fill) = (theme::tile_shade(0.28), theme::on_tile(0.96));
    ui.painter().add(convex(&clip(&slanted(bar, 0.0, 1.0), &corner), feather, |_| track));
    ui.painter().add(convex(&clip(&slanted(bar, *span.start(), *span.end()), &corner), feather, |_| fill));
}

/// A progress bar with the K's slant at its end; `span` is the filled part, from 0 to 1.
pub(crate) fn progress(painter: &Painter, bar: Rect, span: std::ops::RangeInclusive<f32>, track: Color32, fill: Color32) {
    let (start, end) = (span.start().clamp(0.0, 1.0), span.end().clamp(0.0, 1.0));
    painter.add(Shape::convex_polygon(slanted(bar, 0.0, 1.0), track, egui::Stroke::NONE));
    if end > start {
        painter.add(Shape::convex_polygon(slanted(bar, start, end), fill, egui::Stroke::NONE));
    }
}

/// The part of a bar filled while nobody knows how far the work is: it runs along, over and over.
pub(crate) fn running(ui: &Ui) -> std::ops::RangeInclusive<f32> {
    ui.ctx().request_repaint();
    let at = (ui.input(|i| i.time) * 0.7).fract() as f32 * 1.35 - 0.35;
    at.max(0.0)..=(at + 0.35).min(1.0)
}

/// The corners of a bar's part from `start` to `end`: straight at the bar's own left end, leaning
/// everywhere else.
fn slanted(bar: Rect, start: f32, end: f32) -> Vec<Pos2> {
    let lean = (bar.height() * LEAN).min(bar.width());
    let length = bar.width() - lean;
    let (l, r) = (bar.left() + length * start.clamp(0.0, 1.0), bar.left() + length * end.clamp(0.0, 1.0));
    let left_lean = if start <= 0.0 { 0.0 } else { lean };
    vec![pos2(l, bar.top()), pos2(r, bar.top()), pos2(r + lean, bar.bottom()), pos2(l + left_lean, bar.bottom())]
}

const RAMP_W: usize = 48;
const RAMP_H: usize = 64;

/// The tile's colours as a tiny picture the GPU stretches smoothly. Kept in the context it was
/// loaded into, as another window's renderer doesn't have it.
fn ramp(ctx: &egui::Context, app: &CraftApp) -> TextureHandle {
    let id = egui::Id::new("tile-ramp").with(app.id);
    if let Some(texture) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return texture;
    }
    let [light, middle, deep] = theme::tile_colors(app);
    let pixels = (0..RAMP_W * RAMP_H)
        .map(|i| {
            let (x, y) = ((i % RAMP_W) as f32 / (RAMP_W - 1) as f32, (i / RAMP_W) as f32 / (RAMP_H - 1) as f32);
            // 15° off straight down, towards the right: the top left corner is the lightest.
            let down = (0.84 * y + 0.16 * x).clamp(0.0, 1.0);
            if down < theme::TILE_MIDDLE {
                mix(light, middle, down / theme::TILE_MIDDLE)
            } else {
                mix(middle, deep, (down - theme::TILE_MIDDLE) / (1.0 - theme::TILE_MIDDLE))
            }
        })
        .collect();
    let image = egui::ColorImage::new([RAMP_W, RAMP_H], pixels);
    let texture = ctx.load_texture(format!("tile-{}", app.id), image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
    let m = |a: u8, b: u8| egui::lerp(f32::from(a)..=f32::from(b), k.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// A rounded rectangle's outline, clockwise.
fn rounded(rect: Rect, radius: f32) -> Vec<Pos2> {
    const STEPS: usize = 12;
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let inner = rect.shrink(r);
    let corners = [(inner.right_top(), -90.0), (inner.right_bottom(), 0.0), (inner.left_bottom(), 90.0), (inner.left_top(), 180.0)];
    let mut points = Vec::with_capacity(4 * (STEPS + 1));
    for (centre, from) in corners {
        for i in 0..=STEPS {
            let angle = (from + 90.0 * i as f32 / STEPS as f32).to_radians();
            points.push(centre + r * vec2(angle.cos(), angle.sin()));
        }
    }
    points
}

/// The part of the convex `subject` inside the convex `window`; both clockwise (y down).
fn clip(subject: &[Pos2], window: &[Pos2]) -> Vec<Pos2> {
    let mut shape = subject.to_vec();
    for (i, &a) in window.iter().enumerate() {
        let Some(&b) = window.get((i + 1) % window.len()) else { break };
        // How far inside the edge from `a` to `b` a point is.
        let inside = |p: Pos2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        let mut kept = Vec::with_capacity(shape.len() + 2);
        for (j, &p) in shape.iter().enumerate() {
            let Some(&q) = shape.get((j + 1) % shape.len()) else { break };
            let (dp, dq) = (inside(p), inside(q));
            if dp >= 0.0 {
                kept.push(p);
            }
            if (dp >= 0.0) != (dq >= 0.0) {
                kept.push(p + (q - p) * (dp / (dp - dq)));
            }
        }
        shape = kept;
    }
    shape.dedup_by(|a, b| a.distance(*b) < 0.01);
    while let (Some(&first), Some(&last), true) = (shape.first(), shape.last(), shape.len() > 1) {
        if first.distance(last) >= 0.01 {
            break;
        }
        shape.pop();
    }
    shape
}

/// A filled convex polygon (clockwise) whose colour depends on the place, with soft edges one
/// pixel (`feather` points) wide.
fn convex(points: &[Pos2], feather: f32, color: impl Fn(Pos2) -> Color32) -> Shape {
    let n = points.len();
    if n < 3 {
        return Shape::Noop;
    }
    let mut mesh = Mesh::default();
    for (i, &p) in points.iter().enumerate() {
        let (Some(&before), Some(&after)) = (points.get((i + n - 1) % n), points.get((i + 1) % n)) else { return Shape::Noop };
        let (n0, n1) = ((p - before).normalized().rot90(), (after - p).normalized().rot90());
        let middle = (n0 + n1) / 2.0;
        // Out along the corner's bisector, no further than two pixels at a sharp one.
        let out = middle / middle.length_sq().max(0.25) * (feather / 2.0);
        mesh.colored_vertex(p - out, color(p));
        mesh.colored_vertex(p + out, Color32::TRANSPARENT);
    }
    let n = n as u32;
    for i in 1..n - 1 {
        mesh.add_triangle(0, 2 * i, 2 * (i + 1));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        mesh.add_triangle(2 * i, 2 * i + 1, 2 * j);
        mesh.add_triangle(2 * i + 1, 2 * j, 2 * j + 1);
    }
    Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(points: &[Pos2]) -> f32 {
        (0..points.len())
            .map(|i| {
                let (a, b) = (points[i], points[(i + 1) % points.len()]);
                a.x * b.y - b.x * a.y
            })
            .sum::<f32>()
            / 2.0
    }

    fn rect(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(w, h))
    }

    #[test]
    fn outlines_run_clockwise_and_fill_their_box() {
        let r = rounded(rect(100.0, 60.0), 20.0);
        // A box less its four corners.
        let expected = 100.0 * 60.0 - (4.0 - std::f32::consts::PI) * 400.0;
        assert!((area(&r) - expected).abs() < 5.0, "{}", area(&r));
        assert!(area(&slanted(rect(100.0, 10.0), 0.0, 0.5)) > 0.0);
    }

    #[test]
    fn clipping_keeps_what_is_inside() {
        let window = rounded(rect(100.0, 100.0), 0.0);
        let half_out: Vec<Pos2> = rounded(Rect::from_min_size(pos2(50.0, 0.0), vec2(100.0, 100.0)), 0.0);
        assert!((area(&clip(&half_out, &window)) - 5000.0).abs() < 1.0);
        let outside: Vec<Pos2> = rounded(Rect::from_min_size(pos2(200.0, 0.0), vec2(10.0, 10.0)), 0.0);
        assert!(clip(&outside, &window).len() < 3);
    }

    #[test]
    fn a_bar_fills_from_end_to_end_and_never_past_them() {
        let bar = rect(200.0, 10.0);
        for (from, to) in [(0.0, 0.0), (0.0, 1.0), (0.4, 0.7), (-3.0, 9.0), (0.0, f32::EPSILON)] {
            for p in slanted(bar, from, to) {
                assert!(bar.expand(0.01).contains(p), "{from}–{to}: {p:?}");
            }
        }
        let full = slanted(bar, 0.0, 1.0);
        assert_eq!(full[0], bar.left_top());
        assert_eq!(full[2], bar.right_bottom());
    }

    #[test]
    fn the_soft_edge_lies_around_the_shape() {
        let window = rounded(rect(90.0, 90.0), 20.0);
        let corners = clip(&rounded(rect(40.0, 40.0).translate(vec2(25.0, 25.0)), 0.0), &window);
        assert_eq!(corners.len(), 4);
        let Shape::Mesh(mesh) = convex(&corners, 2.0, |_| Color32::WHITE) else { panic!("a mesh") };
        for v in &mesh.vertices {
            assert_eq!(v.color == Color32::TRANSPARENT, !rect(40.0, 40.0).translate(vec2(25.0, 25.0)).contains(v.pos), "{v:?}");
        }
    }

    #[test]
    fn a_sliver_or_nothing_is_drawn_without_trouble() {
        assert!(matches!(convex(&[], 1.0, |_| Color32::WHITE), Shape::Noop));
        assert!(matches!(convex(&[Pos2::ZERO, pos2(1.0, 0.0)], 1.0, |_| Color32::WHITE), Shape::Noop));
        assert!(!matches!(convex(&slanted(rect(40.0, 4.0), 0.0, 0.0), 0.5, |_| Color32::WHITE), Shape::Noop));
    }
}
