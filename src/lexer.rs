use std::simd::prelude::*;

#[inline(always)]
fn find_whitespace_mask(chunk: u8x32) -> u32 {
    let sp = chunk.simd_eq(Simd::splat(b' '));
    let nl = chunk.simd_eq(Simd::splat(b'\n'));
    let cr = chunk.simd_eq(Simd::splat(b'\r'));
    let tb = chunk.simd_eq(Simd::splat(b'\t'));
    (sp | nl | cr | tb).to_bitmask() as u32 // only lower 32 bits filled
}

struct TransitionTables {
    offsets: [[u8; 8]; 256],
    counts: [u8; 256],
}

const fn make_transition_tables() -> TransitionTables {
    let mut offsets = [[0u8; 8]; 256];
    let mut counts = [0u8; 256];
    let mut i: usize = 0;

    while i < 256 {
        let mut j = i as u8;
        let mut k: u8 = 0;
        while j != 0 {
            offsets[i][k as usize] = j.trailing_zeros() as u8;
            k += 1;
            j &= j - 1;
        }
        counts[i] = k;
        i += 1;
    }

    TransitionTables { offsets, counts }
}

pub struct LexResult {
    /// Number of complete edge indices written (`num_complete_tokens * 2`).
    pub edge_count: usize,
    /// Byte offset where the next window should begin (`window.len()` if all tokens closed,
    /// or the start of the cut-off token if the window ended mid-token).
    pub bytes_consumed: usize,
}

