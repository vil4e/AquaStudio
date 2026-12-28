use super::{
    Studio,
    designer::Design,
    skin::*,
    system::{Plugin, Stats},
};
use aqua::{
    logic::{Op, Runtime, TEMPLATE},
    scene::Scene,
};
use eframe::egui::*;
use std::{
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Desk {
    pub tab: usize,
    pub console: bool,
    pub monitor: bool,
    pub plugins: bool,
    pub rt: Runtime,
    pub live: Option<Scene>,
    pub stats: Stats,
    pub view: Option<(TextureId, f32)>,
    design: Design,
    plugin: Option<Plugin>,
    input: String,
    history: Vec<String>,
    cursor: usize,
    watch: Option<PathBuf>,
    source: String,
    next: f32,
    changed: Option<f32>,
    editing: bool,
}
fn read_script(p: &Path) -> Result<String, String> {
    let mut s = String::new();
    std::fs::File::open(p)
        .and_then(|f| f.take(131073).read_to_string(&mut s))
        .map_err(|e| e.to_string())?;
    if s.len() > 131072 {
        Err("Максимум 128 КиБ".into())
    } else {
        Ok(s)
    }
}
fn window(title: &str, pos: [f32; 2], size: [f32; 2]) -> Window<'_> {
    Window::new(title)
        .default_pos(pos)
        .default_size(size)
        .resizable(true)
        .movable(true)
        .frame(
            Frame::window(&Style::default())
                .fill(Color32::from_rgba_unmultiplied(232, 249, 255, 242))
                .stroke(Stroke::new(1.5, col(0x4aa6d7)))
                .corner_radius(13)
                .inner_margin(12),
        )
}
fn highlight(ui: &Ui, buf: &dyn TextBuffer, _: f32) -> std::sync::Arc<Galley> {
    let mut job = text::LayoutJob::default();
    let mut s = buf.as_str();
    while !s.is_empty() {
        let c = s.chars().next().unwrap();
        let (n, color) = if s.starts_with("--") {
            (s.find('\n').unwrap_or(s.len()), 0x218451)
        } else if c == '"' || c == '\'' {
            (s[1..].find([c, '\n']).map_or(s.len(), |x| x + 2), 0xbf5207)
        } else if c.is_alphanumeric() || c == '_' {
            let end = s
                .find(|a: char| !a.is_alphanumeric() && a != '_')
                .unwrap_or(s.len());
            let word = &s[..end];
            (
                end,
                match word {
                    "function" | "local" | "end" | "for" | "in" | "do" | "if" | "then" | "else"
                    | "elseif" | "return" | "nil" | "true" | "false" | "and" | "or" | "not"
                    | "while" => 0x842bba,
                    _ if word.starts_with("on_") || word == "print" => 0x0077bf,
                    _ if c.is_numeric() => 0xc25300,
                    _ => INK,
                },
            )
        } else {
            (c.len_utf8(), INK)
        };
        job.append(
            &s[..n],
            0.0,
            TextFormat::simple(FontId::monospace(15.), col(color)),
        );
        s = &s[n..];
    }
    ui.painter().layout_job(job)
}
impl Studio {
    pub fn nav(&mut self, ui: &mut Ui) {
        let w = ui.max_rect().width();
        let p = ui.painter().clone();
        grad(
            &p,
            rect(0., 64., w, 38.),
            0.,
            &[(0., 0xf3fcff), (0.54, 0xc2e7fc), (1., 0xa2d8f4)],
        );
        let mut x = 10.;
        for (i, (s, width)) in [
            ("Проекты", 92.),
            ("Сцена", 76.),
            ("Lua", 62.),
            ("Ноды", 77.),
            ("HUD", 68.),
            ("Консоль", 95.),
            ("Профиль", 102.),
            ("Плагины", 96.),
        ]
        .iter()
        .enumerate()
        {
            let active = match i {
                0 => false,
                1..=4 => self.desk.tab == i - 1,
                5 => self.desk.console,
                6 => self.desk.monitor,
                _ => self.desk.plugins,
            };
            let tip = [
                "Лаунчер",
                "Закрыть рабочую вкладку",
                "Lua   F2",
                "Граф событий   F3",
                "Интерфейс игры   F4",
                "Команды   F1",
                "Профилировщик   F6",
                "Расширения Rust   F7",
            ][i];
            if button(
                ui,
                rect(x, 69., *width, 28.),
                s,
                if active { 1 } else { 0 },
                tip,
            ) {
                match i {
                    0 => {
                        self.home.resume = true;
                        self.home.visible = true;
                    }
                    1..=4 => self.desk.tab = i - 1,
                    5 => self.desk.console ^= true,
                    6 => self.desk.monitor ^= true,
                    _ => self.desk.plugins ^= true,
                }
            }
            x += width + 5.;
            if i == 0 || i == 4 {
                x += 8.
            }
        }
        if w > 1070. && self.desk.stats.fps > 0. {
            text(
                &p,
                pos2(w - 137., 83.),
                Align2::RIGHT_CENTER,
                format!("{:.0} FPS", self.desk.stats.fps),
                13.,
                INK,
                true,
            )
        }
        if button(
            ui,
            rect(w - 119., 69., 108., 28.),
            if self.home.muted {
                "Звук выкл."
            } else {
                "Звук вкл."
            },
            0,
            "Звуки кнопок",
        ) {
            self.home.muted ^= true;
            self.home.save()
        }
    }
    pub fn reset_tools(&mut self) {
        self.desk.live = None;
        self.desk.rt = Runtime::default();
        self.desk.design = Design::default();
        self.desk.watch = None;
        self.desk.changed = None;
        self.desk.editing = false;
        self.desk.tab = 0;
    }
    pub fn boot(&mut self) {
        self.desk.live = Some(self.scene.clone());
        self.desk.rt.script = None;
        self.desk.rt.ttl = 0.;
        self.desk.changed = None;
        if self.desk.rt.reload(&self.scene.logic.lua) {
            self.desk.rt.line("Запуск сцены")
        } else {
            self.desk.rt.notice("Ошибка загрузки Lua");
            self.desk.console = true;
        }
        self.event(Op::Start, "")
    }
    pub fn event(&mut self, op: Op, key: &str) {
        if let (Some(live), Some(g)) = (&mut self.desk.live, &mut self.game) {
            self.desk.rt.fire(&self.scene.logic, op, key, live, g)
        }
    }
    fn reload(&mut self) {
        self.desk.changed = None;
        let old = self.desk.rt.script.take();
        if self.desk.rt.reload(&self.scene.logic.lua) {
            if let (Some(live), Some(g)) = (&mut self.desk.live, &mut self.game) {
                self.desk.rt.run("on_start", "", 0., live, g);
                if self.desk.rt.script.is_none() {
                    self.desk.rt.script = old;
                    self.desk
                        .rt
                        .line("Ошибка on_start. Восстановлен прежний сценарий.");
                }
            }
        } else {
            self.desk.rt.script = old;
            self.desk
                .rt
                .line("Ошибка загрузки. Предыдущий экземпляр Lua сохранён.")
        }
    }
    pub fn poll_script(&mut self, t: f32) {
        if !self.standalone && self.desk.next < t {
            self.desk.next = t + 0.4;
            if let Some(path) = &self.desk.watch {
                match read_script(path) {
                    Ok(source) if source != self.desk.source => {
                        if self.scene.logic.lua != self.desk.source {
                            self.desk.watch = None;
                            self.desk
                                .rt
                                .line("Есть локальные правки. Наблюдение за файлом остановлено.");
                            self.desk.console = true;
                        } else {
                            self.checkpoint(self.scene.clone());
                            self.desk.source = source.clone();
                            self.scene.logic.lua = source;
                            self.reload()
                        }
                    }
                    Err(e) if self.desk.rt.error != e => {
                        self.desk.rt.line(&e);
                        self.desk.rt.error = e;
                    }
                    _ => {}
                }
            }
        }
        if self.desk.changed.is_some_and(|at| t > at) {
            self.reload()
        }
    }
    fn lua_ui(&mut self, ui: &mut Ui, t: f32) {
        let mut reload = false;
        ui.horizontal_wrapped(|ui| {
            reload = ui.button("Применить").clicked();
            if ui.button("Шаблон").clicked() {
                self.scene.logic.lua = TEMPLATE.into();
                self.desk.watch = None;
                reload = true;
            }
            if ui
                .button("Открыть .lua")
                .on_hover_text("Загрузить и отслеживать изменения файла")
                .clicked()
                && let Some(p) = rfd::FileDialog::new()
                    .add_filter("Lua", &["lua"])
                    .pick_file()
            {
                match read_script(&p) {
                    Ok(s) => {
                        self.scene.logic.lua = s.clone();
                        self.desk.source = s;
                        self.desk.watch = Some(p);
                        reload = true;
                    }
                    Err(e) => self.desk.rt.error = e,
                }
            }
            if ui.button("Сохранить .lua").clicked()
                && let Some(p) = rfd::FileDialog::new()
                    .add_filter("Lua", &["lua"])
                    .set_file_name("scene.lua")
                    .save_file()
            {
                match std::fs::write(&p, &self.scene.logic.lua) {
                    Ok(()) => {
                        self.desk.watch = Some(p);
                        self.desk.source = self.scene.logic.lua.clone();
                        reload = true
                    }
                    Err(e) => self.desk.rt.error = e.to_string(),
                }
            }
            if ui.button("Консоль").clicked() {
                self.desk.console = true
            }
        });
        if let Some(path) = &self.desk.watch {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if ui.small_button(format!("Следим за {name}   ×")).clicked() {
                self.desk.watch = None
            }
        }
        if self.desk.rt.error.is_empty() {
            ui.colored_label(
                col(0x20783d),
                if self.desk.changed.is_some() {
                    "Редактирование…"
                } else {
                    "Lua 5.4    •    Автоприменение через 0,45 с    •    Ctrl+S сохраняет сцену"
                },
            );
        } else {
            ui.colored_label(
                col(0xa32a12),
                self.desk
                    .rt
                    .error
                    .lines()
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(92)
                    .collect::<String>(),
            )
            .on_hover_text(&self.desk.rt.error);
        }
        let area = ui.available_size();
        ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let response = ui.add(
                    TextEdit::multiline(&mut self.scene.logic.lua)
                        .code_editor()
                        .font(FontId::monospace(15.))
                        .desired_width((area.x - 16.).max(390.))
                        .desired_rows(((area.y - 16.) / 19.).max(10.) as usize)
                        .char_limit(32768)
                        .layouter(&mut highlight),
                );
                if response.changed() {
                    self.desk.changed = Some(t + 0.45)
                }
            });
        if reload {
            self.reload()
        }
    }
    pub fn command(&mut self, line: &str) {
        let rt = &mut self.desk.rt;
        rt.line(format!("> {line}"));
        let (cmd, arg) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        match cmd{
            "help"=>rt.line("help  clear  play  stop  restart  reload  stats  pos  respawn\nspeed 7  jump 10  msg Привет  lua print(score)"),
            "clear"=>rt.log.clear(),
            "play"|"restart"=>self.start(),
            "stop"=>{self.game=None;self.desk.live=None;}
            "reload"=>self.reload(),
            "stats"=>rt.line(self.desk.stats.summary()),
            "pos"=>rt.line(format!("{:?}",self.game.as_ref().map_or(self.scene.objects[0].pos,|g|g.pos))),
            "msg"=>rt.notice(arg),
            "speed"|"jump"=>{
                let Some(v)=arg.parse::<f32>().ok().filter(|v|(if cmd=="jump"{3.}else{1.}..=16.).contains(v)) else{rt.line("Скорость 1–16, прыжок 3–16");return};
                let scene=self.desk.live.as_mut().unwrap_or(&mut self.scene);
                if cmd=="speed"{scene.speed=v}else{scene.jump=v}
            }
            "respawn"|"lua"=>{
                if let (Some(live),Some(g))=(&mut self.desk.live,&mut self.game){
                    if cmd=="lua"{rt.run("=console",arg,0.,live,g)}else{g.pos=live.objects[0].pos;g.vy=0.;g.ground=false}
                }else{rt.line("Сначала запустите уровень командой play")}
            }
            _=>rt.line("Неизвестная команда. Список • help")
        }
    }
    fn console_ui(&mut self, ui: &mut Ui) {
        let h = ui.available_height();
        ScrollArea::vertical()
            .stick_to_bottom(true)
            .max_height((h - 45.).max(96.))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for line in &self.desk.rt.log {
                    ui.monospace(line);
                }
            });
        let mut send = false;
        ui.horizontal(|ui| {
            let r = ui.add(
                TextEdit::singleline(&mut self.desk.input)
                    .desired_width((ui.available_width() - 124.).max(140.))
                    .char_limit(2048)
                    .hint_text("help"),
            );
            if r.has_focus() {
                let d = &mut self.desk;
                if ui.input(|i| i.key_pressed(Key::ArrowUp)) && d.cursor > 0 {
                    d.cursor -= 1;
                    d.input = d.history[d.cursor].clone()
                }
                if ui.input(|i| i.key_pressed(Key::ArrowDown)) && d.cursor < d.history.len() {
                    d.cursor += 1;
                    d.input = d.history.get(d.cursor).cloned().unwrap_or_default()
                }
            }
            let submit = ui.button("Выполнить").clicked();
            send = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) || submit;
            if send {
                r.request_focus();
            }
        });
        if send && !self.desk.input.trim().is_empty() {
            let line = std::mem::take(&mut self.desk.input);
            self.desk.history.push(line.clone());
            if self.desk.history.len() > 64 {
                self.desk.history.remove(0);
            }
            self.desk.cursor = self.desk.history.len();
            self.command(&line)
        }
    }
    fn plugin_ui(&mut self, ui: &mut Ui) {
        ui.label("Расширения Rust   /   ABI v1");
        ui.label("DLL выполняет нативный код. Открывайте только доверенные файлы.");
        if ui.button("Подключить DLL…").clicked()
            && let Some(p) = rfd::FileDialog::new()
                .add_filter("Aqua plug-in", &["dll"])
                .pick_file()
        {
            match Plugin::load(&p) {
                Ok(plugin) => {
                    self.desk.plugin = Some(plugin);
                    self.desk.rt.line("Плагин подключён")
                }
                Err(e) => {
                    self.desk.rt.line(e);
                    self.desk.console = true
                }
            }
        }
        if let Some(plugin) = &self.desk.plugin {
            ui.strong(
                plugin
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy(),
            );
            if ui
                .add_enabled(self.game.is_none(), Button::new("Применить к сцене"))
                .clicked()
            {
                match plugin.apply(&mut self.scene) {
                    Ok(()) => self.note("Параметры применены • Ctrl+Z для отмены"),
                    Err(e) => {
                        self.desk.rt.line(e);
                        self.desk.console = true
                    }
                }
            }
            if ui.button("Отключить").clicked() {
                self.desk.plugin = None
            }
        } else {
            ui.label("Пример в комплекте • plugins/lagoon.dll");
        }
    }
    pub fn windows(&mut self, ctx: &Context, t: f32) {
        if self.standalone || self.home.visible {
            return;
        }
        for (key, id) in [(Key::F2, 1), (Key::F3, 2), (Key::F4, 3)] {
            if ctx.input(|i| i.key_pressed(key)) {
                self.desk.tab = if self.desk.tab == id { 0 } else { id }
            }
        }
        if ctx.input(|i| i.key_pressed(Key::F1)) {
            self.desk.console ^= true
        }
        if ctx.input(|i| i.key_pressed(Key::F6)) {
            self.desk.monitor ^= true
        }
        if ctx.input(|i| i.key_pressed(Key::F7)) {
            self.desk.plugins ^= true
        }
        let before = self.scene.clone();
        let mut open = self.desk.tab > 0;
        if open {
            window("Мастерская", [235., 114.], [731., 540.])
                .min_width(512.)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        for (i, name) in [(1, "Lua"), (2, "Ноды"), (3, "Интерфейс игры")]
                        {
                            ui.selectable_value(&mut self.desk.tab, i, name);
                        }
                    });
                    ui.separator();
                    match self.desk.tab {
                        1 => self.lua_ui(ui, t),
                        2 => self.desk.design.graph(ui, &mut self.scene.logic),
                        _ => self
                            .desk
                            .design
                            .hud(ui, &mut self.scene.logic.hud, self.desk.view),
                    }
                });
            if !open {
                self.desk.tab = 0
            }
        }
        if self.desk.monitor {
            window("Профилировщик   /   F6", [845., 128.], [363., 238.])
                .open(&mut self.desk.monitor)
                .show(ctx, |ui| self.desk.stats.panel(ui));
        }
        if self.desk.plugins {
            let mut show = true;
            window("Плагины   /   F7", [260., 210.], [359., 170.])
                .open(&mut show)
                .show(ctx, |ui| self.plugin_ui(ui));
            self.desk.plugins = show
        }
        if self.desk.console {
            let mut show = true;
            window("Консоль   /   F1", [229., 472.], [601., 205.])
                .open(&mut show)
                .show(ctx, |ui| self.console_ui(ui));
            self.desk.console = show
        }
        if self.scene != before {
            if !self.desk.editing {
                self.checkpoint(before);
                self.desk.editing = true
            }
            if self.scene.logic.lua != self.desk.source && self.desk.watch.is_some() {
                self.desk.watch = None;
                self.desk
                    .rt
                    .line("Локальная правка • отслеживание файла остановлено")
            }
        }
        if !ctx.text_edit_focused() && !ctx.input(|i| i.pointer.primary_down()) {
            self.desk.editing = false
        }
    }
}
impl Stats {
    fn summary(&self) -> String {
        let value = |v: Option<f32>| v.map_or("н/д".into(), |n| format!("{n:.2}"));
        format!(
            "{:.1} FPS     CPU {} %     RAM {} MiB\nКадр {:.2} мс   •   CPU {:.2} мс   •   GPU {} мс",
            self.fps,
            value(self.cpu),
            value(self.ram),
            1000. / self.fps.max(1.),
            self.frame,
            value(self.gpu)
        )
    }
    fn panel(&self, ui: &mut Ui) {
        ui.strong(self.summary());
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 132.), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, 7, col(0x103c59));
        for j in 1..4 {
            let y = r.top() + 33. * j as f32;
            p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], (1., col(0x29607d)));
        }
        let max = self
            .history
            .iter()
            .flatten()
            .copied()
            .fold(16.67f32, f32::max);
        for (i, c) in [0x70dcff, 0xf7d957, 0x98ef63].into_iter().enumerate() {
            if i == 2 && self.gpu.is_none() {
                continue;
            }
            let pts: Vec<_> = self
                .history
                .iter()
                .enumerate()
                .map(|(k, s)| {
                    pos2(
                        r.left() + r.width() * k as f32 / 119.,
                        r.bottom() - 5. - 120. * s[i] / max,
                    )
                })
                .collect();
            if pts.len() > 1 {
                p.add(Shape::line(pts, (1.7, col(c))));
            }
        }
        label(
            p,
            r.left() + 7.,
            r.top() + 12.,
            format!("{max:.1} мс"),
            12.,
            WHITE,
            false,
        );
        ui.label("30 с    •    голубой — кадр, жёлтый — CPU, зелёный — GPU сцены");
        if self.gpu.is_none() {
            ui.label("Нет данных Vulkan timestamp query.");
        }
    }
}
