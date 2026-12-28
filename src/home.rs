use super::{Studio, skin::*, titlebar};
use aqua::{
    logic::Logic,
    renderer::Camera,
    scene::{Kind, Scene, V},
};
use eframe::egui::*;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Home {
    pub visible: bool,
    pub splash: bool,
    pub recent: Vec<PathBuf>,
    pub muted: bool,
    pub error: String,
    pub resume: bool,
}
#[derive(Default, serde::Deserialize, serde::Serialize)]
struct Settings {
    recent: Vec<PathBuf>,
    muted: bool,
}
fn config() -> Option<PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .with_file_name("Aqua.recent.json"),
    )
}
impl Home {
    pub fn load(visible: bool) -> Self {
        let pref: Settings = config()
            .and_then(|p| {
                if std::fs::metadata(&p).ok()?.len() > 65536 {
                    return None;
                }
                serde_json::from_slice(&std::fs::read(p).ok()?).ok()
            })
            .unwrap_or_default();
        Self {
            visible,
            splash: visible,
            recent: pref.recent.into_iter().take(6).collect(),
            muted: pref.muted,
            ..Default::default()
        }
    }
    pub fn remember(&mut self, path: &Path) {
        let p = std::path::absolute(path).unwrap_or_else(|_| path.into());
        self.recent.retain(|v| v != &p);
        self.recent.insert(0, p);
        self.recent.truncate(6);
        self.save();
    }
    pub fn save(&mut self) {
        if let Some(p) = config() {
            let c = Settings {
                recent: self.recent.clone(),
                muted: self.muted,
            };
            if let Ok(bytes) = serde_json::to_vec(&c)
                && let Err(e) = std::fs::write(p, bytes)
            {
                self.error = e.to_string()
            }
        }
    }
}
fn splash(p: &Painter, r: Rect, t: f32) {
    let o = r.center();
    grad(
        p,
        r,
        0.,
        &[
            (0., 0x004098),
            (0.46, 0x0586db),
            (0.79, 0x42cef4),
            (1., 0xdbffff),
        ],
    );
    for i in 0..42 {
        let k = i as f32;
        let x = (k * 137.5 + 12. * (t * 1.6 + k).sin()) % r.width();
        let y = r.height() + 60. - (k * 197. + t * (50. + (k % 5.) * 24.)) % (r.height() + 120.);
        titlebar::bubble(p, pos2(x, y), 7. + (k * 8.37) % 43.);
    }
    let center = o - vec2(0., 100. + 5. * (t * 4.).cos());
    orb(p, center, 54. + 3. * (5. * t).sin(), 0x19aaff);
    titlebar::glint(p, center + vec2(38., -33.), 10. + (t * 7.).sin() * 6.);
    titlebar::bubble(p, center + vec2(57., -49.), 14.);
    for (offset, c) in [(3., 0x036ab5), (0., WHITE)] {
        p.text(
            o + vec2(0., offset + 17.),
            Align2::CENTER_CENTER,
            "Aqua Studio",
            FontId::new(60., FontFamily::Name("logo".into())),
            col(c),
        );
    }
    text(
        p,
        o + vec2(0., 76.),
        Align2::CENTER_CENTER,
        "R U S T     /     V U L K A N      •      0.2",
        14.,
        WHITE,
        true,
    );
    let bar = rect(o.x - 148., o.y + 115., 296., 13.);
    p.rect_filled(bar, 7, Color32::from_black_alpha(66));
    glass(
        p,
        rect(
            bar.left() + 1.,
            bar.top() + 1.,
            (294. * t / 1.55).clamp(11., 294.),
            11.,
        ),
        5,
        2,
    );
}
impl Studio {
    pub fn launcher(&mut self, ui: &mut Ui, frame: &eframe::Frame, t: f32) {
        let p = ui.painter().clone();
        let r = ui.max_rect();
        let w = r.width();
        titlebar::drag_area(ui, rect(5., 5., w - 145., 59.));
        if self.home.splash {
            splash(&p, r, t);
            if t > 1.65 || ui.input(|i| i.key_pressed(Key::Enter) || i.pointer.any_click()) {
                self.home.splash = false
            }
            return;
        }
        let mut cam = Camera {
            eye: V(0., 2.32, 7.65),
            yaw: -0.31,
            pitch: 0.23,
        };
        cam.yaw += 0.028 * (t * 0.56).sin();
        self.scene_view(ui, frame, r, cam, t);
        let box_w = (w * 0.405).clamp(422., 554.);
        let x = (w * 0.053).min(95.);
        let y = (r.height() - 548.) * 0.5;
        let pane = rect(x, y, box_w, 548.);
        p.rect_filled(
            pane.translate(vec2(0., 6.)),
            26,
            Color32::from_black_alpha(35),
        );
        p.rect_filled(
            pane,
            26,
            Color32::from_rgba_unmultiplied(220, 246, 255, 217),
        );
        p.rect_stroke(
            pane.shrink(1.),
            25,
            (2., Color32::WHITE),
            StrokeKind::Inside,
        );
        let title = rect(x + 8., y + 8., box_w - 16., 104.);
        grad(
            &p,
            title,
            20.,
            &[
                (0., 0x6bddff),
                (0.50, 0x098cdb),
                (0.53, 0x0875c9),
                (1., 0x12bcee),
            ],
        );
        for i in 0..8 {
            let k = i as f32;
            titlebar::bubble(
                &p,
                title.right_center() + vec2(-19. - k * 17., (k * 1.75 + t * 0.48).sin() * 28.),
                4. + (k * 7.4) % 12.,
            );
        }
        for (dy, c) in [(2., 0x075392), (0., WHITE)] {
            p.text(
                pos2(x + 30., y + 51. + dy),
                Align2::LEFT_CENTER,
                "Aqua Studio",
                FontId::new(40., FontFamily::Name("logo".into())),
                col(c),
            );
        }
        label(
            &p,
            x + 33.,
            y + 87.,
            "Редактор 3D-игр     /     0.2",
            15.,
            WHITE,
            false,
        );
        let a = x + 24.;
        let b = box_w - 48.;
        let mut open = None;
        let mut choose = None;
        let main = if self.home.resume {
            "Продолжить работу"
        } else {
            "Лазурный берег"
        };
        if button(
            ui,
            rect(a, y + 131., b, 46.),
            main,
            2,
            "Открыть текущую сцену",
        ) || ui.input(|i| i.key_pressed(Key::Enter))
        {
            self.home.visible = false;
        }
        if button(
            ui,
            rect(a, y + 190., b * 0.5 - 5., 38.),
            "Новая сцена",
            0,
            "Создать уровень",
        ) {
            choose = Some(Scene::empty())
        }
        if button(
            ui,
            rect(a + b * 0.5 + 5., y + 190., b * 0.5 - 5., 38.),
            "Открыть файл",
            0,
            "Выбрать .aqua",
        ) {
            open = rfd::FileDialog::new()
                .add_filter("Aqua", &["aqua", "json"])
                .pick_file();
        }
        label(&p, a, y + 259., "Недавние проекты", 17., INK, true);
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect(a, y + 280., b, 153.)));
        if self.home.recent.is_empty() {
            let q = rect(a, y + 282., b, 134.);
            p.rect_filled(q, 14, Color32::from_white_alpha(161));
            icon(&p, q.center() - vec2(0., 22.), 22., Kind::Island);
            text(
                &p,
                q.center() + vec2(0., 21.),
                Align2::CENTER_CENTER,
                "Здесь появятся открытые",
                15.,
                MUTED,
                false,
            );
            text(
                &p,
                q.center() + vec2(0., 42.),
                Align2::CENTER_CENTER,
                "и сохранённые уровни",
                15.,
                MUTED,
                false,
            );
        } else {
            ScrollArea::vertical().show(&mut child, |ui| {
                for path in &self.home.recent {
                    let (row, resp) = ui
                        .allocate_exact_size(vec2(ui.available_width() - 8., 44.), Sense::click());
                    let p = ui.painter().with_clip_rect(row.intersect(ui.clip_rect()));
                    p.rect_filled(
                        row,
                        8,
                        Color32::from_white_alpha(if resp.hovered() { 252 } else { 155 }),
                    );
                    icon(&p, row.left_center() + vec2(21., 0.), 13., Kind::Island);
                    label(
                        &p,
                        row.left() + 44.,
                        row.top() + 12.,
                        path.file_stem().unwrap_or_default().to_string_lossy(),
                        15.,
                        BLUE,
                        true,
                    );
                    label(
                        &p,
                        row.left() + 44.,
                        row.top() + 31.,
                        path.display(),
                        12.,
                        MUTED,
                        false,
                    );
                    if resp.clicked() {
                        open = Some(path.clone())
                    }
                    resp.on_hover_text(path.display().to_string())
                        .on_hover_cursor(CursorIcon::PointingHand);
                }
            });
        }
        if button(
            ui,
            rect(a, y + 448., b, 37.),
            "Пример   •   Lua + ноды + HUD",
            1,
            "Демо с кнопкой суперпрыжка",
        ) {
            let mut s = Scene::demo();
            s.name = "Прыжок в небо".into();
            s.logic = Logic::example();
            choose = Some(s);
        }
        if let Some(path) = open
            && self.discard()
        {
            match Scene::load(&path) {
                Ok(s) => self.replace(s, Some(path)),
                Err(e) => self.home.error = e.to_string(),
            }
        } else if let Some(s) = choose
            && self.discard()
        {
            self.replace(s, None)
        }
        let status = if self.home.error.is_empty() {
            format!("Vulkan   •   {}", self.ed.device)
        } else {
            self.home.error.clone()
        };
        label(
            &p.with_clip_rect(rect(a, y + 493., b, 43.)),
            a,
            y + 514.,
            status,
            13.,
            INK,
            false,
        );
    }
}
