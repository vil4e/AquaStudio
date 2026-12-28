use super::{
    Studio,
    titlebar::{self, Action},
};
use crate::{
    renderer::Camera,
    scene::{Game, Kind, LIMIT, Object, PALETTE, Scene, UP, V},
    skin::*,
};
use aqua::logic::{Op, WidgetType};
use eframe::egui::*;
use std::path::PathBuf;

#[derive(Default)]
pub struct Editor {
    selected: usize,
    scroll: bool,
    drag: Option<(V, V)>,
    snap: bool,
    history: Vec<Scene>,
    redo: Vec<Scene>,
    editing: bool,
    pub saved: Option<Scene>,
    pub device: String,
    note: String,
    until: f32,
    play_cam: Camera,
    distance: f32,
    elapsed: f32,
    waiting_jump: bool,
    paused: bool,
}
fn field(ui: &mut Ui, r: Rect, v: &mut f32, lo: f32, hi: f32) {
    ui.place(
        r,
        DragValue::new(v)
            .speed(0.04)
            .range(lo..=hi)
            .fixed_decimals(2),
    );
}
fn swatch(ui: &mut Ui, r: Rect, v: &mut [u8; 3]) {
    let mut u = ui.new_child(UiBuilder::new().max_rect(r));
    u.spacing_mut().interact_size = r.size();
    u.color_edit_button_srgb(v);
}
fn plane(c: Camera, ray: V, y: f32) -> Option<V> {
    if ray.1.abs() < 0.0001 {
        return None;
    }
    let t = (y - c.eye.1) / ray.1;
    (0.06..500.).contains(&t).then(|| c.eye + ray * t)
}
fn ray(c: Camera, r: Rect, p: Pos2) -> V {
    let d = (p - r.center()) * (2. / r.height());
    c.ray(d.x, -d.y)
}
fn project(c: Camera, r: Rect, p: V) -> Option<Pos2> {
    c.project(p)
        .map(|(x, y)| r.center() + vec2(x, -y) * (r.height() * 0.5))
}
fn pick(s: &Scene, c: Camera, d: V) -> Option<usize> {
    let mut near = f32::INFINITY;
    let mut found = None;
    for (i, o) in s.objects.iter().enumerate() {
        let t = if o.kind.solid() {
            let Some(p) = plane(c, d, o.pos.1) else {
                continue;
            };
            if !o.covers(p) {
                continue;
            }
            (p - c.eye).dot(d) / d.dot(d)
        } else {
            let v = o.center() - c.eye;
            let center = v.dot(d) / d.dot(d);
            let rr = o.radius().powi(2) - (v - d * center).dot(v - d * center);
            if rr < 0. {
                continue;
            }
            center - (rr / d.dot(d)).sqrt()
        };
        if t > 0.06 && t < near {
            found = Some(i);
            near = t
        }
    }
    found
}
fn limited(p: V) -> V {
    V(
        p.0.clamp(-150., 150.),
        p.1.clamp(-1., 70.),
        p.2.clamp(-150., 150.),
    )
}
fn direction(ctx: &Context, c: Camera) -> V {
    ctx.input(|i| {
        let k = |k| i.key_down(k) as u8 as f32;
        c.ahead() * (k(Key::W) - k(Key::S)) + c.right() * (k(Key::D) - k(Key::A))
    })
}
fn turn(c: &mut Camera, d: Vec2) {
    c.yaw += d.x * 0.006;
    c.pitch = (c.pitch + d.y * 0.006).clamp(-1.32, 1.53);
}
impl Studio {
    pub fn note(&mut self, n: impl ToString) {
        self.ed.note = n.to_string();
        self.ed.until = self.clock.elapsed().as_secs_f32() + 5.;
    }
    fn dirty(&self) -> bool {
        self.ed.saved.as_ref() != Some(&self.scene)
    }
    pub fn discard(&self) -> bool {
        !self.dirty()
            || rfd::MessageDialog::new()
                .set_title("Aqua Studio")
                .set_description("Закрыть сцену без сохранения изменений?")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }
    pub fn replace(&mut self, scene: Scene, path: Option<PathBuf>) {
        self.ed = Editor {
            saved: Some(scene.clone()),
            device: self.ed.device.clone(),
            ..Default::default()
        };
        self.cam = Camera::default();
        self.reset_tools();
        self.home.visible = false;
        self.home.error.clear();
        if let Some(p) = &path {
            self.home.remember(p)
        }
        self.path = path;
        self.scene = scene;
    }
    fn save_file(&mut self, save_as: bool, export: bool) {
        let path = if export {
            rfd::FileDialog::new()
                .add_filter("Игра", &["exe"])
                .set_file_name("MyGame.exe")
                .save_file()
        } else if save_as || self.path.is_none() {
            rfd::FileDialog::new()
                .add_filter("Сцена Aqua", &["aqua"])
                .set_file_name("Level.aqua")
                .save_file()
        } else {
            self.path.clone()
        };
        let Some(path) = path else { return };
        let result = if export {
            self.scene.export(&path)
        } else {
            self.scene.save(&path)
        };
        match result {
            Ok(()) => {
                if !export {
                    self.home.remember(&path);
                    self.path = Some(path.clone());
                    self.ed.saved = Some(self.scene.clone())
                }
                self.note(format!("Готово • {}", path.display()));
            }
            Err(e) => self.note(if export && e.kind() == std::io::ErrorKind::AlreadyExists {
                "Выбери новое имя для EXE".to_string()
            } else {
                format!("Ошибка • {e}")
            }),
        }
    }
    pub fn checkpoint(&mut self, before: Scene) {
        if self.ed.history.len() >= 64 {
            self.ed.history.remove(0);
        }
        self.ed.history.push(before);
        self.ed.redo.clear()
    }
    fn restore(&mut self, redo: bool) {
        let state = if redo {
            self.ed.redo.pop()
        } else {
            self.ed.history.pop()
        };
        if let Some(scene) = state {
            let prev = std::mem::replace(&mut self.scene, scene);
            if redo {
                self.ed.history.push(prev)
            } else {
                self.ed.redo.push(prev)
            }
            self.ed.selected = self.ed.selected.min(self.scene.objects.len() - 1);
            self.ed.drag = None;
            self.ed.editing = false;
            self.ed.scroll = true;
        }
    }
    fn focus(&mut self) {
        let o = &self.scene.objects[self.ed.selected];
        self.cam.pitch = if o.kind.solid() { 0.66 } else { 0.25 };
        self.cam.eye = o.center() - self.cam.forward() * (o.radius() * 3.1).max(4.);
    }
    fn insert(&mut self, o: Object) {
        if self.scene.objects.len() >= LIMIT {
            self.note("Лимит • 512 объектов");
            return;
        }
        self.scene.objects.push(o);
        self.ed.selected = self.scene.objects.len() - 1;
        self.ed.scroll = true;
    }
    fn add(&mut self, k: Kind) {
        let c = self.cam;
        let mut p = plane(c, c.forward(), 0.)
            .filter(|p| (*p - c.eye).len() < 24.)
            .unwrap_or_else(|| (c.eye + c.forward() * 8.).xz());
        let y = self
            .scene
            .floor(p.xz() + UP * (c.eye.1 + 1.))
            .map_or(0., |v| v.0);
        p.1 = y + match k {
            Kind::Star => 1.2,
            Kind::Bubble => 2.,
            Kind::Spring => 0.16,
            Kind::Island | Kind::Block => 0.5,
            _ => 0.,
        };
        self.insert(Object::new(k, limited(p)))
    }
    pub fn start(&mut self) {
        self.ed.play_cam = Camera {
            pitch: 0.32,
            ..Default::default()
        };
        self.ed.distance = 6.45;
        self.ed.elapsed = 0.;
        self.ed.waiting_jump = false;
        self.ed.paused = false;
        self.game = Some(Game::new(&self.scene));
        self.desk.tab = 0;
        self.boot();
    }
    fn controls(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();

        let action = titlebar::toolbar(ui);
        let key = |k| ctx.input(|i| i.key_pressed(k));
        let ctrl = ctx.input(|i| i.modifiers.ctrl);
        let shift = ctx.input(|i| i.modifiers.shift);
        let ready = !ctx.text_edit_focused();

        if (action == Some(Action::New) || ctrl && key(Key::N)) && self.discard() {
            self.replace(Scene::empty(), None)
        }
        if (action == Some(Action::Open) || ctrl && key(Key::O))
            && self.discard()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Сцена Aqua", &["aqua", "json"])
                .pick_file()
        {
            match Scene::load(&path) {
                Ok(s) => self.replace(s, Some(path)),
                Err(e) => self.note(format!("Ошибка открытия • {e}")),
            }
        }
        if action == Some(Action::Save) || ctrl && key(Key::S) {
            self.save_file(shift, false)
        }
        if action == Some(Action::Undo) || ready && ctrl && key(Key::Z) {
            self.restore(false)
        }
        if action == Some(Action::Redo) || ready && ctrl && key(Key::Y) {
            self.restore(true)
        }
        if action == Some(Action::Export) {
            self.save_file(true, true)
        }
        if action == Some(Action::Play) || key(Key::F5) {
            self.start()
        }
    }
    fn hierarchy(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().clone();
        panel(&p, r, "Объекты");
        text(
            &p,
            r.right_top() + vec2(-13., 17.),
            Align2::RIGHT_CENTER,
            self.scene.objects.len(),
            13.,
            WHITE,
            true,
        );
        let area = rect(
            r.left() + 6.,
            r.top() + 42.,
            r.width() - 12.,
            r.height() - 50.,
        );
        let mut child = ui.new_child(UiBuilder::new().max_rect(area));
        child.spacing_mut().item_spacing.y = 1.;
        let mut focus = false;
        ScrollArea::vertical()
            .id_salt("objects")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                for (i, o) in self.scene.objects.iter().enumerate() {
                    let (row, a) = ui
                        .allocate_exact_size(vec2(ui.available_width() - 6., 30.), Sense::click());
                    if self.ed.selected == i && self.ed.scroll {
                        a.scroll_to_me(Some(Align::Center))
                    }
                    if !ui.is_rect_visible(row) {
                        continue;
                    }
                    let p = ui.painter();
                    let selected = self.ed.selected == i;
                    if selected {
                        glass(p, row, 6, 4)
                    } else if a.hovered() {
                        p.rect_filled(row, 5, col(0xcdefff));
                    }
                    icon(p, row.left_center() + vec2(17., 0.), 10., o.kind);
                    let name = if o.name.is_empty() {
                        o.kind.info().0
                    } else {
                        &o.name
                    };
                    let clip = p.with_clip_rect(row.intersect(ui.clip_rect()));
                    label(
                        &clip,
                        row.left() + 35.,
                        row.center().y,
                        name,
                        14.,
                        if selected { BLUE } else { INK },
                        selected,
                    );
                    if a.clicked() {
                        self.ed.selected = i;
                    }
                    if a.double_clicked() {
                        focus = true
                    }
                    a.on_hover_text(o.kind.info().0)
                        .on_hover_cursor(CursorIcon::PointingHand);
                }
            });
        self.ed.scroll = false;
        if focus {
            self.focus()
        }
    }
    fn inspector(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().clone();
        let x = r.left() + 13.;
        let w = r.width() - 26.;
        let y = r.top();
        panel(&p, r, "Свойства");
        let o = &mut self.scene.objects[self.ed.selected];
        icon(&p, pos2(x + 16., y + 61.), 16., o.kind);
        label(&p, x + 42., y + 61., o.kind.info().0, 16., BLUE, true);
        ui.place(
            rect(x, y + 87., w, 28.),
            TextEdit::singleline(&mut o.name)
                .char_limit(48)
                .id_salt(("name", self.ed.selected)),
        );
        label(&p, x, y + 135., "Позиция", 14., INK, true);
        let width = (w - 10.) / 3.;
        for (i, (name, value, min, max, c)) in [
            ("X", &mut o.pos.0, -150., 150., 0xd5504f),
            ("Y", &mut o.pos.1, -1., 70., 0x4c9507),
            ("Z", &mut o.pos.2, -150., 150., 0x037fdb),
        ]
        .into_iter()
        .enumerate()
        {
            let xx = x + (width + 5.) * i as f32;
            text(
                &p,
                pos2(xx + width * 0.5, y + 159.),
                Align2::CENTER_CENTER,
                name,
                13.,
                c,
                true,
            );
            field(ui, rect(xx, y + 172., width, 27.), value, min, max)
        }
        let player = self.ed.selected == 0;
        if player {
            label(&p, x, y + 223., "Скорость", 14., INK, false);
            field(
                ui,
                rect(x + w - 82., y + 210., 82., 26.),
                &mut self.scene.speed,
                1.,
                16.,
            );
            label(&p, x, y + 255., "Прыжок", 14., INK, false);
            field(
                ui,
                rect(x + w - 82., y + 242., 82., 26.),
                &mut self.scene.jump,
                3.,
                16.,
            );
        } else {
            label(&p, x, y + 223., "Размер", 14., INK, false);
            field(
                ui,
                rect(x + w - 82., y + 210., 82., 26.),
                &mut o.size,
                0.15,
                30.,
            );
            if o.kind != Kind::Spawn {
                label(
                    &p,
                    x,
                    y + 255.,
                    if o.kind.solid() {
                        "Опора для игрока"
                    } else if o.kind == Kind::Star {
                        "Даёт 1 звезду"
                    } else if o.kind == Kind::Gate {
                        "Финиш уровня"
                    } else {
                        "Декорация"
                    },
                    13.,
                    MUTED,
                    false,
                )
            }
        }
        label(&p, x, y + 287., "Цвет", 14., INK, false);
        swatch(ui, rect(x + w - 82., y + 274., 82., 26.), &mut o.color);
        let ctx = ui.ctx().clone();
        let key = |k| !ctx.text_edit_focused() && ctx.input(|i| i.key_pressed(k));
        let ctrl = ctx.input(|i| i.modifiers.ctrl);
        if player {
            if button(
                ui,
                rect(x, y + 314., w, 29.),
                "К игроку",
                0,
                "Показать объект   F",
            ) || key(Key::F)
            {
                self.focus()
            }
        } else {
            let obj = o.clone();
            if button(
                ui,
                rect(x, y + 314., w * 0.53, 29.),
                "Копия",
                0,
                "Дублировать   Ctrl+D",
            ) || ctrl && key(Key::D)
            {
                let mut copy = obj.clone();
                copy.pos = limited(obj.pos + V(1., 0., 0.));
                self.insert(copy)
            }
            if button(
                ui,
                rect(x + w * 0.56, y + 314., w * 0.44, 29.),
                "Удалить",
                0,
                "Удалить   Del",
            ) || key(Key::Delete)
            {
                self.scene.objects.remove(self.ed.selected);
                self.ed.selected = self.ed.selected.saturating_sub(1);
            }
            if key(Key::F) {
                self.focus()
            }
        }
    }
    fn environment(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().clone();
        let x = r.left() + 13.;
        let w = r.width() - 26.;
        let y = r.top();
        panel(&p, r, "Окружение");
        label(&p, x, y + 60., "Облака", 14., INK, false);
        field(
            ui,
            rect(x + w - 82., y + 47., 82., 26.),
            &mut self.scene.clouds,
            0.,
            1.,
        );
        label(&p, x, y + 94., "Вода", 14., INK, false);
        swatch(
            ui,
            rect(x + w - 82., y + 81., 82., 26.),
            &mut self.scene.water,
        );
        for (i, (s, v)) in [
            ("Трава", &mut self.scene.grass),
            ("Пузыри", &mut self.scene.bubbles),
        ]
        .into_iter()
        .enumerate()
        {
            let yy = y + 128. + i as f32 * 33.;
            label(&p, x, yy, s, 14., INK, false);
            let a = rect(x + w - 56., yy - 11., 56., 22.);
            if ui
                .interact(a, ui.scope_id().with(s), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                *v = !*v
            }
            glass(&p, a, 11, if *v { 2 } else { 0 });
            orb(
                &p,
                pos2(if *v { a.right() - 12. } else { a.left() + 12. }, yy),
                9.,
                0xe0ffff,
            );
        }
    }
    fn palette(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().clone();
        grad(&p, r, 10., &[(0., 0xffffff), (1., 0xb7e5fc)]);
        edge(&p, r, 10, 0x76afcf);
        label(
            &p,
            r.left() + 12.,
            r.top() + 16.,
            "Добавить объект",
            14.,
            BLUE,
            true,
        );
        let width = (r.width() - 12.) / PALETTE.len() as f32;
        for (i, k) in PALETTE.into_iter().enumerate() {
            let b = rect(
                r.left() + 7. + width * i as f32,
                r.top() + 31.,
                width - 3.,
                r.height() - 37.,
            );
            let a = ui
                .interact(b, ui.scope_id().with(("add", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if a.hovered() {
                glass(&p, b, 7, 4)
            }
            let name = if width < 80. && k == Kind::Block {
                "Блок"
            } else {
                k.info().0
            };
            icon(&p, b.center() - vec2(0., 8.), 17., k);
            if width > 53. {
                text(
                    &p,
                    b.center_bottom() - vec2(0., 12.),
                    Align2::CENTER_CENTER,
                    name,
                    if width < 76. { 11. } else { 13. },
                    INK,
                    false,
                )
            }
            if a.clicked() {
                self.add(k)
            }
            a.on_hover_text(format!("Добавить • {}", k.info().0));
        }
    }

    fn scene_input(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        let ctx = ui.ctx().clone();
        let a = ui.interact(r, ui.scope_id().with("scene"), Sense::click_and_drag());
        if !ctx.input(|i| i.focused) {
            self.ed.drag = None;
            return;
        }
        let c = &mut self.cam;
        if a.dragged_by(PointerButton::Secondary) {
            turn(c, a.drag_delta())
        }
        if a.dragged_by(PointerButton::Middle) {
            let d = a.drag_delta() * 0.014;
            c.eye = c.eye - c.right() * d.x + c.up() * d.y
        }
        if a.hovered() {
            let delta = ctx.input(|i| i.smooth_scroll_delta.y);
            c.eye = c.eye + c.forward() * (delta * 0.017);
            if !ctx.text_edit_focused() && !ctx.input(|i| i.modifiers.ctrl) {
                let vertical = ctx
                    .input(|i| i.key_down(Key::E) as u8 as f32 - i.key_down(Key::Q) as u8 as f32);
                c.eye = c.eye
                    + (direction(&ctx, *c) + UP * vertical)
                        * (dt
                            * if ctx.input(|i| i.modifiers.shift) {
                                18.
                            } else {
                                6.
                            })
            }
        }
        c.eye = V(
            c.eye.0.clamp(-240., 240.),
            c.eye.1.clamp(-1.3, 145.),
            c.eye.2.clamp(-240., 240.),
        );
        if a.clicked_by(PointerButton::Primary) || a.drag_started_by(PointerButton::Primary) {
            let start = ctx
                .input(|i| i.pointer.press_origin())
                .or_else(|| a.interact_pointer_pos());
            if let Some(pos) = start {
                let d = ray(*c, r, pos);
                if let Some(i) = pick(&self.scene, *c, d) {
                    self.ed.selected = i;
                    self.ed.scroll = true;
                    let o = &self.scene.objects[i];
                    self.ed.drag = plane(*c, d, o.center().1).map(|anchor| (anchor, o.pos));
                }
            }
        }
        if a.dragged_by(PointerButton::Primary)
            && let Some((anchor, orig)) = self.ed.drag
            && let Some(pos) = a.interact_pointer_pos()
        {
            let o = &mut self.scene.objects[self.ed.selected];
            let mut target = if ctx.input(|i| i.modifiers.shift) {
                orig - UP * (a.total_drag_delta().unwrap_or_default().y * 0.022)
            } else if let Some(hit) = plane(*c, ray(*c, r, pos), anchor.1) {
                orig + (hit - anchor).xz()
            } else {
                orig
            };
            if self.ed.snap {
                let snap = |x: f32| (x * 2.).round() * 0.5;
                target = V(snap(target.0), snap(target.1), snap(target.2))
            }
            o.pos = limited(target)
        }
        if !ctx.input(|i| i.pointer.primary_down()) {
            self.ed.drag = None
        }
    }
    pub fn scene_view(&mut self, ui: &mut Ui, frame: &eframe::Frame, r: Rect, c: Camera, t: f32) {
        let scale = ui
            .ctx()
            .pixels_per_point()
            .min(2560. / r.width().max(r.height()));
        let size = [
            (r.width() * scale).round().max(1.) as u32,
            (r.height() * scale).round().max(1.) as u32,
        ];
        let displayed = if self.game.is_some() {
            self.desk.live.as_ref().unwrap_or(&self.scene)
        } else {
            &self.scene
        };
        let id = self.renderer.draw(
            frame.wgpu_render_state().unwrap(),
            displayed,
            self.game.as_ref(),
            c,
            t,
            size,
        );
        self.desk.view = Some((id, r.aspect_ratio()));
        ui.painter().image(
            id,
            r,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
    }
    fn edit(&mut self, ui: &mut Ui, frame: &eframe::Frame, t: f32, dt: f32) {
        let ctx = ui.ctx().clone();
        let area = ui.max_rect();
        let w = area.width();
        let h = area.height();
        let p = ui.painter().clone();
        grad(
            &p,
            area,
            0.,
            &[(0., 0x8ed4f8), (0.44, 0xd9f5ff), (1., 0x88cdef)],
        );
        self.controls(ui);
        self.nav(ui);
        if self.game.is_some() {
            self.play(ui, frame, t, dt);
            return;
        }
        let before = self.scene.clone();
        let left = (w * 0.165).clamp(182., 249.);
        let right = (w * 0.18).clamp(216., 264.);
        let x = left + 18.;
        let y = 111.;
        let width = w - x - right - 18.;
        let bottom = h - 35.;
        self.hierarchy(ui, rect(9., y, left, bottom - y));
        self.inspector(ui, rect(w - right - 9., y, right, 356.));
        self.environment(ui, rect(w - right - 9., y + 365., right, bottom - y - 365.));
        self.palette(ui, rect(x, bottom - 103., width, 103.));
        let view = rect(x, y, width, bottom - y - 111.);
        grad(&p, view, 9., &[(0., 0xf6ffff), (1., 0x88ccf2)]);
        edge(&p, view, 9, 0x4c99c6);
        let mark = if self.dirty() { " *" } else { "" };
        let name_rect = rect(x + 8., y + 5., width - 261., 28.);
        ui.place(
            name_rect,
            TextEdit::singleline(&mut self.scene.name)
                .char_limit(48)
                .frame(Frame::NONE)
                .font(FontId::new(15., FontFamily::Name("bold".into()))),
        );
        if button(
            ui,
            rect(view.right() - 243., y + 5., 121., 27.),
            if self.ed.snap {
                "Шаг 0,5 м"
            } else {
                "Без привязки"
            },
            if self.ed.snap { 1 } else { 0 },
            "Привязка при перетаскивании",
        ) {
            self.ed.snap = !self.ed.snap
        }
        if button(
            ui,
            rect(view.right() - 115., y + 5., 108., 27.),
            "Камера",
            0,
            "Сбросить камеру   Home",
        ) || ctx.input(|i| i.key_pressed(Key::Home)) && !ctx.text_edit_focused()
        {
            self.cam = Camera::default()
        }
        let r = rect(x + 4., y + 37., width - 8., view.height() - 42.);
        self.scene_input(ui, r, dt);
        self.scene_view(ui, frame, r, self.cam, t);
        edge(&p, r, 0, 0x5b9fc2);
        let clip = p.with_clip_rect(r.shrink(2.));
        let o = &self.scene.objects[self.ed.selected];
        if let Some(center) = project(self.cam, r, o.center()) {
            let radius = project(self.cam, r, o.center() + self.cam.right() * o.radius())
                .map_or(16., |a| (a.x - center.x).abs())
                .max(14.);
            let selection = Rect::from_center_size(center, Vec2::splat(2. * radius + 8.));
            for v in [vec2(-1., -1.), vec2(-1., 1.), vec2(1., -1.), vec2(1., 1.)] {
                let corner = center + v * selection.width() * 0.5;
                for delta in [vec2(-v.x * 11., 0.), vec2(0., -v.y * 11.)] {
                    clip.line_segment(
                        [corner, corner + delta],
                        (4., Color32::from_black_alpha(65)),
                    );
                    clip.line_segment([corner, corner + delta], (2., Color32::WHITE));
                }
            }
        }
        let footer = rect(0., h - 26., w, 26.);
        grad(&p, footer, 0., &[(0., 0xe6faff), (1., 0xb7e8ff)]);
        let status = if t < self.ed.until {
            self.ed.note.as_str()
        } else {
            "ЛКМ  •  переместить      Shift  •  высота      ПКМ  •  обзор      WASD + Q/E  •  камера      F  •  фокус"
        };
        let dev = format!("Vulkan   /   {}{}", self.ed.device, mark);
        let clip = p.with_clip_rect(rect(12., h - 26., w - 315., 26.));
        label(&clip, 13., h - 13., status, 13., INK, false);
        text(
            &p,
            pos2(w - 13., h - 13.),
            Align2::RIGHT_CENTER,
            dev,
            13.,
            BLUE,
            true,
        );
        if before != self.scene {
            if !self.ed.editing {
                self.checkpoint(before)
            }
            self.ed.editing = true;
        }
        if !ctx.input(|i| i.pointer.primary_down()) && !ctx.text_edit_focused() {
            self.ed.editing = false
        }
    }
    fn play(&mut self, ui: &mut Ui, frame: &eframe::Frame, t: f32, dt: f32) {
        let ctx = ui.ctx().clone();
        let r = ui.max_rect();
        let stop = ctx.input(|i| i.key_pressed(Key::Escape));
        if stop {
            if self.standalone {
                ctx.send_viewport_cmd(ViewportCommand::Close)
            } else {
                self.desk.live = None;
                self.game = None
            }
            return;
        }
        let typing = ctx.text_edit_focused();
        if self.ed.distance == 0. || !typing && ctx.input(|i| i.key_pressed(Key::R)) {
            self.start()
        }
        if !typing && ctx.input(|i| i.key_pressed(Key::P)) {
            self.ed.paused = !self.ed.paused
        }
        let paused = self.ed.paused || !ctx.input(|i| i.focused);
        let input = ui.interact(r, ui.scope_id().with("play"), Sense::drag());
        let c = &mut self.ed.play_cam;
        let g = self.game.as_mut().unwrap();
        if !paused {
            if input.dragged_by(PointerButton::Secondary) {
                turn(c, input.drag_delta())
            }
            c.pitch = c.pitch.clamp(0.04, 1.26);
            self.ed.distance = (self.ed.distance
                - if input.hovered() {
                    ctx.input(|i| i.smooth_scroll_delta.y) * 0.014
                } else {
                    0.
                })
            .clamp(3., 15.);
            let dir = if typing {
                V::default()
            } else {
                direction(&ctx, *c)
            };
            self.ed.waiting_jump |= !typing && ctx.input(|i| i.key_pressed(Key::Space));
            self.ed.elapsed += dt;
            const STEP: f32 = 1. / 120.;
            while self.ed.elapsed >= STEP {
                let live = self.desk.live.as_mut().expect("play session");
                let rt = &mut self.desk.rt;
                rt.ttl = (rt.ttl - STEP).max(0.);
                if !g.won {
                    let old = g.score;
                    let jump = self.ed.waiting_jump && g.ground;
                    if !self.scene.logic.lua.is_empty() {
                        rt.run("on_update", "", STEP, live, g)
                    }
                    g.tick(live, dir, self.ed.waiting_jump, STEP);
                    if jump {
                        rt.fire(&self.scene.logic, Op::Jump, "", live, g)
                    }
                    for _ in old..g.score {
                        rt.fire(&self.scene.logic, Op::Star, "", live, g)
                    }
                    if g.won {
                        rt.fire(&self.scene.logic, Op::Win, "", live, g)
                    }
                }
                self.ed.waiting_jump = false;
                self.ed.elapsed -= STEP
            }
        }
        c.eye = g.pos + UP * 1.23 - c.forward() * self.ed.distance;
        let (score, total, won, locked, seconds) = (g.score, g.total, g.won, g.locked, g.time);
        let cam = *c;
        self.scene_view(ui, frame, r, cam, t);
        let p = ui.painter().clone();
        let mut key = None;
        for (i, item) in self.scene.logic.hud.iter().enumerate() {
            let area = crate::designer::draw_widget(&p, r, item, score, total, seconds);
            if !paused
                && !won
                && item.kind == WidgetType::Button
                && ui
                    .interact(area, ui.scope_id().with(("game-hud", i)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
            {
                key = Some(item.key.clone())
            }
        }
        if let Some(id) = key {
            self.event(Op::Button, &id)
        }
        if self.desk.rt.ttl > 0. {
            let loc = r.center_top() + vec2(0., 80.);
            let width =
                (self.desk.rt.banner.chars().count() as f32 * 11. + 45.).min(r.width() - 40.);
            let box_r = Rect::from_center_size(loc, vec2(width, 43.));
            p.rect_filled(box_r, 21, Color32::from_rgba_unmultiplied(5, 56, 100, 207));
            text(
                &p.with_clip_rect(box_r),
                loc,
                Align2::CENTER_CENTER,
                &self.desk.rt.banner,
                18.,
                WHITE,
                true,
            );
        }
        let exit = if self.standalone {
            "Выход"
        } else {
            "В редактор"
        };
        let inset = if self.standalone {
            150.
        } else {
            titlebar::drag_area(ui, rect(0., 0., r.width() - 280., 64.));
            274.
        };
        if button(ui, rect(r.right() - inset, 23., 128., 37.), exit, 0, "Esc") {
            if self.standalone {
                ctx.send_viewport_cmd(ViewportCommand::Close)
            } else {
                self.desk.live = None;
                self.game = None
            }
        }
        let legend = if locked {
            "Собери все звёзды, чтобы войти в портал"
        } else {
            "WASD   Бег       Пробел   Прыжок       ПКМ   Обзор       R   Заново       P   Пауза"
        };
        let loc = r.center_bottom() - vec2(0., 35.);
        p.rect_filled(
            Rect::from_center_size(loc, vec2(594., 37.)),
            18,
            Color32::from_rgba_unmultiplied(4, 65, 119, 191),
        );
        text(&p, loc, Align2::CENTER_CENTER, legend, 15., WHITE, true);
        if won || paused {
            let o = r.center();
            let panel_rect = Rect::from_center_size(o, vec2(368., 182.));
            glass(&p, panel_rect, 20, 1);
            text(
                &p,
                o - vec2(0., 48.),
                Align2::CENTER_CENTER,
                if won {
                    "Уровень пройден!"
                } else {
                    "Пауза"
                },
                28.,
                WHITE,
                true,
            );
            text(
                &p,
                o - vec2(0., 5.),
                Align2::CENTER_CENTER,
                format!("Звёзды   {score} / {total}       Время   {seconds:.1} с"),
                17.,
                WHITE,
                false,
            );
            if button(
                ui,
                Rect::from_center_size(o + vec2(0., 46.), vec2(180., 39.)),
                if won {
                    "Ещё раз"
                } else {
                    "Продолжить"
                },
                2,
                "Начать игру",
            ) {
                if won {
                    self.start()
                } else {
                    self.ed.paused = false
                }
            }
        }
    }
    pub fn update(&mut self, ui: &mut Ui, frame: &eframe::Frame) {
        let ctx = ui.ctx().clone();
        let t = self.clock.elapsed().as_secs_f32();
        let dt = ctx.input(|i| i.unstable_dt).clamp(0., 0.083);
        self.poll_script(t);
        if self.home.visible {
            self.launcher(ui, frame, t)
        } else if self.game.is_some() {
            if !self.standalone && ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::S)) {
                self.save_file(false, false)
            }
            self.play(ui, frame, t, dt)
        } else {
            self.edit(ui, frame, t, dt)
        }
        self.windows(&ctx, t);
        if !self.standalone {
            let close = titlebar::window_buttons(ui, if self.game.is_some() { 42. } else { 32. });
            titlebar::resize_edges(ui);
            if ctx.input(|i| i.viewport().close_requested()) {
                if !self.discard() {
                    ctx.send_viewport_cmd(ViewportCommand::CancelClose)
                }
            } else if close && self.discard() {
                ctx.send_viewport_cmd(ViewportCommand::Close)
            }
        }
    }
}
