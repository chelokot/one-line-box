pub const LANES: usize = 8;

/// One bit for each value above zero.
pub fn above_zero(values: [f32; LANES]) -> u8 {
    let bytes = values.map(|value| u8::from(value > 0.0));
    (u64::from_le_bytes(bytes).wrapping_mul(0x0102_0408_1020_4080) >> 56) as u8
}

#[cfg(target_arch = "x86_64")]
pub fn rounded(values: std::arch::x86_64::__m256) -> [u8; LANES] {
    use std::arch::x86_64::*;
    // SAFETY: .cargo/config.toml builds for a processor with AVX2.
    unsafe {
        let words = _mm256_cvtps_epi32(values);
        let halves = _mm_packus_epi32(_mm256_castsi256_si128(words), _mm256_extracti128_si256(words, 1));
        _mm_cvtsi128_si64(_mm_packus_epi16(halves, halves)).to_le_bytes()
    }
}

#[cfg(target_arch = "x86_64")]
pub fn levels_of(values: [f32; LANES]) -> [u8; LANES] {
    // SAFETY: eight floats have the size of one register.
    rounded(unsafe { std::mem::transmute::<[f32; LANES], std::arch::x86_64::__m256>(values) })
}

#[cfg(not(target_arch = "x86_64"))]
pub fn levels_of(values: [f32; LANES]) -> [u8; LANES] {
    values.map(|value| value.round_ties_even() as u8)
}
