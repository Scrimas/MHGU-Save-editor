//! MHGU Definitive Edition's record store (its module/save.c, notes/save-store.md): in the
//! reserved block at sUserInfo `+0x3900` (file `0x533A`, 2808 bytes; the mod's split carries it
//! in its file, the editor's merged view has it in the slot). Header {"MH4S", u16 version 2,
//! u16 records, u32 FNV-1a check word, u32 migration level}, then 12-byte records {u16 key,
//! hunts, captures, smallest, largest, flags 0}. A key is a leased monster's em ID, or 0xf001..
//! for 80 bits in the five words (the armor Smithy's listed bits past GU's 576 records a
//! part, module/gear.c). Records keep their order; a key is looked up first match. A block
//! that is neither all zero nor a valid store is another tool's data: the mod never writes
//! it, nor does the editor. CONFIRMED in game (2026-12-22): the mod read the counts and the
//! Smithy bits written here and added its own hunt to them.

use crate::save::Save;

pub const AT: usize = 0x533A;
pub const LEN: usize = 2808;
const HDR: usize = 16;
const REC: usize = 12;
pub const MAX: usize = (LEN - HDR) / REC;
const MAGIC: u32 = 0x5334_484D;
const VERSION: u16 = 2;
/// Bits a key record holds.
pub const KEY_BITS: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Empty,
    Valid,
    Foreign,
}

fn fnv(mut h: u32, b: &[u8]) -> u32 {
    for &x in b {
        h = (h ^ x as u32).wrapping_mul(16_777_619);
    }
    h
}

fn check_word(s: &Save, o: usize) -> u32 {
    let n = (s.u16(o + 6) as usize).min(MAX);
    let mut h = fnv(2_166_136_261, s.get(o + 4, 4));
    if s.u16(o + 4) >= 2 {
        h = fnv(h, s.get(o + 12, 4));
    }
    fnv(h, s.get(o + HDR, n * REC))
}

pub fn state(s: &Save, base: usize) -> State {
    let o = base + AT;
    if s.u32(o) == 0 {
        return if s.get(o, LEN).iter().all(|&b| b == 0) { State::Empty } else { State::Foreign };
    }
    let v = s.u16(o + 4);
    let ok =
        s.u32(o) == MAGIC && (1..=VERSION).contains(&v) && (v != 1 || s.u32(o + 12) == 0) && s.u16(o + 6) as usize <= MAX && s.u32(o + 8) == check_word(s, o);
    if ok { State::Valid } else { State::Foreign }
}

/// The record of `key`: its offset in the save, on a valid store.
fn find(s: &Save, base: usize, key: u16) -> Option<usize> {
    if state(s, base) != State::Valid {
        return None;
    }
    let o = base + AT;
    (0..s.u16(o + 6) as usize).map(|k| o + HDR + REC * k).find(|&r| s.u16(r) == key)
}

/// The five words of `key`'s record (hunts, captures, smallest, largest, flags), if it has one.
pub fn get(s: &Save, base: usize, key: u16) -> Option<[u16; 5]> {
    find(s, base, key).map(|r| std::array::from_fn(|k| s.u16(r + 2 + 2 * k)))
}

fn seal(s: &mut Save, base: usize) {
    let o = base + AT;
    let c = check_word(s, o);
    s.set_u32(o + 8, c);
}

/// `key`'s record to write, made as the mod makes it (an empty store gets its header first);
/// None for another tool's data or a full store.
fn open(s: &mut Save, base: usize, key: u16) -> Option<usize> {
    let o = base + AT;
    if state(s, base) == State::Empty {
        s.set_u32(o, MAGIC);
        s.set_u16(o + 4, VERSION);
        seal(s, base);
    }
    if let Some(r) = find(s, base, key) {
        return Some(r);
    }
    let n = s.u16(o + 6) as usize;
    if state(s, base) != State::Valid || n >= MAX {
        return None;
    }
    s.set_u16(o + 6, n as u16 + 1);
    let r = o + HDR + REC * n;
    s.set_u16(r, key);
    Some(r)
}

/// `key`'s record takes `words`; false, nothing written, when the store can't take it.
pub fn set(s: &mut Save, base: usize, key: u16, words: [u16; 5]) -> bool {
    let Some(r) = open(s, base, key) else { return false };
    for (k, w) in words.into_iter().enumerate() {
        s.set_u16(r + 2 + 2 * k, w);
    }
    seal(s, base);
    true
}

/// Bit `b` (< 80) under `key` (module/save.c save_bits_get).
pub fn bit(s: &Save, base: usize, key: u16, b: usize) -> bool {
    get(s, base, key).is_some_and(|w| w[b / 16] >> (b % 16) & 1 == 1)
}

/// Sets bit `b` (< 80) under `key`; false when the store can't take it.
pub fn set_bit(s: &mut Save, base: usize, key: u16, b: usize) -> bool {
    assert!(b < KEY_BITS, "store bit {b}");
    let mut w = get(s, base, key).unwrap_or_default();
    w[b / 16] |= 1 << (b % 16);
    set(s, base, key, w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{SLOT1_BASE as B, blank};

    #[test]
    fn a_record_and_bits_in_a_sealed_store() {
        let mut s = blank();
        assert_eq!(state(&s, B), State::Empty);
        assert!(set(&mut s, B, 263, [3, 1, 0, 2150, 0]));
        assert!(set_bit(&mut s, B, 0xF001, 17));
        assert_eq!(state(&s, B), State::Valid);
        assert_eq!(&s.get(B + AT, 8)[..8], &[b'M', b'H', b'4', b'S', 2, 0, 2, 0]);
        assert_eq!(get(&s, B, 263), Some([3, 1, 0, 2150, 0]));
        assert!(bit(&s, B, 0xF001, 17) && !bit(&s, B, 0xF001, 16));
        assert_eq!(s.u16(B + AT + HDR + REC + 4), 2, "bit 17 = word 1 bit 1");
        // the check word covers the records: a changed byte makes the block another tool's
        s.set_u8(B + AT + HDR + 2, 4);
        assert_eq!(state(&s, B), State::Foreign);
        assert!(!set(&mut s, B, 263, [0; 5]), "never written then");
    }
}
