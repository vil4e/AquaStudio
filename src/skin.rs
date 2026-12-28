use crate::scene::{Kind, rgb};
use eframe::egui::*;

pub const INK: u32 = 0x164465;
pub const MUTED: u32 = 0x447596;
pub const BLUE: u32 = 0x086db2;
pub const WHITE: u32 = 0xffffff;
pub fn col(c: u32) -> Color32 {
    let [r, g, b] = rgb(c);
    Color32::from_rgb(r, g, b)
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (family, file) in [
        (FontFamily::Proportional, "segoeui.ttf"),
        (FontFamily::Name("bold".into()), "segoeuib.ttf"),
        (FontFamily::Name("logo".into()), "segoeuiz.ttf"),
    ] {
        let key = file.to_string();
        if let Ok(data) = std::fs::read(std::path::Path::new("C:/Windows/Fonts").join(file)) {
            f.font_data
                .insert(key.clone(), FontData::from_owned(data).into());
            let mut fallbacks = f.families[&FontFamily::Proportional].clone();
            fallbacks.insert(0, key);
            f.families.insert(family, fallbacks);
        } else {
            f.families
                .insert(family, f.families[&FontFamily::Proportional].clone());
        }
    }
    ctx.set_fonts(f);
    ctx.set_visuals(Visuals::light());
    ctx.global_style_mut(|s| {
        s.visuals.override_text_color = Some(col(INK));
        s.visuals.extreme_bg_color = Color32::WHITE;
        s.visuals.selection.bg_fill = col(0x81cef6);
        s.visuals.widgets.open.weak_bg_fill = col(0x9edfff);
        s.visuals.widgets.inactive.weak_bg_fill = col(0xe4f6ff);
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1., col(0x90c1de));
        s.visuals.widgets.inactive.fg_stroke = Stroke::new(1., col(INK));
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
        s.spacing.interact_size = vec2(36., 25.);
    });
}
pub fn text(p: &Painter, pos: Pos2, align: Align2, s: impl ToString, sz: f32, c: u32, bold: bool) {
    let font = if bold {
        FontId::new(sz, FontFamily::Name("bold".into()))
    } else {
        FontId::proportional(sz)
    };
    p.text(pos, align, s, font, col(c));
}
pub fn label(p: &Painter, x: f32, y: f32, s: impl ToString, size: f32, c: u32, bold: bool) {
    text(p, pos2(x, y), Align2::LEFT_CENTER, s, size, c, bold);
}
pub fn edge(p: &Painter, r: Rect, round: u8, c: u32) {
    p.rect_stroke(r, round, (1., col(c)), StrokeKind::Inside);
}
pub fn grad(p: &Painter, r: Rect, radius: f32, stops: &[(f32, u32)]) {
    let mut mesh = Mesh::default();
    let rad = radius.min(r.width() * 0.5).min(r.height() * 0.5);
    let rows = (rad * 1.7).ceil() as usize + 2;
    let mut ys = Vec::with_capacity(2 * rows + stops.len());
    for i in 0..rows {
        let y = rad * i as f32 / rows as f32;
        ys.extend([y, r.height() - y])
    }
    for (h, _) in stops {
        ys.push(r.height() * h)
    }
    ys.sort_by(f32::total_cmp);
    ys.dedup();
    for (i, y) in ys.into_iter().enumerate() {
        let h = y / r.height();
        let j = stops.partition_point(|x| x.0 < h).clamp(1, stops.len() - 1);
        let (a, ca) = stops[j - 1];
        let (b, cb) = stops[j];
        let c = col(ca).lerp_to_gamma(col(cb), ((h - a) / (b - a)).clamp(0., 1.));
        let dy = (rad - y.min(r.height() - y)).max(0.);
        let dx = rad - (rad * rad - dy * dy).max(0.).sqrt();
        mesh.colored_vertex(pos2(r.left() + dx, r.top() + y), c);
        mesh.colored_vertex(pos2(r.right() - dx, r.top() + y), c);
        if i > 0 {
            let n = (i * 2) as u32;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n, n - 1, n + 1)
        }
    }
    p.add(Shape::mesh(mesh));
}
pub fn glass(p: &Painter, r: Rect, round: u8, tone: u8) {
    let (colors, border) = match tone {
        1 => ([0x9ce8ff, 0x39b6fb, 0x0689db, 0x11c6fb], 0x076cbb),
        2 => ([0xd9ff99, 0x97e038, 0x54b607, 0x97ed22], 0x468c05),
        3 => ([0xffb39c, 0xfd7664, 0xdc3b21, 0xff7655], 0xb5301a),
        4 => ([0xffffff, 0xf7feff, 0xc6eeff, 0xebfcff], 0x3eaae5),
        _ => ([0xffffff, 0xeaf9ff, 0xc9e8fa, 0xedfaff], 0x7eafce),
    };
    p.rect_filled(
        r.translate(vec2(0., 1.)),
        round,
        Color32::from_black_alpha(32),
    );
    grad(
        p,
        r,
        round as f32,
        &[
            (0., colors[0]),
            (0.46, colors[1]),
            (0.49, colors[2]),
            (1., colors[3]),
        ],
    );
    edge(p, r, round, border);
    p.rect_stroke(
        r.shrink(1.),
        round.saturating_sub(1),
        (1., Color32::from_white_alpha(175)),
        StrokeKind::Inside,
    );
}
fn ellipse(p: &Painter, o: Pos2, x: f32, y: f32, c: Color32) {
    p.add(Shape::ellipse_filled(o, vec2(x, y), c));
}
pub fn orb(p: &Painter, o: Pos2, r: f32, c: u32) {
    let bounds = Rect::from_center_size(o, Vec2::splat(2. * r));
    grad(
        p,
        bounds,
        r,
        &[
            (0., 0xf4ffff),
            (0.18, c),
            (0.64, shade(c, 0.71)),
            (1., 0x8bf8ff),
        ],
    );
    p.circle_stroke(o, r, (1., col(shade(c, 0.69))));
    ellipse(
        p,
        o - vec2(0., 0.42 * r),
        r * 0.72,
        r * 0.405,
        Color32::from_white_alpha(89),
    );
    ellipse(
        p,
        o - vec2(r * 0.32, 0.54 * r),
        r * 0.22,
        r * 0.126,
        Color32::WHITE,
    );
    ellipse(
        p,
        o + vec2(r * 0.055, r * 0.71),
        r * 0.42,
        r * 0.091,
        Color32::from_white_alpha(151),
    );
}
fn shade(c: u32, a: f32) -> u32 {
    let [r, g, b] = rgb(c).map(|x| (x as f32 * a) as u8);
    u32::from_be_bytes([0, r, g, b])
}
fn poly(p: &Painter, pts: Vec<Pos2>, c: u32) {
    p.add(Shape::convex_polygon(pts, col(c), Stroke::NONE));
}
pub fn icon(p: &Painter, o: Pos2, r: f32, k: Kind) {
    use Kind::*;
    let q = |x, y| o + vec2(x, y) * r;
    match k {
        Spawn => {
            ellipse(p, q(-0.19, -0.75), r * 0.28, r * 0.14, col(0x75c81c));
            ellipse(p, q(0.19, -0.78), r * 0.28, r * 0.16, col(0x99df1a));
            orb(p, q(0., 0.1), r * 0.8, 0x00afff);
            for i in [-0.24, 0.24] {
                ellipse(p, q(i, 0.12), r * 0.075, r * 0.145, col(0x003977))
            }
        }
        Star => {
            for i in 0..5 {
                let a = std::f32::consts::TAU * i as f32 / 5.;
                let pt = |a: f32, m: f32| q(a.sin() * m, -a.cos() * m);
                let tip = pt(a, 1.0);
                poly(p, vec![o, pt(a - 0.628, 0.5), tip], 0xffdd1b);
                poly(p, vec![o, tip, pt(a + 0.628, 0.5)], 0xffa400);
            }
            ellipse(p, q(-0.14, -0.19), 0.14 * r, 0.1 * r, col(0xfff9cc));
        }
        Tree => {
            p.rect_filled(
                Rect::from_two_pos(q(-0.13, 0.), q(0.13, 0.91)),
                2,
                col(0xb17333),
            );
            for (x, y) in [(-0.32, -0.12), (0.32, -0.12), (0., -0.51)] {
                orb(p, q(x, y), r * 0.47, 0x7ad314)
            }
        }
        Bubble => orb(p, o, r * 0.84, 0x68ddff),
        Island | Spring => {
            for j in (0..=5).rev() {
                ellipse(
                    p,
                    q(0., -0.14 + j as f32 * 0.11),
                    r * 0.95,
                    r * 0.42,
                    col(if k == Island {
                        if j > 1 { 0xc78a45 } else { 0x67bb11 }
                    } else if j > 1 {
                        0xc62d76
                    } else {
                        0xff599c
                    }),
                )
            }
            ellipse(
                p,
                q(0., -0.2),
                r * 0.91,
                r * 0.36,
                col(if k == Island { 0x9cea21 } else { 0xff9ac1 }),
            );
            ellipse(p, q(-0.25, -0.34), r * 0.33, r * 0.07, Color32::WHITE);
        }
        Gate => {
            p.circle_stroke(o, r * 0.71, (r * 0.33, col(0x02aecc)));
            p.circle_stroke(o - vec2(0., 0.065 * r), r * 0.72, (r * 0.16, col(0x68fff1)));
        }
        Flowers => {
            for i in 0..6 {
                let a = i as f32 * 1.047;
                p.circle_filled(q(0.55 * a.sin(), 0.55 * a.cos()), r * 0.37, col(0xff79ad));
            }
            orb(p, o, 0.39 * r, 0xffc400);
        }
        Turbine => {
            let hub = q(0., -0.12);
            p.line_segment([hub, q(0., 0.95)], (0.15 * r, col(0x639ab8)));
            for i in 0..3 {
                let a = i as f32 * 2.094;
                p.line_segment(
                    [hub, q(0.88 * a.sin(), -0.12 - 0.88 * a.cos())],
                    (0.22 * r, col(0x45b7ee)),
                );
            }
            orb(p, hub, 0.23 * r, 0xffb400);
        }
        Block => {
            poly(
                p,
                vec![q(-0.86, -0.35), q(0., -0.8), q(0.86, -0.35), q(0., 0.11)],
                0x72ecff,
            );
            poly(
                p,
                vec![q(-0.86, -0.35), q(0., 0.11), q(0., 0.89), q(-0.86, 0.46)],
                0x12b4e0,
            );
            poly(
                p,
                vec![q(0.86, -0.35), q(0., 0.11), q(0., 0.89), q(0.86, 0.46)],
                0x147fca,
            );
        }
    }
}
pub fn button(ui: &mut Ui, r: Rect, s: &str, tone: u8, tip: &str) -> bool {
    let a = ui
        .interact(r, ui.scope_id().with((s, tip)), Sense::click())
        .on_hover_text(tip)
        .on_hover_cursor(CursorIcon::PointingHand);
    let over = a.hovered();
    let p = ui.painter();
    let r = if a.is_pointer_button_down_on() {
        r.translate(vec2(0., 1.))
    } else {
        r
    };
    glass(p, r, 9, if over && tone == 0 { 4 } else { tone });
    if over {
        p.rect_filled(r.shrink(1.), 8, Color32::from_white_alpha(39));
    }
    let center = r.center();
    let sz = if tone == 2 { 16. } else { 14. };
    if tone != 0 {
        text(
            p,
            center + vec2(0., 1.),
            Align2::CENTER_CENTER,
            s,
            sz,
            if tone == 2 { 0x437900 } else { BLUE },
            true,
        )
    }
    text(
        p,
        center,
        Align2::CENTER_CENTER,
        s,
        sz,
        if tone == 0 { INK } else { WHITE },
        true,
    );
    a.clicked()
}
pub fn panel(p: &Painter, r: Rect, s: &str) {
    p.rect_filled(r.translate(vec2(0., 2.)), 11, Color32::from_black_alpha(16));
    p.rect_filled(r, 11, Color32::from_rgba_unmultiplied(244, 253, 255, 196));
    p.rect_stroke(
        r.shrink(1.),
        10,
        (1., Color32::from_white_alpha(203)),
        StrokeKind::Inside,
    );
    glass(p, rect(r.left(), r.top(), r.width(), 34.), 9, 1);
    edge(p, r, 10, 0x68a6cc);
    label(p, r.left() + 13., r.top() + 17., s, 15., WHITE, true);
}