pub fn scan_token_edges(window: &[u8], out_edges: &mut [u32], is_eof: bool) -> LexResult {
    assert!(out_edges.len() >= window.len() + 8);
    static TABLES: TransitionTables = make_transition_tables();

    const CHUNK_SIZE: usize = 32;
    let mut transition_count = 0;

    let (prefix, middle, suffix) = window.as_simd::<CHUNK_SIZE>();

    let mut prev_ws = true;
    for (idx, &b) in prefix.iter().enumerate() {
        let is_ws = matches!(b, b' ' | b'\n' | b'\r' | b'\t');
        if is_ws != prev_ws {
            out_edges[transition_count] = idx as u32;
            transition_count += 1;
        }
        prev_ws = is_ws;
    }

    let mut prev_ws = prev_ws as u32;

    let prefix_len = prefix.len() as u32;

    for (i, &chunk) in middle.iter().enumerate() {
        let ws_mask = find_whitespace_mask(chunk);
        let prev_shifted = (ws_mask << 1) | prev_ws;
        let mut transitions = ws_mask ^ prev_shifted;
        prev_ws = ws_mask >> 31;

        let chunk_base = prefix_len + (i as u32) * CHUNK_SIZE as u32;

        while transitions != 0 {
            out_edges[transition_count] = chunk_base + transitions.trailing_zeros();
            transition_count += 1;
            transitions &= transitions - 1;
        }

        // let mut base_vec = u32x8::splat(chunk_base);
        // let base_vec_increment = u32x8::splat(8);
        // for byte_mask in transitions.to_le_bytes().into_iter() {
        //     let raw_offsets = TABLES.offsets[byte_mask as usize];
        //     let offsets: u32x8 = u8x8::from_array(raw_offsets).cast();
        //     let final_offsets = offsets + base_vec;
        //
        //     final_offsets.copy_to_slice(&mut out_edges[transition_count..transition_count + 8]);
        //     transition_count += TABLES.counts[byte_mask as usize] as usize;
        //     base_vec += base_vec_increment;
        // }
    }

    let mut rem_idx = window.len() - suffix.len();
    let mut prev_ws = prev_ws != 0;
    for &b in suffix {
        let is_ws = matches!(b, b' ' | b'\n' | b'\r' | b'\t');
        if is_ws != prev_ws {
            out_edges[transition_count] = rem_idx as u32;
            transition_count += 1;
        }
        prev_ws = is_ws;
        rem_idx += 1;
    }

    if !prev_ws {
        if is_eof {
            // true end of file with no trailing newline
            out_edges[transition_count] = window.len() as u32;
            transition_count += 1;
            LexResult {
                edge_count: transition_count,
                bytes_consumed: window.len(),
            }
        } else {
            // window ended mid-token
            transition_count -= 1;
            let unclosed_start = out_edges[transition_count] as usize;
            LexResult {
                edge_count: transition_count,
                bytes_consumed: unclosed_start,
            }
        }
    } else {
        LexResult {
            edge_count: transition_count,
            bytes_consumed: window.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_regularly_spaced_tokens() {
        // 128 repetitions * 8 bytes = 1024 bytes -> 32 full u8x32 SIMD iterations
        const NUM_TOKENS: usize = 128;
        const PATTERN: &[u8; 8] = b"1234567 ";

        let mut buf = Vec::with_capacity(NUM_TOKENS * PATTERN.len());
        for _ in 0..NUM_TOKENS {
            buf.extend_from_slice(PATTERN);
        }

        // `out_edges` needs worst-case `window.len() + 8` because each byte_mask
        // unconditionally writes 8 u32s before advancing `transition_count`
        let mut out_edges = vec![0u32; buf.len() + 8];
        let res = scan_token_edges(&buf, &mut out_edges, true);

        assert_eq!(res.bytes_consumed, buf.len());
        assert_eq!(res.edge_count, NUM_TOKENS * 2);

        // Each token produces a [start, end] pair in `out_edges`
        let edges = &out_edges[..res.edge_count];
        for (i, pair) in edges.chunks_exact(2).enumerate() {
            let expected_start = (i * 8) as u32;
            let expected_end = expected_start + 7;
            assert_eq!(pair[0], expected_start, "wrong start at token {i}");
            assert_eq!(pair[1], expected_end, "wrong end at token {i}");
            assert_eq!(&buf[pair[0] as usize..pair[1] as usize], b"1234567");
        }
    }

    #[test]
    fn test_simd_cross_chunk_boundaries_and_remainder() {
        // 100 repetitions * 10 bytes = 1000 bytes:
        // - 31 full u8x32 chunks (992 bytes) + 8 remainder bytes
        // - 10-byte stride is not a divisor of 32, so tokens straddle u8x32 boundaries
        const NUM_TOKENS: usize = 100;
        let mut buf = Vec::with_capacity(NUM_TOKENS * 10);
        for _ in 0..NUM_TOKENS {
            buf.extend_from_slice(b"  987654\r\n");
        }

        // Slice off 1 byte (999 bytes total) to exercise unaligned start + 7-byte remainder
        let slice = &buf[1..];
        let mut out_edges = vec![0u32; slice.len() + 8];
        let res = scan_token_edges(slice, &mut out_edges, true);

        assert_eq!(res.bytes_consumed, slice.len());
        assert_eq!(res.edge_count, NUM_TOKENS * 2);

        let edges = &out_edges[..res.edge_count];
        for (i, pair) in edges.chunks_exact(2).enumerate() {
            let expected_start = (i * 10 + 1) as u32;
            let expected_end = expected_start + 6;
            assert_eq!(pair[0], expected_start, "wrong start at token {i}");
            assert_eq!(pair[1], expected_end, "wrong end at token {i}");
            assert_eq!(&slice[pair[0] as usize..pair[1] as usize], b"987654");
        }
    }

    #[test]
    fn test_window_mid_token_split_vs_eof() {
        // 64 repetitions * 8 bytes = 512 bytes, then append 4 bytes of an unclosed token ("9999")
        let mut buf = Vec::with_capacity(516);
        for _ in 0..64 {
            buf.extend_from_slice(b"1234567 ");
        }
        buf.extend_from_slice(b"9999");

        let mut out_edges = vec![0u32; buf.len() + 8];

        // Case 1: `is_eof = false` -> should back up `bytes_consumed` to start of "9999" (512)
        // and NOT emit the unclosed token
        let res_window = scan_token_edges(&buf, &mut out_edges, false);
        assert_eq!(res_window.edge_count, 64 * 2);
        assert_eq!(res_window.bytes_consumed, 512);

        // Case 2: `is_eof = true` -> should close "9999" at `buf.len()` (516) and include it
        let res_eof = scan_token_edges(&buf, &mut out_edges, true);
        assert_eq!(res_eof.edge_count, 65 * 2);
        assert_eq!(res_eof.bytes_consumed, 516);
        assert_eq!(
            &buf[out_edges[128] as usize..out_edges[129] as usize],
            b"9999"
        );
    }
}
