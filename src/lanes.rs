use std::arch::x86_64::*;

pub const LANES: usize = 8;

pub fn rounded(values: __m256) -> [u8; LANES] {
    // SAFETY: .cargo/config.toml builds for a processor with AVX2.
    unsafe {
        let words = _mm256_cvtps_epi32(values);
        let halves = _mm_packus_epi32(_mm256_castsi256_si128(words), _mm256_extracti128_si256(words, 1));
        _mm_cvtsi128_si64(_mm_packus_epi16(halves, halves)).to_le_bytes()
    }
}
