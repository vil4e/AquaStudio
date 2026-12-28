use crate::scene::Scene;
use libloading::Library;
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::FILETIME,
    Media::Audio::*,
    System::{
        ProcessStatus::*,
        Threading::{GetCurrentProcess, GetProcessTimes},
    },
};
#[path = "../plugins/api.rs"]
mod api;
use api::{Apply, Parameters};

pub struct Plugin {
    pub path: PathBuf,
    apply: Apply,
    _library: Library,
}
impl Plugin {
    pub fn load(path: &Path) -> Result<Self, String> {
        let path = path.canonicalize().map_err(|e| e.to_string())?;
        // Only explicit user-selected, trusted native libraries are supported.
        unsafe {
            let lib = Library::new(&path).map_err(|e| e.to_string())?;
            let apply = *lib
                .get::<Apply>(b"aqua_apply_v1\0")
                .map_err(|e| e.to_string())?;
            Ok(Self {
                path,
                apply,
                _library: lib,
            })
        }
    }
    pub fn apply(&self, s: &mut Scene) -> Result<(), String> {
        let mut p = Parameters {
            speed: s.speed,
            jump: s.jump,
            clouds: s.clouds,
            water: s.water,
            bubbles: s.bubbles as u8,
            grass: s.grass as u8,
            hero: s.objects[0].color,
        };
        let result = unsafe { (self.apply)(&mut p, size_of::<Parameters>()) };
        if result != 1 || p.grass > 1 || p.bubbles > 1 {
            return Err("Плагин отклонил параметры".into());
        }
        let mut out = s.clone();
        out.speed = p.speed;
        out.jump = p.jump;
        out.clouds = p.clouds;
        out.water = p.water;
        out.bubbles = p.bubbles != 0;
        out.grass = p.grass != 0;
        out.objects[0].color = p.hero;
        out.validate().map_err(|e| e.to_string())?;
        *s = out;
        Ok(())
    }
}
fn wave() -> Vec<u8> {
    let hz = 44100u32;
    let count = 2950u32;
    let mut data = Vec::new();
    data.extend(b"RIFF");
    data.extend((36 + count * 2).to_le_bytes());
    data.extend(b"WAVEfmt ");
    data.extend(16u32.to_le_bytes());
    data.extend([1, 0, 1, 0]);
    data.extend(hz.to_le_bytes());
    data.extend((hz * 2).to_le_bytes());
    data.extend([2, 0, 16, 0]);
    data.extend(b"data");
    data.extend((count * 2).to_le_bytes());
    for i in 0..count {
        let t = i as f32 / hz as f32;
        let amp = (t * 1600.).min(1.) * (-84. * t).exp();
        let sample =
            (5100. * amp * ((t * 690. + t * t * 9700.) * std::f32::consts::TAU).sin()) as i16;
        data.extend(sample.to_le_bytes())
    }
    data
}
pub fn click() -> bool {
    static PCM: OnceLock<Vec<u8>> = OnceLock::new();
    let bytes = PCM.get_or_init(wave);
    // WinMM retains this address for asynchronous playback.
    unsafe {
        PlaySoundW(
            bytes.as_ptr().cast(),
            std::ptr::null_mut(),
            SND_ASYNC | SND_MEMORY | SND_NODEFAULT,
        ) != 0
    }
}
fn usage() -> (Option<f64>, Option<f32>) {
    unsafe {
        let h = GetCurrentProcess();
        let mut mem = PROCESS_MEMORY_COUNTERS::default();
        let ram =
            (K32GetProcessMemoryInfo(h, &mut mem, size_of::<PROCESS_MEMORY_COUNTERS>() as u32)
                != 0)
                .then_some(mem.WorkingSetSize as f32 / 1048576.);
        let [mut a, mut b, mut k, mut u] = [FILETIME::default(); 4];
        let ticks = |f: FILETIME| ((f.dwHighDateTime as u64) << 32) + f.dwLowDateTime as u64;
        let cpu = (GetProcessTimes(h, &mut a, &mut b, &mut k, &mut u) != 0)
            .then_some((ticks(k) + ticks(u)) as f64 * 1e-7);
        (cpu, ram)
    }
}
pub struct Stats {
    then: Instant,
    last_cpu: Option<f64>,
    frames: u32,
    work: f32,
    cores: f64,
    pub fps: f32,
    pub cpu: Option<f32>,
    pub ram: Option<f32>,
    pub gpu: Option<f32>,
    pub frame: f32,
    pub history: Vec<[f32; 3]>,
}
impl Default for Stats {
    fn default() -> Self {
        Self {
            then: Instant::now(),
            last_cpu: usage().0,
            frames: 0,
            work: 0.,
            cores: std::thread::available_parallelism().map_or(1., |x| x.get() as f64),
            fps: 0.,
            cpu: None,
            ram: None,
            gpu: None,
            frame: 0.,
            history: Vec::new(),
        }
    }
}
impl Stats {
    pub fn sample(&mut self, start: Instant, gpu: Option<f32>) {
        self.frames += 1;
        self.work += start.elapsed().as_secs_f32() * 1000.;
        let dt = self.then.elapsed().as_secs_f64();
        if dt < 0.25 {
            return;
        }
        let (cpu, ram) = usage();
        self.cpu = cpu
            .zip(self.last_cpu)
            .map(|(a, b)| ((a - b) * 100. / (dt * self.cores)) as f32);
        self.ram = ram;
        self.last_cpu = cpu;
        self.gpu = gpu;
        self.fps = self.frames as f32 / dt as f32;
        self.frame = self.work / self.frames as f32;
        self.history
            .push([1000. / self.fps, self.frame, gpu.unwrap_or_default()]);
        if self.history.len() > 120 {
            self.history.remove(0);
        }
        self.then = Instant::now();
        self.frames = 0;
        self.work = 0.;
    }
}
