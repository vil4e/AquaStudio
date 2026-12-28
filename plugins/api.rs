// Aqua plugin ABI v1. Copy of the scene settings, never a borrowed engine object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parameters {
    pub speed: f32,
    pub jump: f32,
    pub clouds: f32,
    pub water: [u8; 3],
    pub bubbles: u8,
    pub grass: u8,
    pub hero: [u8; 3],
}
pub type Apply = unsafe extern "C" fn(*mut Parameters, usize) -> u32;
