use crate::skin::{BLUE, WHITE, col, glass, grad, label, rect, text};
use eframe::egui::{viewport::ResizeDirection, *};

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    New,
    Open,
    Save,
    Undo,
    Redo,
    Export,
    Play,
}

pub fn glint(p: &Painter, center: Pos2, r: f32) {
    for d in [Vec2::X, Vec2::Y] {
        let v = d.rot90() * r * 0.19;
        for sign in [1., -1.] {
            p.add(Shape::convex_polygon(
                vec![center - v, center + d * sign * r, center + v],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }
    }
}
pub fn bubble(p: &Painter, o: Pos2, r: f32) {
    p.circle(
        o,
        r,
        Color32::from_white_alpha(17),
        (1., Color32::from_white_alpha(144)),
    );
    p.add(Shape::ellipse_filled(
        o - vec2(0.18, 0.52) * r,
        vec2(0.55, 0.27) * r,
        Color32::from_white_alpha(90),
    ));
    p.circle_filled(o - vec2(0.36, 0.51) * r, 0.13 * r, Color32::WHITE);
    p.add(Shape::ellipse_filled(
        o + vec2(0.1, 0.77) * r,
        vec2(0.37, 0.085) * r,
        Color32::from_white_alpha(151),
    ));
}

fn sky(p: &Painter, w: f32) {
    let p = &p.with_clip_rect(rect(0., 0., w, 64.));
    grad(
        p,
        rect(0., 0., w, 64.),
        0.,
        &[
            (0., 0x9defff),
            (0.045, 0x51ceff),
            (0.28, 0x139ce9),
            (0.54, 0x0578d4),
            (0.82, 0x038ddd),
            (0.96, 0x21c7f8),
            (1., 0x037cba),
        ],
    );
    for (phase, alpha) in [(0., 45), (1.4, 31), (-1.6, 20)] {
        let mut mesh = Mesh::default();
        let mut points = Vec::new();
        for i in 0..=160 {
            let x = i as f32 / 160. * w;
            let y = 36. + 21. * (x * 0.008 + phase).sin() + 11. * (x * 0.014 - phase).sin();
            let q = pos2(x, y);
            points.push(q);
            mesh.colored_vertex(q, Color32::from_white_alpha(alpha));
            mesh.colored_vertex(q - vec2(0., 38.), Color32::TRANSPARENT);
            if i != 0 {
                let n = i * 2;
                mesh.add_triangle(n - 2, n - 1, n);
                mesh.add_triangle(n - 1, n, n + 1)
            }
        }
        p.add(Shape::mesh(mesh));
        p.add(Shape::line(
            points,
            Stroke::new(1., Color32::from_white_alpha(alpha + 28)),
        ));
    }
    for j in 0..8 {
        for i in 0..(w / 6.) as usize {
            let x = i as f32 * 6.;
            let y = 63. - j as f32 * 6.;
            let k = (0.65 + 0.37 * (x * 0.024).sin() - j as f32 * 0.13).max(0.);
            if k > 0.12 {
                p.circle_filled(pos2(x, y), k * 1.65, Color32::from_white_alpha(68));
            }
        }
    }
}

fn brand(p: &Painter) {
    let o = pos2(36., 32.);
    p.circle_filled(o + vec2(0., 1.5), 24., Color32::from_black_alpha(55));
    grad(
        p,
        Rect::from_center_size(o, Vec2::splat(46.)),
        23.,
        &[
            (0., 0x86f3ff),
            (0.28, 0x0086ee),
            (0.56, 0x40dbff),
            (0.71, 0xd6fffa),
            (1., 0x008bd8),
        ],
    );
    // Two curved hills, clipped to the glass sphere.
    for (shift, top, bottom) in [(-6., 0x99ef32, 0x1a9900), (7., 0xdcff41, 0x35b804)] {
        let mut mesh = Mesh::default();
        for i in 0..=44 {
            let x = i as f32 - 22.;
            let y = (484. - x * x).sqrt();
            let h = (3.5 + 0.015 * (x - shift) * (x - shift) + shift * 0.33).min(y);
            mesh.colored_vertex(o + vec2(x, h), col(top));
            mesh.colored_vertex(o + vec2(x, y), col(bottom));
            if i > 0 {
                let n = 2 * i;
                mesh.add_triangle(n - 2, n - 1, n);
                mesh.add_triangle(n - 1, n, n + 1)
            }
        }
        p.add(Shape::mesh(mesh));
    }
    p.circle_stroke(o, 23., (1.4, Color32::WHITE));
    bubble(p, o, 21.5);
    bubble(p, o + vec2(22., -17.), 6.);
    glint(p, o + vec2(14., -5.), 5.);
    for (y, c) in [(31., 0x005395), (29.5, WHITE)] {
        p.text(
            pos2(68., y),
            Align2::LEFT_CENTER,
            "Aqua",
            FontId::new(32., FontFamily::Name("logo".into())),
            col(c),
        );
        label(p, 152., y + 4., "Studio", 18., c, false);
    }
}
fn symbol(p: &Painter, o: Pos2, a: Action) {
    use Action::*;
    let at = |x, y| o + vec2(x, y);
    let stroke = Stroke::new(1.6, col(BLUE));
    let white = Stroke::new(2., Color32::WHITE);
    match a {
        New => {
            p.rect(
                rect(o.x - 7., o.y - 8., 12., 16.),
                2,
                Color32::WHITE,
                stroke,
                StrokeKind::Middle,
            );
            p.circle_filled(at(4., 4.), 5.5, col(0x55b800));
            p.line_segment([at(1., 4.), at(7., 4.)], white);
            p.line_segment([at(4., 1.), at(4., 7.)], white);
        }
        Open => {
            p.rect_filled(rect(o.x - 9., o.y - 7., 8., 6.), 1, col(0xe58e06));
            p.rect_filled(rect(o.x - 9., o.y - 5., 17., 12.), 2, col(0xffb62a));
            p.add(Shape::convex_polygon(
                vec![at(-8., 6.), at(-6., -2.), at(10., -2.), at(8., 6.)],
                col(0xffdb56),
                (1., col(0xcd8502)),
            ));
        }
        Save => {
            p.rect_filled(rect(o.x - 8., o.y - 8., 16., 16.), 2, col(0x147ac5));
            p.rect_filled(rect(o.x - 5., o.y - 8., 9., 6.), 1, col(0xb8edff));
            p.rect_filled(rect(o.x + 1., o.y - 7., 2., 4.), 0, col(0x095584));
            p.rect_filled(rect(o.x - 5., o.y + 1., 10., 6.), 1, col(WHITE));
            p.line_segment([at(-3., 4.), at(3., 4.)], (1., col(0x76b5e0)));
        }
        Undo | Redo => {
            let side = if a == Undo { 1. } else { -1. };
            let pt = |x: f32, y| at(side * x, y);
            let mut curve = vec![pt(-5., -3.)];
            for i in 0..=16 {
                let angle = i as f32 * 0.104;
                curve.push(pt(-1. + 8. * angle.sin(), 5. - 8. * angle.cos()));
            }
            p.add(Shape::line(curve, Stroke::new(2.3, col(BLUE))));
            p.add(Shape::convex_polygon(
                vec![pt(-9., -3.), pt(-2., -8.5), pt(-2., 2.5)],
                col(BLUE),
                Stroke::NONE,
            ));
        }
        Export => {
            p.add(Shape::line(
                vec![at(-8., 2.), at(-8., 7.), at(8., 7.), at(8., 2.)],
                white,
            ));
            p.line_segment([at(0., 2.), at(0., -8.)], white);
            p.add(Shape::line(
                vec![at(-5., -3.), at(0., -8.), at(5., -3.)],
                white,
            ));
        }
        Play => {
            p.add(Shape::convex_polygon(
                vec![at(-5., -8.), at(8., 0.), at(-5., 8.)],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }
    }
}
fn tool(ui: &mut Ui, r: Rect, a: Action, title: &str, hint: &str) -> bool {
    let res = ui
        .interact(r, ui.scope_id().with(("tool", a as u8)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(hint);
    let p = ui.painter();
    let r = if res.is_pointer_button_down_on() {
        r.translate(vec2(0., 1.))
    } else {
        r
    };
    let tone = match a {
        Action::Play => 2,
        Action::Export => 1,
        _ if res.hovered() => 4,
        _ => 0,
    };
    glass(
        p,
        r,
        if title.is_empty() || tone == 2 {
            18
        } else {
            11
        },
        tone,
    );
    if res.hovered() {
        p.rect_filled(r.shrink(1.), 16, Color32::from_white_alpha(38));
    }
    if title.is_empty() {
        symbol(p, r.center(), a)
    } else {
        symbol(
            p,
            r.left_center() + vec2(if tone == 2 { 24. } else { 20. }, 0.),
            a,
        );
        let pos = r.center() + vec2(12., 0.);
        let size = if tone == 2 { 16. } else { 14. };
        let dark = matches!(tone, 1 | 2);
        if dark {
            text(
                p,
                pos + Vec2::Y,
                Align2::CENTER_CENTER,
                title,
                size,
                if tone == 2 { 0x417900 } else { 0x005095 },
                true,
            )
        }
        text(
            p,
            pos,
            Align2::CENTER_CENTER,
            title,
            size,
            if dark { WHITE } else { 0x104365 },
            true,
        );
    }
    res.clicked()
}

pub fn toolbar(ui: &mut Ui) -> Option<Action> {
    use Action::*;
    let w = ui.max_rect().width();
    let p = ui.painter().clone();
    sky(&p, w);
    brand(&p);
    let compact = w < 1160.;
    let mut x = 223.;
    let mut action = None;
    for (a, width, title, hint) in [
        (New, 97., "Новая", "Новая сцена   Ctrl+N"),
        (Open, 112., "Открыть", "Открыть сцену   Ctrl+O"),
        (
            Save,
            129.,
            "Сохранить",
            "Ctrl+S   •   Сохранить как   Ctrl+Shift+S",
        ),
        (Undo, 36., "", "Отменить   Ctrl+Z"),
        (Redo, 36., "", "Вернуть   Ctrl+Y"),
    ] {
        if a == Undo {
            x += 7.
        }
        let width = if compact { 36. } else { width };
        if tool(
            ui,
            rect(x, 14., width, 36.),
            a,
            if compact { "" } else { title },
            hint,
        ) {
            action = Some(a)
        }
        x += width + 7.;
    }
    let right = w - 434.;
    drag_area(ui, rect(0., 5., 218., 59.));
    drag_area(ui, rect(x, 5., right - x - 4., 59.));
    if right - x > 103. {
        for (dx, dy, r) in [
            (0., 0., 14.),
            (20., -15., 6.5),
            (-24., 9., 4.),
            (31., 4., 3.),
        ] {
            bubble(&p, pos2((right + x) * 0.5 + dx, 34. + dy), r);
        }
        glint(&p, pos2((right + x) * 0.5 - 12., 25.), 6.);
    }
    if tool(
        ui,
        rect(right, 13., 144., 38.),
        Export,
        "Экспорт EXE",
        "Собрать игру в новый файл",
    ) {
        action = Some(Export)
    }
    if tool(
        ui,
        rect(right + 154., 12., 122., 40.),
        Play,
        "Играть",
        "Запустить   F5",
    ) {
        action = Some(Play)
    }
    p.line_segment(
        [pos2(w - 144., 13.), pos2(w - 144., 51.)],
        (1., Color32::from_white_alpha(141)),
    );
    action
}

fn maximized(ui: &Ui) -> bool {
    ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false))
}
pub fn drag_area(ui: &Ui, r: Rect) {
    let a = ui.interact(
        r,
        ui.scope_id().with(("caption", r.left() as i32)),
        Sense::click_and_drag(),
    );
    if a.double_clicked() {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Maximized(!maximized(ui)));
    } else if a.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}
pub fn window_buttons(ui: &Ui, y: f32) -> bool {
    let max = maximized(ui);
    let w = ui.max_rect().width();
    let p = ui.painter();
    for (i, hint) in [
        "Свернуть",
        if max {
            "Восстановить"
        } else {
            "Развернуть"
        },
        "Закрыть",
    ]
    .into_iter()
    .enumerate()
    {
        let o = pos2(w - 113. + 40. * i as f32, y);
        let a = ui
            .interact(
                Rect::from_center_size(o, Vec2::splat(38.)),
                ui.scope_id().with(("caption-btn", i)),
                Sense::click(),
            )
            .on_hover_text(hint);
        let o = if a.is_pointer_button_down_on() {
            o + Vec2::Y
        } else {
            o
        };
        let r = if a.hovered() { 17. } else { 15.5 };
        glass(
            p,
            Rect::from_center_size(o, Vec2::splat(2. * r)),
            17,
            if i == 2 { 3 } else { 1 },
        );
        if a.hovered() {
            p.circle_filled(o, r - 1., Color32::from_white_alpha(48));
        }
        let stroke = Stroke::new(2., Color32::WHITE);
        match i {
            0 => {
                p.line_segment([o + vec2(-5., 3.), o + vec2(5., 3.)], stroke);
            }
            1 if max => {
                p.add(Shape::line(
                    vec![
                        o + vec2(-2., -3.),
                        o + vec2(-2., -6.),
                        o + vec2(6., -6.),
                        o + vec2(6., 2.),
                        o + vec2(3., 2.),
                    ],
                    stroke,
                ));
                p.rect_stroke(
                    Rect::from_center_size(o + vec2(-1.5, 1.5), Vec2::splat(8.)),
                    1,
                    stroke,
                    StrokeKind::Middle,
                );
            }
            1 => {
                p.rect_stroke(
                    Rect::from_center_size(o, Vec2::splat(10.)),
                    1,
                    stroke,
                    StrokeKind::Middle,
                );
            }
            _ => {
                for d in [vec2(5., 5.), vec2(5., -5.)] {
                    p.line_segment([o - d, o + d], (2.5, Color32::WHITE));
                }
            }
        }
        if a.clicked() {
            ui.ctx().send_viewport_cmd(match i {
                0 => ViewportCommand::Minimized(true),
                1 => ViewportCommand::Maximized(!max),
                _ => return true,
            });
        }
    }
    false
}
pub fn resize_edges(ui: &Ui) {
    use ResizeDirection::*;
    if maximized(ui) {
        return;
    }
    let w = ui.max_rect().width();
    let h = ui.max_rect().height();
    for (dir, r, cursor) in [
        (
            North,
            rect(11., 0., w - 22., 5.),
            CursorIcon::ResizeVertical,
        ),
        (
            South,
            rect(11., h - 5., w - 22., 5.),
            CursorIcon::ResizeVertical,
        ),
        (
            West,
            rect(0., 11., 5., h - 22.),
            CursorIcon::ResizeHorizontal,
        ),
        (
            East,
            rect(w - 5., 11., 5., h - 22.),
            CursorIcon::ResizeHorizontal,
        ),
        (NorthWest, rect(0., 0., 11., 11.), CursorIcon::ResizeNwSe),
        (
            SouthEast,
            rect(w - 11., h - 11., 11., 11.),
            CursorIcon::ResizeNwSe,
        ),
        (
            NorthEast,
            rect(w - 11., 0., 11., 11.),
            CursorIcon::ResizeNeSw,
        ),
        (
            SouthWest,
            rect(0., h - 11., 11., 11.),
            CursorIcon::ResizeNeSw,
        ),
    ] {
        let a = ui
            .interact(r, ui.scope_id().with(("resize", dir as u8)), Sense::drag())
            .on_hover_cursor(cursor);
        if a.drag_started_by(PointerButton::Primary) {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::BeginResize(dir))
        }
    }
}
