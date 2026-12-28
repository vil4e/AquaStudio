use crate::scene::{Game, Scene, V};
use mlua::{ChunkMode, Function, HookTriggers, Lua, LuaOptions, StdLib, Table, Value, VmState};
use serde::{Deserialize, Serialize};
use std::{cell::Cell, rc::Rc};

pub const TEMPLATE: &str = r#"-- Aqua · Lua 5.4
function on_start()
    print("Hello from Aqua!")
end

function on_star()
    message = "Stars: " .. score .. " / " .. total
end

function on_button(id)
    if id == "boost" then
        vy = 10
    end
end

function on_update(dt)
    -- speed = 6 + math.sin(time)
end
"#;

#[derive(Serialize, Deserialize, PartialEq, Clone, Copy, Debug)]
pub enum Op {
    Start,
    Star,
    Jump,
    Win,
    Button,
    AtLeast,
    Speed,
    JumpPower,
    Impulse,
    Message,
    Respawn,
    Bubbles,
    Call,
}
impl Op {
    pub const ALL: [Self; 13] = [
        Self::Start,
        Self::Star,
        Self::Jump,
        Self::Win,
        Self::Button,
        Self::AtLeast,
        Self::Speed,
        Self::JumpPower,
        Self::Impulse,
        Self::Message,
        Self::Respawn,
        Self::Bubbles,
        Self::Call,
    ];
    pub fn name(self) -> &'static str {
        use Op::*;
        match self {
            Start => "Старт",
            Star => "Собрана звезда",
            Jump => "Прыжок",
            Win => "Победа",
            Button => "Кнопка HUD",
            AtLeast => "Звёзд не меньше",
            Speed => "Скорость",
            JumpPower => "Сила прыжка",
            Impulse => "Толчок вверх",
            Message => "Сообщение",
            Respawn => "На старт",
            Bubbles => "Пузыри",
            Call => "Вызвать Lua",
        }
    }
    pub fn event(self) -> bool {
        matches!(
            self,
            Self::Start | Self::Star | Self::Jump | Self::Win | Self::Button
        )
    }
}
#[derive(Serialize, Deserialize, PartialEq, Clone)]
pub struct Node {
    pub op: Op,
    pub x: f32,
    pub y: f32,
    pub next: Option<usize>,
    pub text: String,
    pub value: f32,
}
impl Node {
    pub fn new(op: Op, x: f32, y: f32) -> Self {
        Self {
            op,
            x,
            y,
            next: None,
            text: match op {
                Op::Button => "boost",
                Op::Call => "on_boost",
                _ => "Отлично!",
            }
            .into(),
            value: match op {
                Op::AtLeast | Op::Bubbles => 1.,
                _ => 9.,
            },
        }
    }
}
#[derive(Serialize, Deserialize, PartialEq, Clone, Copy, Debug)]
pub enum WidgetType {
    Score,
    Clock,
    Text,
    Button,
}
#[derive(Serialize, Deserialize, PartialEq, Clone)]
pub struct Hud {
    pub kind: WidgetType,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub text: String,
    pub key: String,
    pub color: [u8; 3],
}
impl Hud {
    pub fn new(kind: WidgetType) -> Self {
        Self {
            kind,
            x: 0.02,
            y: 0.03,
            scale: 1.,
            text: match kind {
                WidgetType::Button => "Прыжок",
                WidgetType::Text => "Лазурный берег",
                _ => "",
            }
            .into(),
            key: "boost".into(),
            color: [0, 141, 216],
        }
    }
}
#[derive(Serialize, Deserialize, PartialEq, Clone)]
pub struct Logic {
    pub lua: String,
    pub nodes: Vec<Node>,
    pub hud: Vec<Hud>,
}
impl Default for Logic {
    fn default() -> Self {
        Self {
            lua: String::new(),
            nodes: Vec::new(),
            hud: vec![Hud::new(WidgetType::Score)],
        }
    }
}
impl Logic {
    pub fn example() -> Self {
        let mut first = Node::new(Op::Button, 35., 62.);
        first.next = Some(1);
        let mut second = Node::new(Op::Impulse, 251., 62.);
        second.next = Some(2);
        second.value = 11.;
        let mut msg = Node::new(Op::Message, 467., 62.);
        msg.text = "Суперпрыжок!".into();
        let mut btn = Hud::new(WidgetType::Button);
        btn.x = 0.96;
        btn.y = 0.85;
        btn.color = [66, 169, 24];
        let mut clock = Hud::new(WidgetType::Clock);
        clock.y = 0.125;
        Self {
            lua: TEMPLATE.replace("vy = 10", "print(id)"),
            nodes: vec![first, second, msg],
            hud: vec![Hud::new(WidgetType::Score), clock, btn],
        }
    }
    pub fn valid(&self) -> bool {
        self.lua.len() <= 131072
            && self.nodes.len() <= 96
            && self.hud.len() <= 32
            && self.nodes.iter().all(|n| {
                n.text.chars().count() <= 96
                    && n.x.abs() <= 4096.
                    && n.y.abs() <= 4096.
                    && n.value.abs() <= 1000.
                    && n.next
                        .is_none_or(|i| i < self.nodes.len() && !self.nodes[i].op.event())
            })
            && (0..self.nodes.len()).all(|i| self.can_link(i, self.nodes[i].next))
            && self.hud.iter().all(|h| {
                (0.0..=1.).contains(&h.x)
                    && (0.0..=1.).contains(&h.y)
                    && (0.5..=2.).contains(&h.scale)
                    && h.text.chars().count() <= 64
                    && h.key.chars().count() <= 32
            })
    }
    pub fn can_link(&self, from: usize, mut to: Option<usize>) -> bool {
        for _ in 0..=self.nodes.len() {
            let Some(i) = to else { return true };
            if i == from || i >= self.nodes.len() || self.nodes[i].op.event() {
                return false;
            }
            to = self.nodes[i].next
        }
        false
    }
    pub fn remove(&mut self, i: usize) {
        self.nodes.remove(i);
        for n in &mut self.nodes {
            n.next = n
                .next
                .filter(|v| *v != i)
                .map(|v| if v > i { v - 1 } else { v })
        }
    }
}
pub struct Script {
    lua: Lua,
    env: Table,
    budget: Rc<Cell<u32>>,
}
impl Script {
    pub fn compile(src: &str) -> mlua::Result<Self> {
        let lua = Lua::new_with(
            StdLib::MATH | StdLib::TABLE | StdLib::STRING,
            LuaOptions::default(),
        )?;
        lua.set_memory_limit(8 * 1024 * 1024)?;
        let budget = Rc::new(Cell::new(200u32));
        let counter = budget.clone();
        lua.set_hook(
            HookTriggers::new().every_nth_instruction(1000),
            move |_, _| {
                let n = counter.get();
                if n == 0 {
                    return Err(mlua::Error::runtime("Лимит инструкций Lua"));
                }
                counter.set(n - 1);
                Ok(VmState::Continue)
            },
        )?;
        let env = lua.create_table()?;
        for k in [
            "math", "table", "string", "tonumber", "tostring", "pairs", "ipairs", "next", "select",
            "type", "assert", "error",
        ] {
            env.set(k, lua.globals().get::<Value>(k)?)?;
        }
        // Messages are drained through a private registry slot, outside the script environment.
        let out = lua.create_table()?;
        lua.set_named_registry_value("out", &out)?;
        env.set(
            "print",
            lua.create_function(move |_, args: mlua::Variadic<Value>| {
                if out.raw_len() < 32 {
                    let line = args
                        .iter()
                        .take(8)
                        .map(|v| {
                            v.to_string()
                                .map(|s| s.chars().take(128).collect::<String>())
                        })
                        .collect::<mlua::Result<Vec<_>>>()?
                        .join(" ");
                    out.raw_push(line)?;
                }
                Ok(())
            })?,
        )?;
        lua.load(src)
            .set_name("scene.lua")
            .set_mode(ChunkMode::Text)
            .set_environment(env.clone())
            .exec()?;
        for k in [
            "on_start",
            "on_star",
            "on_jump",
            "on_win",
            "on_button",
            "on_update",
        ] {
            if !matches!(env.get::<Value>(k)?, Value::Nil | Value::Function(_)) {
                return Err(mlua::Error::runtime(format!("{k} должна быть функцией")));
            }
        }
        Ok(Self { lua, env, budget })
    }
    fn call(
        &self,
        name: &str,
        arg: &str,
        dt: f32,
        s: &mut Scene,
        g: &mut Game,
    ) -> mlua::Result<(Vec<String>, String)> {
        self.budget.set(200);
        let e = &self.env;
        for (k, v) in [
            ("speed", s.speed),
            ("jump", s.jump),
            ("x", g.pos.0),
            ("y", g.pos.1),
            ("z", g.pos.2),
            ("vy", g.vy),
            ("time", g.time),
        ] {
            e.set(k, v)?
        }
        e.set("score", g.score)?;
        e.set("total", g.total)?;
        e.set("ground", g.ground)?;
        e.set("bubbles", s.bubbles)?;
        e.set("message", "")?;
        if name == "=console" {
            self.lua
                .load(arg)
                .set_name("console")
                .set_mode(ChunkMode::Text)
                .set_environment(e.clone())
                .exec()?;
        } else if let Some(f) = e.get::<Option<Function>>(name)? {
            match name {
                "on_update" => f.call::<()>(dt)?,
                "on_button" => f.call::<()>(arg)?,
                _ => f.call::<()>(())?,
            }
        } else if !name.starts_with("on_") {
            return Err(mlua::Error::runtime(format!("Нет функции {name}")));
        }
        let val = |k: &str, lo: f32, hi: f32| -> mlua::Result<f32> {
            let v = e.get::<f32>(k)?;
            if v.is_finite() {
                Ok(v.clamp(lo, hi))
            } else {
                Err(mlua::Error::runtime(format!("Некорректное число {k}")))
            }
        };
        let pos = V(
            val("x", -250., 250.)?,
            val("y", -3., 105.)?,
            val("z", -250., 250.)?,
        );
        let speed = val("speed", 1., 16.)?;
        let jump = val("jump", 3., 16.)?;
        let vy = val("vy", -80., 24.)?;
        let msg = e.get::<String>("message")?.chars().take(100).collect();
        let log = self.lua.named_registry_value::<Table>("out")?;
        let lines = log
            .clone()
            .sequence_values()
            .collect::<mlua::Result<Vec<String>>>()?;
        log.clear()?;
        s.bubbles = e.get("bubbles")?;
        s.speed = speed;
        s.jump = jump;
        g.pos = pos;
        g.vy = vy;
        Ok((lines, msg))
    }
}
#[derive(Default)]
pub struct Runtime {
    pub script: Option<Script>,
    pub error: String,
    pub log: Vec<String>,
    pub banner: String,
    pub ttl: f32,
}
impl Runtime {
    pub fn line(&mut self, x: impl ToString) {
        for l in x.to_string().lines().take(12) {
            self.log.push(l.chars().take(500).collect())
        }
        if self.log.len() > 250 {
            self.log.drain(..self.log.len() - 250);
        }
    }
    pub fn notice(&mut self, s: &str) {
        self.banner = s.chars().take(100).collect();
        self.ttl = 2.
    }
    pub fn reload(&mut self, src: &str) -> bool {
        match Script::compile(src) {
            Ok(vm) => {
                self.script = Some(vm);
                self.error.clear();
                self.line("Lua 5.4 • загружено");
                true
            }
            Err(e) => {
                self.error = e.to_string();
                self.line(&e);
                false
            }
        }
    }
    pub fn run(&mut self, name: &str, arg: &str, dt: f32, s: &mut Scene, g: &mut Game) {
        let Some(vm) = &self.script else { return };
        match vm.call(name, arg, dt, s, g) {
            Ok((lines, msg)) => {
                for line in lines {
                    self.line(line)
                }
                if !msg.is_empty() {
                    self.notice(&msg)
                }
            }
            Err(e) => {
                self.error = e.to_string();
                self.line(e);
                if name != "=console" {
                    self.script = None;
                    self.notice("Ошибка Lua • F1")
                }
            }
        }
    }
    pub fn fire(&mut self, logic: &Logic, op: Op, key: &str, s: &mut Scene, g: &mut Game) {
        use Op::*;
        let handler = match op {
            Start => "on_start",
            Star => "on_star",
            Jump => "on_jump",
            Win => "on_win",
            Button => "on_button",
            _ => return,
        };
        self.run(handler, key, 0., s, g);
        for start in logic
            .nodes
            .iter()
            .filter(|n| n.op == op && (op != Button || n.text == key))
        {
            let mut next = start.next;
            for _ in 0..logic.nodes.len() {
                let Some(n) = next.and_then(|i| logic.nodes.get(i)) else {
                    break;
                };
                match n.op {
                    AtLeast if (g.score as f32) < n.value => break,
                    Speed => s.speed = n.value.clamp(1., 16.),
                    JumpPower => s.jump = n.value.clamp(3., 16.),
                    Impulse => {
                        g.vy = n.value.clamp(0., 24.);
                        g.ground = false
                    }
                    Respawn => {
                        g.pos = s.objects[0].pos;
                        g.vy = 0.;
                        g.ground = false
                    }
                    Bubbles => s.bubbles = n.value > 0.,
                    Message => self.notice(&n.text),
                    Call => self.run(&n.text, "", 0., s, g),
                    _ => {}
                }
                next = n.next
            }
        }
    }
}
