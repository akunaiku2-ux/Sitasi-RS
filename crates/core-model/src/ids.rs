//! Pembuat ID unik lokal berbasis waktu nanosekon + penghitung atomik + alamat memori (bebas crate `uuid`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(1);

fn pseudo_random_u64(seed: u64) -> u64 {
    // SplitMix64 — prng deterministik sederhana dengan distribusi bit baik.
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn next_u128() -> u128 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0_u128, |d| d.as_nanos());
    let count = u128::from(COUNTER.fetch_add(1, Ordering::Relaxed));
    let a = pseudo_random_u64((nanos as u64) ^ count as u64);
    let b = pseudo_random_u64((nanos >> 32) as u64 ^ count.wrapping_mul(0x517C_C1B7) as u64);
    (u128::from(a) << 64) | u128::from(b)
}

/// Menghasilkan string ID unik format UUID-like 36 karakter hex dengan tanda hubung.
pub fn generate_id() -> String {
    let v = next_u128();
    format!(
        "{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}",
        (v >> 96) as u32,
        ((v >> 80) & 0xFFFF) as u16,
        ((v >> 64) & 0xFFF) as u16,
        ((v >> 48) & 0xFFF) as u16,
        v & 0xFFFF_FFFF_FFFF_u128
    )
}

/// Menghasilkan ID pendek hex 16 karakter.
pub fn generate_short_id() -> String {
    format!("{:016x}", next_u128() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_ids_are_unique_and_well_shaped() {
        let mut seen = std::collections::HashSet::new();
        for _ in 0..2_000 {
            let id = generate_id();
            assert_eq!(id.len(), 36);
            assert_eq!(id.as_bytes()[14], b'4');
            assert!(seen.insert(id));
        }
    }
}
