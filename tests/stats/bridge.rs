#[unsafe(no_mangle)]
pub extern "C" fn draw_at(position: u64, seed: u64) -> u32 {
    rattle_rng::noise32(position, seed)
}
