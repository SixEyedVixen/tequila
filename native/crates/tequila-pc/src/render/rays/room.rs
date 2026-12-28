//! From Nerr 7.1 (5bf70b4, GPL-3.0-or-later).
//! Room for ray-tracing structures below Ultra (`LARP_RT_ROOM`, from Fidelity-Hustler `c87610f7`).
//!
//! Levels 1 and 2 get 384 new entries per frame and 500 MiB from the engine, where Ultra (level 3)
//! gets 1,024 and 700 MiB. In busy streets at high resolutions, what comes last gets no entry and
//! its shadow arrives late or flickers. On cards with >= 9 GiB VRAM, levels 1 and 2 receive Ultra's
//! pool budget while preserving their own [`WAY`] byte (so detailed-model policy is unchanged).
//! `LARP_RT_ROOM=0` keeps engine defaults; `LARP_RT_ROOM=1` forces Ultra room on every card.
use std::sync::atomic::{AtomicUsize, Ordering};

const SETUP: usize = 0x0325_E740;
const CALL: usize = 0x00BF_B0D8;
const CALL_BYTES: [u8; 5] = [0xE8, 0x63, 0x36, 0x66, 0x02];
/// A byte `SETUP` writes for level 3 alone: whether an object may use its detailed model for rays.
const WAY: usize = 0x0840_D8E2;
static IMAGE: AtomicUsize = AtomicUsize::new(0);

/// Whether `level` gets Ultra's room on a card with `card` bytes of VRAM.
fn roomy(level: u32, card: u64, asked: Option<&str>) -> bool {
    matches!(level, 1 | 2)
        && match asked.map(str::trim) {
            Some(v) if !crate::render::dlss_inputs::unless_off(Some(v)) => false,
            Some("1") => true,
            _ => card >= 9 << 30,
        }
}

/// Calls `original(level)`, then if `roomy` applies level 3's pool budget while keeping `level`'s `WAY`.
///
/// # Safety
/// `way` must point to the engine's `WAY` byte.
unsafe fn sized(level: u32, roomy: bool, way: *mut u8, original: impl Fn(u32)) {
    original(level);
    if roomy {
        // SAFETY: by contract.
        let own = unsafe { way.read() };
        original(3);
        // SAFETY: by contract.
        unsafe { way.write(own) };
    }
}

unsafe extern "system" fn setup(level: u32) {
    let base = IMAGE.load(Ordering::Acquire);
    // SAFETY: the engine function whose call site we replaced.
    let original: unsafe extern "system" fn(u32) = unsafe { std::mem::transmute(base + SETUP) };
    let is_roomy = roomy(level, crate::render::card_memory(), std::env::var("LARP_RT_ROOM").ok().as_deref());
    // SAFETY: `base + WAY` is verified retail build address.
    unsafe { sized(level, is_roomy, (base + WAY) as *mut u8, |lvl| original(lvl)) };
    if is_roomy {
        tracing::info!("the engine: BVH level {level} received Ultra's pool budget (1024 new/frame, 700 MiB)");
    }
}

/// Replaces the single call to `SETUP` at `CALL` so levels 1 and 2 get Ultra's room on 9 GiB+ GPUs.
///
/// # Safety
/// The retail image is mapped at `base` and has not started yet.
pub(in crate::render) unsafe fn install(base: usize) -> Result<(), String> {
    let at = base + CALL;
    // SAFETY: retail image mapped at `base`, single-threaded before game start.
    let actual: [u8; 5] = unsafe { (at as *const [u8; 5]).read_unaligned() };
    if actual != CALL_BYTES {
        return Err(format!("RT room: unexpected call bytes at +{CALL:#x}: {actual:02x?}"));
    }
    IMAGE.store(base, Ordering::Release);
    // SAFETY: verified call bytes and unstarted image; `call_site` handles >2 GiB trampolines.
    unsafe { larp_loader::call_site(at, &CALL_BYTES, setup as *const () as usize) }
        .map_err(|e| format!("RT room: hook at +{CALL:#x}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_below_ultra_get_ultra_room_without_changing_way() {
        const GIB: u64 = 1 << 30;
        assert_eq!([0, 1, 2, 3, 4].map(|l| roomy(l, 16 * GIB, None)), [false, true, true, false, false]);
        assert_eq!([None, Some("0"), Some(" 1 ")].map(|a| roomy(2, 8 * GIB, a)), [false, false, true]);
        assert!(!roomy(2, 24 * GIB, Some("0")));
        assert_eq!(
            CALL + 5 + u32::from_le_bytes(CALL_BYTES[1..].try_into().unwrap()) as usize,
            SETUP
        );
        for (level, is_roomy, want_size, want_way) in [(2, false, 500, 0u8), (2, true, 700, 0), (3, false, 700, 1)] {
            let (size, mut way) = (std::cell::Cell::new(0), 9u8);
            let ptr = &raw mut way;
            // SAFETY: local byte pointer.
            unsafe {
                sized(level, is_roomy, ptr, |l| {
                    size.set(if l == 3 { 700 } else { 500 });
                    ptr.write(u8::from(l == 3));
                });
            }
            assert_eq!((size.get(), way), (want_size, want_way));
        }
    }
}
