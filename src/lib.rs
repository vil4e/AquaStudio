//! Aqua. Редактируемые сцены, игровая симуляция и 3D-рендер для egui-wgpu.
//! Перед запуском симуляции проверьте Scene::validate и создайте Game::new.
//! При изменении состава сцены создайте новый экземпляр Game.
mod gpu_time;
pub mod logic;
mod models;
pub mod renderer;
pub mod scene;
