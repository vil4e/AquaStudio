#![cfg_attr(windows, windows_subsystem = "windows")]
mod designer;
mod editor;
mod home;
mod skin;
mod system;
mod titlebar;
mod tools;
use aqua::{renderer, scene};
use eframe::{egui::*, egui_wgpu::WgpuSetup};
use renderer::*;
use scene::{Game, Scene};
use std::{path::PathBuf, time::Instant};

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        if !std::env::args().any(|x| x == "--shot") {
            rfd::MessageDialog::new()
                .set_title("Aqua")
                .set_description(e.to_string())
                .set_level(rfd::MessageLevel::Error)
                .show();
        }
        std::process::exit(1);
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let arg = |flag: &str| {
        args.windows(2)
            .find(|a| a[0] == flag)
            .map(|a| PathBuf::from(&a[1]))
    };
    let embedded = Scene::embedded()?;
    let standalone = embedded.is_some();
    let path = if standalone { None } else { arg("--scene") };
    let scene = if let Some(s) = embedded {
        s
    } else if let Some(p) = &path {
        Scene::load(p)?
    } else {
        Scene::demo()
    };
    if !standalone {
        if let Some(p) = arg("--save") {
            scene.save(&p)?;
            return Ok(());
        }
        if let Some(p) = arg("--export") {
            scene.export(&p)?;
            return Ok(());
        }
    }
    let shot = arg("--shot");
    let game = (standalone || args.iter().any(|x| x == "--play")).then(|| Game::new(&scene));
    let mut home = home::Home::load(
        !standalone
            && path.is_none()
            && game.is_none()
            && !args.iter().any(|x| x == "--editor")
            && (shot.is_none() || args.iter().any(|s| s == "--launcher")),
    );
    if let Some(p) = &path {
        home.remember(p)
    }
    let title = if standalone {
        scene.name.clone()
    } else {
        "Aqua Studio".into()
    };
    let mut options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_decorations(standalone)
            .with_inner_size([1340., 828.])
            .with_min_inner_size([990., 708.]),
        ..Default::default()
    };
    if let WgpuSetup::CreateNew(cfg) = &mut options.wgpu_options.wgpu_setup {
        cfg.instance_descriptor.backends = wgpu::Backends::VULKAN;
        let base = cfg.device_descriptor.clone();
        cfg.device_descriptor = std::sync::Arc::new(move |a| {
            let mut desc = base(a);
            desc.required_features |= a.features() & wgpu::Features::TIMESTAMP_QUERY;
            desc
        });
    }
    eframe::run_native(
        &title,
        options,
        Box::new(move |cc| {
            let rs = cc.wgpu_render_state.as_ref().ok_or("Vulkan недоступен")?;
            let info = rs.adapter.get_info();
            eprintln!("Backend {:?} | {}", info.backend, info.name);
            if info.backend != wgpu::Backend::Vulkan {
                return Err("Требуется Vulkan".into());
            }
            skin::fonts(&cc.egui_ctx);
            let renderer = Renderer::new(rs);
            let mut ed = editor::Editor::default();
            ed.saved = Some(scene.clone());
            ed.device = info.name.to_string();
            Ok(Box::new(Studio {
                home,
                desk: tools::Desk::default(),
                ed,
                renderer,
                scene,
                game,
                standalone,
                path,
                shot,
                frames: 0,
                clock: Instant::now(),
                cam: Camera::default(),
            }))
        }),
    )?;
    Ok(())
}
struct Studio {
    home: home::Home,
    desk: tools::Desk,
    ed: editor::Editor,
    renderer: Renderer,
    scene: Scene,
    game: Option<Game>,
    standalone: bool,
    path: Option<PathBuf>,
    shot: Option<PathBuf>,
    frames: u32,
    clock: Instant,
    cam: Camera,
}
impl eframe::App for Studio {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint();
        let start = Instant::now();
        self.update(ui, frame);
        let clicked = ctx.input(|i| i.pointer.primary_clicked());
        let pressed = ctx.output(|o| {
            o.events
                .iter()
                .any(|e| matches!(e, output::OutputEvent::Clicked(_)))
                || o.cursor_icon == CursorIcon::PointingHand && clicked
        });
        if pressed && !self.home.muted && !system::click() {
            self.desk.rt.line("WinMM • устройство недоступно")
        }
        self.desk.stats.sample(start, self.renderer.gpu_ms());
        self.frames += 1;
        if self.frames >= 10
            && (!self.home.visible || self.clock.elapsed().as_secs_f32() > 1.95)
            && let Some(path) = self.shot.take()
        {
            let close = ctx.clone();
            ctx.request_screenshot(move |img| {
                let [w, h] = img.resolution();
                image::save_buffer(
                    path,
                    bytemuck::cast_slice(img.pixels()),
                    w as u32,
                    h as u32,
                    image::ColorType::Rgba8,
                )
                .expect("PNG");
                close.send_viewport_cmd(ViewportCommand::Close);
            })
        }
    }
}
