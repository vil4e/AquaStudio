mod api;
use api::Parameters;
const _: api::Apply = aqua_apply_v1;

/// # Safety
/// The host passes an exclusive pointer to a Parameters value for this call only.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aqua_apply_v1(ptr: *mut Parameters, size: usize) -> u32 {
    if ptr.is_null() || size != size_of::<Parameters>() {
        return 0;
    }
    let p = unsafe { &mut *ptr };
    p.hero = [242, 91, 177];
    p.water = [29, 215, 189];
    p.speed = 6.2;
    p.jump = 9.2;
    p.clouds = 0.38;
    p.bubbles = 1;
    1
}
