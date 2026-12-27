use crate::{renderer::*, scene::*};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Default)]
pub struct World {
    pub batches: [Vec<Instance>; COUNT],
    pub flat: Vec<Instance>,
}
fn uniform(x: f32) -> V {
    V(x, x, x)
}
fn tint(c: u32, k: f32) -> u32 {
    let [r, g, b] = rgb(c).map(|v| (v as f32 * k) as u8);
    u32::from_be_bytes([0, r, g, b])
}
fn rand(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}
impl World {
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, mesh: usize, p: V, s: V, c: u32, m: u8, yaw: f32, roll: f32) {
        let [r, g, b] = rgb(c).map(|q| q as f32 / 255.);
        self.batches[mesh].push(Instance {
            pos: p.four(0.),
            size: s.four(0.),
            color: [r, g, b, m as f32],
            rot: [yaw.sin(), yaw.cos(), roll.sin(), roll.cos()],
        });
    }
    fn shape(&mut self, k: usize, p: V, s: V, c: u32, m: u8) {
        self.put(k, p, s, c, m, 0., 0.)
    }
    fn shade(&mut self, p: V, r: f32) {
        self.shape(SHADE, p + UP * 0.012, V(r, 1., r * 0.82), 0x123545, 5)
    }
    fn hero(&mut self, p: V, c: u32, face: f32, step: f32, time: f32, jumping: bool) {
        let right = V(face.cos(), 0., -face.sin());
        let front = V(face.sin(), 0., face.cos());
        let bob = 0.032 * (time * 3.).sin() + step.sin().abs() * 0.08;
        let head = p + UP * (1.29 + bob);
        self.shape(BALL, head, uniform(0.575), c, 1);
        self.shape(
            BALL,
            p + UP * (0.57 + bob),
            V(0.41, 0.51, 0.41),
            tint(c, 0.89),
            1,
        );
        self.put(
            BALL,
            p + UP * (0.54 + bob) + front * 0.298,
            V(0.283, 0.329, 0.125),
            0xaffafa,
            1,
            face,
            0.,
        );
        for s in [-1., 1.] {
            let swing = step.sin() * s;
            self.put(
                BALL,
                p + right * (0.232 * s)
                    + UP * (0.148 + swing.max(0.) * 0.16)
                    + front * (0.081 + swing * 0.18),
                V(0.21, 0.152, 0.29),
                tint(c, 0.83),
                1,
                face,
                0.,
            );
            self.put(
                BALL,
                p + right * (0.47 * s) + UP * (0.62 + bob + if jumping { 0.22 } else { 0. })
                    - front * (swing * 0.2),
                V(0.138, 0.313, 0.159),
                c,
                1,
                face,
                s * if jumping { 2.2 } else { 0.51 },
            );
            let eye = head + front * 0.545 + right * (0.169 * s);
            let blink = (time % 4.8 - 3.).abs() < 0.066;
            self.put(
                MINI,
                eye,
                V(0.049, if blink { 0.013 } else { 0.094 }, 0.032),
                0x003363,
                8,
                face,
                0.,
            );
            if !blink {
                self.shape(
                    MINI,
                    eye + UP * 0.037 + front * 0.028,
                    uniform(0.017),
                    0xffffff,
                    8,
                )
            }
            self.put(
                MINI,
                head + front * 0.48 + right * (0.284 * s) - UP * 0.091,
                V(0.073, 0.032, 0.025),
                0xff98ad,
                8,
                face + s * 0.51,
                0.,
            );
        }
        for i in -5..=5 {
            let a = i as f32 / 5.;
            self.shape(
                MINI,
                head + front * 0.556 + right * (0.084 * a) + UP * (-0.155 + a * a * 0.042),
                uniform(0.014),
                0x003663,
                8,
            )
        }
        for s in [-1., 1.] {
            self.put(
                BALL,
                head + right * (s * 0.13) + UP * 0.64,
                V(0.086, 0.208, 0.094),
                if s > 0. { 0xbafa14 } else { 0x5add21 },
                1,
                face,
                -s * 1.07,
            )
        }
    }
    fn windmill(&mut self, p: V, k: f32, c: u32, t: f32) {
        self.shape(CYL, p + UP * (2. * k), V(0.116, 2., 0.116) * k, c, 0);
        let center = p + V(0., 4., 0.21) * k;
        self.shape(BALL, center, uniform(k * 0.222), 0x13acdf, 1);
        for i in 0..3 {
            let a = i as f32 * TAU / 3. + t * 0.61;
            let d = V(-a.sin(), a.cos(), 0.) * k;
            self.put(
                BALL,
                center + d * 1.02,
                V(0.134, 1.016, 0.063) * k,
                c,
                0,
                0.,
                a,
            );
            self.put(
                CUBE,
                center + d * 1.88,
                V(0.064, 0.073, 0.034) * k,
                0x21bedf,
                1,
                0.,
                a,
            );
        }
    }
    fn tree(&mut self, p: V, k: f32, c: u32) {
        self.shape(CYL, p + UP * k, V(0.196, 1., 0.196) * k, 0xaf6938, 0);
        for (x, y, z, r, shade) in [
            (-0.55, 1.91, 0., 0.75, 0.86),
            (0.53, 1.99, -0.05, 0.81, 0.92),
            (0., 2.59, 0., 0.95, 1.04),
            (0., 1.97, 0.37, 0.73, 1.),
        ] {
            self.shape(
                BALL,
                p + V(x, y, z) * k,
                V(r, r * 1.19, r) * k,
                tint(c, shade),
                0,
            );
        }
        for (x, y, z) in [(-0.7, 2.25, 0.69), (0.4, 1.82, 1.), (0.25, 2.91, 0.9)] {
            self.shape(MINI, p + V(x, y, z) * k, uniform(0.14 * k), 0xff752b, 1)
        }
        self.shade(p, k * 1.8);
    }
    fn flowers(&mut self, p: V, k: f32, c: u32) {
        for i in 0..5 {
            let a = i as f32 * 2.4;
            let origin = p + V(a.sin(), 0., a.cos()) * (i as f32 * 0.16 * k);
            let h = (0.27 + a.cos() * 0.064) * k;
            let center = origin + UP * h;
            self.shape(
                MINI,
                origin + UP * (h * 0.5),
                V(0.014 * k, h * 0.53, 0.014 * k),
                0x258831,
                0,
            );
            self.shape(MINI, center, uniform(0.063 * k), 0xffaf0a, 4);
            for j in 0..6 {
                let b = j as f32 * TAU / 6.;
                self.put(
                    MINI,
                    center + V(-b.sin(), b.cos() * 0.8, -b.cos() * 0.6) * (k * 0.082),
                    V(0.043, 0.068, 0.042) * k,
                    c,
                    4,
                    0.,
                    b,
                )
            }
        }
    }
    fn island(&mut self, p: V, k: f32, c: u32, grass: bool) {
        let h = (p.1 + 1.55).min(k * 0.56).max(0.25);
        self.shape(
            CYL,
            p - UP * (h * 0.5 + 0.11),
            V(k * 0.97, h * 0.5, k * 0.97),
            0xe7ae64,
            3,
        );
        self.shape(CYL, p - UP * 0.145, V(k, 0.145, k), c, 2);
        if grass {
            let mut seed = 211;
            for _ in 0..((k * k * 34.) as usize).min(2700) {
                let r = rand(&mut seed).sqrt() * k * 0.992;
                let a = rand(&mut seed) * TAU;
                let root = p + V(a.sin() * r, 0., a.cos() * r);
                let scale = rand(&mut seed) * 0.107 + 0.047;
                let blade = tint(c, 0.69 + rand(&mut seed) * 0.45);
                for j in 0..3 {
                    self.put(
                        LEAF,
                        root,
                        V(0.029, scale, 1.),
                        blade,
                        7,
                        a + j as f32 * 2.1,
                        0.,
                    )
                }
            }
        }
    }
    pub fn build(&mut self, s: &Scene, g: Option<&Game>, t: f32, cam: Camera) {
        for b in &mut self.batches {
            b.clear()
        }
        self.flat.clear();
        self.shape(SKY, V::default(), uniform(1.), 0, 9);
        let mut seed = 851;
        for i in 0..26 {
            let a = i as f32 / 26. * TAU;
            let dist = 40. + rand(&mut seed) * 19.;
            let p = cam.eye.xz() + V(a.sin() * dist, -3.2, a.cos() * dist);
            let h = 3.5 + rand(&mut seed) * 4.4;
            self.shape(
                BALL,
                p,
                V(10. + rand(&mut seed) * 5., h, 11.),
                if i % 3 == 0 { 0x329fb5 } else { 0x77d625 },
                0,
            );
            if i % 4 == 1 {
                self.windmill(p + UP * (h - 0.2), 1.6, 0xffffff, t)
            }
        }
        if s.bubbles {
            for _ in 0..32 {
                let x = (rand(&mut seed) - 0.5) * 39.;
                let z = (rand(&mut seed) - 0.74) * 32.;
                let y = (rand(&mut seed) * 12. + t * 0.22) % 12.;
                self.shape(
                    SOAP,
                    V(x + 0.29 * (t + x).sin(), y, z),
                    uniform(0.1 + rand(&mut seed) * 0.55),
                    0x6eeafa,
                    6,
                )
            }
        }
        for (idx, o) in s.objects.iter().enumerate() {
            use Kind::*;
            let p = o.pos;
            let k = o.size;
            let [r, b, l] = o.color;
            let c = u32::from_be_bytes([0, r, b, l]);
            let anim = t * 1.8 + idx as f32;
            match o.kind {
                Spawn => {
                    let (pos, face, step, jump) = g
                        .map(|g| (g.pos, g.facing, g.step, !g.ground))
                        .unwrap_or((p, 0., 0., false));
                    self.hero(pos, c, face, step, t, jump);
                    if let Some((y, _)) = s.floor(pos) {
                        self.shade(pos.xz() + UP * y, 0.78)
                    }
                }
                Island => self.island(p, k, c, s.grass && (p - cam.eye).len() < k + 24.),
                Block => {
                    self.shape(CUBE, p - UP * 0.27, V(k, 0.27, k), c, 1);
                    self.shape(
                        CUBE,
                        p - UP * 0.19,
                        V(k + 0.006, 0.037, k + 0.006),
                        0xf4ffff,
                        8,
                    );
                }
                Spring => {
                    self.shape(CYL, p - UP * 0.118, V(k, 0.118, k), c, 1);
                    for a in [0.47, 0.86] {
                        self.put(RING, p, uniform(a * k), 0xfffbd1, 10, 0., 0.);
                    }
                }
                Star => {
                    if g.is_some_and(|g| g.collected[idx]) {
                        continue;
                    }
                    self.put(
                        GEM,
                        p + UP * (0.108 * anim.sin()),
                        uniform(k),
                        c,
                        4,
                        0.68 * (anim * 0.75).sin(),
                        0.115 * anim.sin(),
                    );
                    if let Some((y, _)) = s.floor(p) {
                        self.shade(p.xz() + UP * y, k * 0.88)
                    }
                    let sparkle = p + V(0.79, 0.7, 0.) * k;
                    for a in [0., FRAC_PI_2] {
                        self.put(
                            MINI,
                            sparkle,
                            V(0.026, 0.21, 0.025) * (k * (1.01 + anim.sin())),
                            0xffffff,
                            8,
                            0.,
                            a,
                        )
                    }
                }
                Gate => {
                    self.shape(RING, o.center(), uniform(k), c, 1);
                    for j in 0..12 {
                        let a = j as f32 * TAU / 12. + t;
                        self.shape(
                            MINI,
                            o.center() + V(a.sin(), a.cos(), 0.102) * k,
                            uniform(0.051 * k),
                            0xffffff,
                            8,
                        )
                    }
                }
                Tree => self.tree(p, k, c),
                Turbine => self.windmill(p, k, c, t),
                Flowers => self.flowers(p, k, c),
                Bubble => self.shape(SOAP, p + UP * (anim.sin() * 0.11), uniform(k), c, 6),
            }
        }
        let depth = |i: &Instance| V(i.pos[0], i.pos[1], i.pos[2]).dot(cam.forward());
        self.batches[SOAP].sort_by(|a, b| depth(b).total_cmp(&depth(a)));
        for b in &self.batches {
            self.flat.extend_from_slice(b)
        }
    }
}
