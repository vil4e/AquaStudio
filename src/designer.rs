use crate::skin::*;
use aqua::{
    logic::{Hud, Logic, Node, Op, WidgetType},
    scene::Kind,
};
use eframe::egui::*;

#[derive(Default)]
pub struct Design {
    pub selected: usize,
    pub widget: usize,
    link: Option<usize>,
    pan: Vec2,
    add: usize,
    hint: String,
}
fn cable(p: &Painter, a: Pos2, b: Pos2) {
    let d = vec2(((b.x - a.x).abs() * 0.44).max(45.), 0.);
    let path: Vec<_> = (0..=28)
        .map(|i| {
            let t = i as f32 / 28.;
            let j = 1. - t;
            a + (b - a) * (t * t * (3. - 2. * t)) + d * (3. * j * t * (j - t))
        })
        .collect();
    p.add(Shape::line(path.clone(), (5., col(0x064e7a))));
    p.add(Shape::line(path, (2.5, col(0x98ff50))));
}
impl Design {
    pub fn graph(&mut self, ui: &mut Ui, logic: &mut Logic) {
        let nodes = &mut logic.nodes;
        self.selected = self.selected.min(nodes.len().saturating_sub(1));
        self.link = self.link.filter(|i| *i < nodes.len());
        ui.horizontal_wrapped(|ui| {
            ComboBox::from_id_salt("node-type")
                .width(168.)
                .selected_text(Op::ALL[self.add].name())
                .show_ui(ui, |ui| {
                    for (i, op) in Op::ALL.iter().enumerate() {
                        ui.selectable_value(&mut self.add, i, op.name());
                    }
                });
            if ui
                .add_enabled(nodes.len() < 96, Button::new("+ Нода"))
                .clicked()
            {
                let n = nodes.len();
                self.selected = n;
                let x = 36. + (n % 3) as f32 * 208. - self.pan.x;
                let y = 36. + ((n / 3) % 3) as f32 * 97. - self.pan.y;
                nodes.push(Node::new(Op::ALL[self.add], x, y))
            }
            if ui
                .button("Пример")
                .on_hover_text("Добавить цепочку «Звезда → Сообщение»")
                .clicked()
                && nodes.len() <= 94
            {
                self.pan = Vec2::ZERO;
                let n = nodes.len();
                self.selected = n;
                let mut a = Node::new(Op::Star, 40., 152.);
                a.next = Some(n + 1);
                nodes.push(a);
                nodes.push(Node::new(Op::Message, 284., 152.))
            }
            if ui.button("К выделенной").clicked()
                && let Some(n) = nodes.get(self.selected)
            {
                self.pan = vec2(50. - n.x, 80. - n.y)
            }
            if ui.button("Сброс вида").clicked() {
                self.pan = Vec2::ZERO
            }
        });
        let mut remove = false;
        ui.horizontal_wrapped(|ui| {
            if let Some(n) = nodes.get_mut(self.selected) {
                ui.strong(n.op.name());
                match n.op {
                    Op::Button | Op::Call | Op::Message => {
                        ui.label(match n.op {
                            Op::Button => "ID",
                            Op::Call => "Функция",
                            _ => "Текст",
                        });
                        ui.add(
                            TextEdit::singleline(&mut n.text)
                                .char_limit(96)
                                .desired_width(175.),
                        );
                    }
                    Op::Bubbles => {
                        let mut b = n.value > 0.;
                        ui.checkbox(&mut b, "Включить");
                        n.value = if b { 1. } else { 0. };
                    }
                    _ if !n.op.event() && n.op != Op::Respawn => {
                        ui.add(DragValue::new(&mut n.value).range(0.0..=512.).speed(0.1));
                    }
                    _ => {}
                }
                if ui.button("Разорвать").clicked() {
                    n.next = None;
                    self.link = None;
                }
                remove = ui.button("Удалить").clicked()
            } else {
                ui.label("Начните с события или добавьте пример.");
            }
        });
        if remove {
            logic.remove(self.selected);
            self.link = None;
            return;
        }
        let status = if self.link.is_some() {
            "Выберите левый вход другой ноды. ПКМ отменяет соединение."
        } else if self.hint.is_empty() {
            "Правый выход → левый вход    •    Перетаскивайте ноды и фон мышью"
        } else {
            self.hint.as_str()
        };
        ui.label(status);
        let (r, bg) = ui.allocate_exact_size(
            vec2(ui.available_width(), ui.available_height().max(228.)),
            Sense::click_and_drag(),
        );
        if bg.dragged() {
            self.pan = (self.pan + bg.drag_delta()).clamp(Vec2::splat(-3400.), Vec2::splat(3400.))
        }
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        p.rect_filled(r, 9, col(0x123954));
        for x in 0..(r.width() / 19.) as usize + 1 {
            for y in 0..(r.height() / 19.) as usize + 1 {
                p.circle_filled(
                    r.min
                        + vec2(
                            self.pan.x.rem_euclid(19.) + x as f32 * 19.,
                            self.pan.y.rem_euclid(19.) + y as f32 * 19.,
                        ),
                    1.,
                    col(0x28617d),
                );
            }
        }
        let bounds =
            |n: &Node| Rect::from_min_size(r.min + self.pan + vec2(n.x, n.y), vec2(164., 64.));
        let nodes = &mut logic.nodes;
        for n in nodes.iter() {
            if let Some(i) = n.next
                && let Some(b) = nodes.get(i)
            {
                cable(&p, bounds(n).right_center(), bounds(b).left_center())
            }
        }
        if let Some(i) = self.link
            && let Some(q) = ui.ctx().pointer_hover_pos()
        {
            cable(&p, bounds(&nodes[i]).right_center(), q)
        }
        if ui.input(|i| i.pointer.secondary_clicked()) {
            self.link = None
        }
        let mut connect = None;
        for (i, n) in nodes.iter_mut().enumerate() {
            let b = bounds(n);
            if !r.intersects(b.expand(10.)) {
                continue;
            }
            let id = ui.scope_id().with(("node", i));
            let a = ui.interact(
                b.shrink2(vec2(10., 0.)).intersect(r),
                id,
                Sense::click_and_drag(),
            );
            if a.clicked() || a.dragged() {
                self.selected = i;
                self.hint.clear()
            }
            if a.dragged() {
                n.x = (n.x + a.drag_delta().x).clamp(-3400., 3400.);
                n.y = (n.y + a.drag_delta().y).clamp(-3400., 3400.)
            }
            p.rect_filled(b, 9, col(0xe9faff));
            glass(
                &p,
                rect(b.left(), b.top(), 164., 30.),
                8,
                if n.op.event() { 2 } else { 1 },
            );
            text(
                &p,
                b.center_top() + vec2(0., 15.),
                Align2::CENTER_CENTER,
                n.op.name(),
                14.,
                WHITE,
                true,
            );
            let detail = match n.op {
                Op::Message | Op::Button | Op::Call => n.text.chars().take(18).collect(),
                Op::Respawn => "Точка старта".into(),
                _ if n.op.event() => "Событие".into(),
                _ => format!("{:.2}", n.value),
            };
            text(
                &p,
                b.center() + vec2(0., 14.),
                Align2::CENTER_CENTER,
                detail,
                13.,
                INK,
                false,
            );
            if i == self.selected {
                p.rect_stroke(b.expand(2.), 11, (2., col(0xffdb33)), StrokeKind::Outside);
            }
            for (input, pos) in [(true, b.left_center()), (false, b.right_center())] {
                if input && n.op.event() {
                    continue;
                }
                let hit = Rect::from_center_size(pos, Vec2::splat(21.)).intersect(r);
                if !hit.is_positive() {
                    continue;
                }
                let a = ui
                    .interact(hit, id.with(input), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                p.circle(
                    pos,
                    if a.hovered() { 9. } else { 7. },
                    col(if input { 0x47d7ff } else { 0x9ee622 }),
                    (2., Color32::WHITE),
                );
                if a.clicked() {
                    if input {
                        if let Some(from) = self.link.take() {
                            connect = Some((from, i))
                        }
                    } else {
                        self.link = Some(i);
                        self.hint.clear();
                    }
                }
            }
        }
        if let Some((from, to)) = connect {
            if logic.can_link(from, Some(to)) {
                logic.nodes[from].next = Some(to)
            } else {
                self.hint = "Циклическое соединение отклонено".into()
            }
        }
    }
    pub fn hud(&mut self, ui: &mut Ui, items: &mut Vec<Hud>, view: Option<(TextureId, f32)>) {
        ui.horizontal_wrapped(|ui| {
            for (k, name) in [
                (WidgetType::Score, "Счёт"),
                (WidgetType::Clock, "Таймер"),
                (WidgetType::Text, "Текст"),
                (WidgetType::Button, "Кнопка"),
            ] {
                if ui
                    .add_enabled(items.len() < 32, Button::new(format!("+ {name}")))
                    .clicked()
                {
                    let mut item = Hud::new(k);
                    item.x = 0.45;
                    item.y = 0.15 + (items.len() % 6) as f32 * 0.12;
                    self.widget = items.len();
                    items.push(item);
                }
            }
            if !items.is_empty() {
                self.widget = self.widget.min(items.len() - 1);
                ComboBox::from_id_salt("HUD")
                    .width(94.)
                    .selected_text(format!("Слой {}", self.widget + 1))
                    .show_ui(ui, |ui| {
                        for i in 0..items.len() {
                            ui.selectable_value(&mut self.widget, i, format!("Слой {}", i + 1));
                        }
                    });
                if ui.button("Удалить").clicked() {
                    items.remove(self.widget);
                }
            }
        });
        if let Some(item) = items.get_mut(self.widget) {
            ui.horizontal_wrapped(|ui| {
                ui.label("Масштаб");
                ui.add(DragValue::new(&mut item.scale).speed(0.01).range(0.5..=2.0));
                ui.color_edit_button_srgb(&mut item.color);
                if matches!(item.kind, WidgetType::Button | WidgetType::Text) {
                    ui.add(
                        TextEdit::singleline(&mut item.text)
                            .char_limit(64)
                            .desired_width(154.),
                    );
                }
                if item.kind == WidgetType::Button {
                    ui.label("ID");
                    ui.add(
                        TextEdit::singleline(&mut item.key)
                            .char_limit(32)
                            .desired_width(94.),
                    );
                }
            });
        }
        ui.label("Перетащите виджет мышью. Кнопки вызывают on_button(id) и событие «Кнопка HUD».");
        let w = ui
            .available_width()
            .min(ui.available_height().max(230.) * 1.62);
        let (canvas, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), w / 1.62), Sense::hover());
        let r = Rect::from_center_size(canvas.center(), vec2(w, w / 1.62));
        ui.painter().rect_filled(r, 3, col(0x074879));
        if let Some((id, aspect)) = view {
            let uv = vec2((1.62 / aspect).min(1.), (aspect / 1.62).min(1.));
            ui.painter().image(
                id,
                r,
                Rect::from_center_size(pos2(0.5, 0.5), uv),
                Color32::WHITE,
            );
        }
        for (i, item) in items.iter_mut().enumerate() {
            let area = draw_widget(ui.painter(), r, item, 2, 5, 12.5);
            let a = ui
                .interact(
                    area,
                    ui.scope_id().with(("hud", i)),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(CursorIcon::Grab);
            if a.clicked() || a.dragged() {
                self.widget = i
            }
            if a.dragged() {
                let d = a.drag_delta() / (r.size() - area.size()).max(Vec2::splat(1.));
                item.x = (item.x + d.x).clamp(0., 1.);
                item.y = (item.y + d.y).clamp(0., 1.);
            }
            if i == self.widget {
                ui.painter().rect_stroke(
                    area.expand(2.),
                    5,
                    (2., col(0xffec56)),
                    StrokeKind::Outside,
                );
            }
        }
    }
}
pub fn draw_widget(p: &Painter, r: Rect, h: &Hud, score: usize, total: usize, time: f32) -> Rect {
    let k = h.scale * (r.width() / 1340.).clamp(0.33, 1.55);
    let w = match h.kind {
        WidgetType::Score => 157.,
        WidgetType::Clock => 117.,
        _ => ((h.text.chars().count() as f32) * 11. + 37.).clamp(107., 410.),
    };
    let size = (vec2(w, 48.) * k).min(r.size());
    let area = Rect::from_min_size(r.min + (r.size() - size) * vec2(h.x, h.y), size);
    let p = &p.with_clip_rect(area.intersect(p.clip_rect()));
    let [a, b, c] = h.color;
    let hue = |f: f32| {
        u32::from_be_bytes([
            0,
            (a as f32 * f) as u8,
            (b as f32 * f) as u8,
            (c as f32 * f) as u8,
        ])
    };
    let round = (18. * k) as u8;
    grad(
        p,
        area,
        round as f32,
        &[
            (0., 0xd6ffff),
            (0.22, hue(1.26)),
            (0.48, hue(1.05)),
            (0.5, hue(0.76)),
            (1., hue(1.18)),
        ],
    );
    edge(p, area, round, WHITE);
    let (s, dx) = match h.kind {
        WidgetType::Score => {
            icon(
                p,
                area.left_center() + vec2(k * 25., 0.),
                16. * k,
                Kind::Star,
            );
            (format!("{score} / {total}"), 17.)
        }
        WidgetType::Clock => (
            format!("{:02}:{:02}", time as u32 / 60, time as u32 % 60),
            0.,
        ),
        _ => (h.text.clone(), 0.),
    };
    for (dy, c) in [(1.3, INK), (0., WHITE)] {
        text(
            p,
            area.center() + vec2(dx, dy) * k,
            Align2::CENTER_CENTER,
            &s,
            19. * k,
            c,
            true,
        );
    }
    area
}
