use rattle_rng::SplitMix;
use std::sync::OnceLock;

// TestU01 creates one generator per process. Seed once, outside the callback.
static STREAM: OnceLock<SplitMix> = OnceLock::new();

#[unsafe(no_mangle)]
pub extern "C" fn init_stream(seed: u64, split: i32) {
    let key = if split != 0 {
        SplitMix::new(seed)
    } else {
        SplitMix::root(seed)
    };
    assert!(STREAM.set(key).is_ok());
}

#[unsafe(no_mangle)]
pub extern "C" fn draw_at(position: u64) -> u32 {
    STREAM.get().unwrap().noise32(position)
}
