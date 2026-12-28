use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read, Seek, SeekFrom, Write},
    ops::{Add, Mul, Sub},
    path::Path,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = V;
    fn add(self, r: V) -> V {
        V(self.0 + r.0, self.1 + r.1, self.2 + r.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, r: V) -> V {
        V(self.0 - r.0, self.1 - r.1, self.2 - r.2)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, s: f32) -> V {
        V(self.0 * s, self.1 * s, self.2 * s)
    }
}
impl V {
    pub fn dot(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn xz(self) -> V {
        V(self.0, 0., self.2)
    }
    pub fn four(self, w: f32) -> [f32; 4] {
        [self.0, self.1, self.2, w]
    }
}
pub const UP: V = V(0., 1., 0.);
pub const LIMIT: usize = 512;
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Spawn,
    Island,
    Block,
    Spring,
    Star,
    Gate,
    Tree,
    Turbine,
    Flowers,
    Bubble,
}
use Kind::*;
pub const PALETTE: [Kind; 9] = [
    Island, Block, Spring, Star, Gate, Tree, Turbine, Flowers, Bubble,
];
impl Kind {
    pub fn info(self) -> (&'static str, u32, f32) {
        match self {
            Spawn => ("Игрок", 0x009cff, 1.),
            Island => ("Остров", 0x78d329, 2.4),
            Block => ("Платформа", 0x14bde6, 1.35),
            Spring => ("Батут", 0xf5498d, 0.95),
            Star => ("Звезда", 0xffbb0d, 0.53),
            Gate => ("Портал", 0x21fad8, 1.35),
            Tree => ("Дерево", 0x64cc29, 1.),
            Turbine => ("Ветряк", 0xe4faff, 1.),
            Flowers => ("Цветы", 0xfffdf5, 1.),
            Bubble => ("Пузырь", 0x71dfff, 0.7),
        }
    }
    pub fn solid(self) -> bool {
        matches!(self, Island | Block | Spring)
    }
}
pub fn rgb(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Object {
    pub name: String,
    pub kind: Kind,
    pub pos: V,
    pub size: f32,
    pub color: [u8; 3],
}
impl Object {
    pub fn new(kind: Kind, pos: V) -> Self {
        let (name, c, size) = kind.info();
        Self {
            name: name.into(),
            kind,
            pos,
            size,
            color: rgb(c),
        }
    }
    pub fn covers(&self, p: V) -> bool {
        let d = (p - self.pos).xz();
        match self.kind {
            Block => d.0.abs().max(d.2.abs()) <= self.size,
            Island | Spring => d.dot(d) <= self.size * self.size,
            _ => false,
        }
    }
    pub fn center(&self) -> V {
        self.pos
            + UP * self.size
                * match self.kind {
                    Spawn => 0.91,
                    Tree => 2.15,
                    Turbine => 4.,
                    Gate => 1.1,
                    Flowers => 0.16,
                    _ => 0.,
                }
    }
    pub fn radius(&self) -> f32 {
        self.size
            * match self.kind {
                Tree => 1.45,
                Turbine => 2.,
                Flowers => 0.7,
                _ => 1.,
            }
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Scene {
    pub version: u32,
    pub name: String,
    pub objects: Vec<Object>,
    pub speed: f32,
    pub jump: f32,
    pub clouds: f32,
    pub water: [u8; 3],
    pub bubbles: bool,
    pub grass: bool,
    #[serde(default)]
    pub logic: crate::logic::Logic,
}
impl Scene {
    pub fn empty() -> Self {
        Self {
            version: 2,
            name: "Новый мир".into(),
            objects: vec![
                Object::new(Spawn, V(0., 0., 0.)),
                Object::new(Island, V(0., 0., 0.)),
            ],
            speed: 5.5,
            jump: 8.,
            clouds: 0.55,
            water: rgb(0x00c2ee),
            bubbles: true,
            grass: true,
            logic: Default::default(),
        }
    }
    pub fn demo() -> Self {
        let mut s = Self::empty();
        s.name = "Лазурный берег".into();
        s.objects.clear();
        for (kind, x, y, z, size, name) in [
            (Spawn, 0., 0., 3.1, 1., "Капля"),
            (Island, 0., 0., 1., 8.4, "Зелёный мыс"),
            (Star, -2.45, 1.1, 1.7, 0.5, "Звезда 01"),
            (Star, 2.7, 1.2, -0.3, 0.55, "Звезда 02"),
            (Star, 0., 1.45, -4.7, 0.53, "Звезда 03"),
            (Spring, 0., 0.16, -6., 1.05, "Батут"),
            (Island, 1., 1., -11., 3.4, "Остров ветра"),
            (Star, 1., 2.24, -10., 0.58, "Звезда 04"),
            (Block, -0.4, 1.72, -16., 1.65, "Ступень"),
            (Star, -0.4, 2.9, -16., 0.58, "Звезда 05"),
            (Island, -1.2, 2., -22., 4.8, "Маяк"),
            (Gate, -1.2, 2., -22., 1.75, "Финиш"),
            (Tree, -4.5, 0., 0., 1.42, "Лайм"),
            (Tree, 4.85, 0., -1.45, 1.55, "Мандарин"),
            (Tree, 6., 0., 1., 0.85, "Лайм"),
            (Tree, -3., 0., -4.8, 0.93, "Лайм"),
            (Turbine, 2.55, 1., -12., 1.52, "Ветряк"),
            (Tree, -4., 2., -22., 1.3, "Лайм"),
            (Bubble, 2.23, 2.25, 2., 0.41, "Пузырь"),
            (Bubble, -1.7, 2.45, 0., 0.29, "Пузырь"),
            (Bubble, -2.8, 1.3, 3.82, 0.24, "Пузырь"),
            (Bubble, 3.75, 1.55, 1.6, 0.18, "Пузырь"),
        ] {
            let mut o = Object::new(kind, V(x, y, z));
            o.size = size;
            o.name = name.into();
            if name == "Мандарин" {
                o.color = rgb(0x99dc16)
            }
            s.objects.push(o);
        }
        for (i, (x, z)) in [
            (-2., 4.3),
            (1.7, 4.6),
            (-3.5, 2.),
            (3.15, 2.6),
            (-1.65, -1.),
            (1.9, -2.9),
            (-4.9, 1.4),
            (4., 0.8),
            (-0.9, 5.2),
        ]
        .into_iter()
        .enumerate()
        {
            let mut o = Object::new(Flowers, V(x, 0., z));
            if i % 3 == 1 {
                o.color = rgb(0xff649c)
            }
            s.objects.push(o)
        }
        s
    }
    pub fn floor(&self, p: V) -> Option<(f32, Kind)> {
        self.objects
            .iter()
            .filter(|o| o.covers(p) && o.pos.1 <= p.1 + 0.001)
            .max_by(|a, b| a.pos.1.total_cmp(&b.pos.1))
            .map(|o| (o.pos.1, o.kind))
    }
    pub fn validate(&self) -> io::Result<()> {
        let ok = |v: f32, min, max| (min..=max).contains(&v);
        if self.version != 2
            || !self.logic.valid()
            || self.objects.len() > LIMIT
            || self.objects.first().map(|o| o.kind) != Some(Spawn)
            || self.objects.iter().skip(1).any(|o| o.kind == Spawn)
            || self.name.chars().count() > 48
            || !ok(self.speed, 1., 16.)
            || !ok(self.jump, 3., 16.)
            || !ok(self.clouds, 0., 1.)
            || self.objects.iter().any(|o| {
                o.name.chars().count() > 48
                    || !ok(o.size, 0.15, 30.)
                    || !ok(o.pos.0, -150., 150.)
                    || !ok(o.pos.1, -1., 70.)
                    || !ok(o.pos.2, -150., 150.)
                    || (o.kind == Spawn && o.size != 1.)
            })
        {
            return Err(io::Error::other("Проверьте версию, лимиты и точку старта"));
        }
        Ok(())
    }
    fn parse(bytes: &[u8]) -> io::Result<Self> {
        let mut s: Self = serde_json::from_slice(bytes)?;
        if s.version == 1 {
            s.version = 2;
        }
        s.validate()?;
        Ok(s)
    }
    pub fn load(p: &Path) -> io::Result<Self> {
        let mut bytes = Vec::new();
        fs::File::open(p)?
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(io::Error::other("Файл сцены больше 1 МБ"));
        }
        Self::parse(&bytes)
    }
    pub fn save(&self, p: &Path) -> io::Result<()> {
        self.validate()?;
        let bytes = serde_json::to_vec_pretty(self)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(io::Error::other("Сцена больше 1 МБ"));
        }
        let tmp = p.with_extension("aqua.tmp");
        let mut out = fs::File::create_new(&tmp)?;
        let res = (|| {
            out.write_all(&bytes)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&tmp, p)
        })();
        if res.is_err() {
            let _ = fs::remove_file(tmp);
        }
        res
    }
    pub fn export(&self, p: &Path) -> io::Result<()> {
        self.validate()?;
        crate::logic::Script::compile(&self.logic.lua)
            .map_err(|e| io::Error::other(e.to_string()))?;
        let data = serde_json::to_vec(self)?;
        if data.len() as u64 > MAX_BYTES {
            return Err(io::Error::other("Сцена больше 1 МБ"));
        }
        let mut src = fs::File::open(std::env::current_exe()?)?;
        let mut dest = fs::File::create_new(p)?;
        let result = (|| {
            io::copy(&mut src, &mut dest)?;
            dest.write_all(&data)?;
            dest.write_all(&(data.len() as u64).to_le_bytes())?;
            dest.write_all(TAG)?;
            dest.sync_all()
        })();
        drop(dest);
        if result.is_err() {
            let _ = fs::remove_file(p);
        }
        result
    }
    pub fn embedded() -> io::Result<Option<Self>> {
        let mut src = fs::File::open(std::env::current_exe()?)?;
        let end = src.seek(SeekFrom::End(-16))?;
        let mut buf = [0; 16];
        src.read_exact(&mut buf)?;
        if &buf[8..] != TAG {
            return Ok(None);
        }
        let len = u64::from_le_bytes(buf[..8].try_into().unwrap());
        if len > MAX_BYTES || len > end {
            return Err(io::Error::other("Ошибка размера сцены"));
        }
        src.seek(SeekFrom::Start(end - len))?;
        let mut data = vec![0; len as usize];
        src.read_exact(&mut data)?;
        Self::parse(&data).map(Some)
    }
}
const TAG: &[u8; 8] = b"AQUA1LVL";
const MAX_BYTES: u64 = 1024 * 1024;

