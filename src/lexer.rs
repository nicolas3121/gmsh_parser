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
    static TABLES: TransitionTables = make_transition_tables();
    const CHUNK_SIZE: u32 = 32;
    let mut iter = window.chunks_exact(CHUNK_SIZE as usize);
    let mut prev_ws = 1;
    let mut transition_count = 0;
    for (i, chunk) in (&mut iter).enumerate() {
        let chunk_vec = u8x32::from_slice(chunk);
        let ws_mask = find_whitespace_mask(chunk_vec);
        let prev_shifted = (ws_mask << 1) | prev_ws;
        let transitions = ws_mask ^ prev_shifted;
        prev_ws = ws_mask >> 31;

        let chunk_base = (i as u32) * CHUNK_SIZE;

        for (byte_idx, byte_mask) in transitions.to_le_bytes().into_iter().enumerate() {
            let raw_offsets = TABLES.offsets[byte_mask as usize];
            let offsets: u32x8 = u8x8::from_array(raw_offsets).cast();
            let base_vec = u32x8::splat(chunk_base + (byte_idx as u32) * 8);
            let final_offsets = offsets + base_vec;

            final_offsets.copy_to_slice(&mut out_edges[transition_count..transition_count + 8]);
            transition_count += TABLES.counts[byte_mask as usize] as usize;
        }
    }

    let mut rem_idx = (window.len() / 32) * 32;
    let mut was_ws = prev_ws != 0;
    for &b in iter.remainder() {
        let is_ws = matches!(b, b' ' | b'\n' | b'\r' | b'\t');
        if is_ws != was_ws {
            out_edges[transition_count] = rem_idx as u32;
            transition_count += 1;
        }
        was_ws = is_ws;
        rem_idx += 1;
    }

    if !was_ws {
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