pub struct Game {
    pub pos: V,
    pub vy: f32,
    pub ground: bool,
    pub collected: Vec<bool>,
    pub total: usize,
    pub score: usize,
    pub won: bool,
    pub time: f32,
    pub step: f32,
    pub facing: f32,
    pub locked: bool,
}
impl Game {
    pub fn new(s: &Scene) -> Self {
        Self {
            pos: s.objects[0].pos,
            vy: 0.,
            ground: false,
            collected: vec![false; s.objects.len()],
            total: s.objects.iter().filter(|o| o.kind == Star).count(),
            score: 0,
            won: false,
            time: 0.,
            step: 0.,
            facing: 0.,
            locked: false,
        }
    }
    pub fn tick(&mut self, s: &Scene, dir: V, jump: bool, dt: f32) {
        if self.won {
            return;
        }
        self.time += dt;
        if jump && self.ground {
            self.vy = s.jump
        }
        if dir.len() > 0. {
            self.pos = self.pos + dir * (s.speed * dt / dir.len());
            self.step += dt * s.speed * 2.8;
            self.facing = dir.0.atan2(dir.2);
        } else {
            self.step = 0.
        }
        self.vy -= 19.6 * dt;

        let mut floor = s.floor(self.pos);
        if self.ground
            && self.vy < 0.
            && let Some((y, Spring)) = s.floor(self.pos + UP * 0.2)
        {
            floor = Some((y, Spring))
        }
        self.ground = false;
        self.pos.1 += self.vy * dt;
        if let Some((y, k)) = floor
            && self.pos.1 <= y
            && self.vy < 0.
        {
            self.pos.1 = y;
            self.ground = k != Spring;
            self.vy = if self.ground { 0. } else { s.jump * 1.62 };
        }
        if self.pos.1 < -1.45 || self.pos.xz().len() > 255. {
            self.pos = s.objects[0].pos;
            self.vy = 0.;
            self.ground = false;
        }
        self.locked = false;
        let mut gate = false;
        let mut has_gate = false;
        for (i, o) in s.objects.iter().enumerate() {
            let d = (self.pos + UP * 0.9 - o.center()).len();
            if o.kind == Star && !self.collected[i] && d < o.size + 0.72 {
                self.collected[i] = true;
                self.score += 1;
            }
            if o.kind == Gate {
                has_gate = true;
                gate |= d < o.size + 0.3
            }
        }
        self.locked = gate && self.score < self.total;
        self.won = self.score == self.total && (gate || (!has_gate && self.total > 0));
    }
}
