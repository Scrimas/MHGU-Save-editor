// Copied from MHGU-Definitive-Edition installer/core/src/modsave.rs (commit b125b0f, release 6.2.0): the game's
// module, that installer and this editor have to split and merge the same way, so this file is never edited here:
// copy it again when it changes there (lib.rs keeps rustfmt off it: that repo formats at 120 columns).
//! The mod's own save files (core 3.0.0, notes/mod-save-format.md): the split of one character's slot into GU's
//! vanilla bytes and the file `mhgu_de_<slot>.bin`, and the merge back. The third implementation, byte for byte the
//! same as tools/modsave.py (the reference) and module/modsave.c (the game): tools/test_modsave.py runs all three on
//! the same slots and compares the files and the slots. Every function works on one slot's bytes (`SLOT_SIZE`, the
//! character's base in GU's file at 0x24 + the slot pointer, MHGU_Editor docs/11-save-map.md).

pub const SLOT_SIZE: usize = 0x11F8C4;
/// each file's fixed size, the budget: created at that size, only the bytes in use matter
pub const FILE_SIZE: usize = 0x8000;
pub const HEADER: usize = 32;
/// the reserved block (sUserInfo +0x3684) in the slot; the link record at its start
pub const RESERVED: usize = 0x50BE;
pub const LINK_N: usize = 16;
/// link states: the file holds the rest / the last save could not write the file (GU's slot holds everything)
pub const SPLIT: u8 = 1;
pub const FULL: u8 = 2;
/// Full, and the file of the link's generation holds the item box's slots 2300.. as packed: only those come from
/// it (module/savefile.c go_full).
pub const FULL_EXT: u8 = 3;
/// The item box's slots 2300..4599 (notes/item-box.md): GU's slot never holds them, the extension record does.
pub const EXT_N: usize = 2300;
/// Their bytes in sItemBox's layout: `EXT_N` x {u16 item ID, u16 count}.
pub const EXT_BYTES: usize = 4 * EXT_N;
/// A file with the extension record: its check word inverted (the releases before it refuse it).
const VERSION_EXT: u32 = 2;

const BOX: usize = 0x278;
const BOX_N: usize = 2300;
const POUCH: usize = 0x27BF;
const POUCH_N: usize = 32;
const LOADOUTS: usize = 0x17CF;
const LOADOUT_N: usize = 24;
const LOADOUT_SZ: usize = 170;
const LOADOUT_ITEMS: usize = 42;
const OBTAINED: usize = 0x22497;
const EQBOX: usize = 0x62EE;
const EQBOX_N: usize = 2000;
const ENTRY: usize = 36;
const WORN: usize = 0x23B39;
const MYSETS: usize = 0x208C8;
const MYSET_N: usize = 40;
const MYSET: usize = 0x88;
const WORN_CACHE: usize = 0x10C;
const CARD_GEAR: usize = 0xC7211;
const CARD_HISTORY: usize = 0xC7AD5;
const HISTORY_N: usize = 10;
const HISTORY: usize = 160;
const MELDING: usize = 0x227A7;
const MELDING_N: usize = 10;
const MELDING_SZ: usize = 420;
const RESERVED_N: usize = 3444;
const OT_BOX: usize = 0x17C2E; // the Palico box: 36-B entries, type 22 weapon, 23 head, 24 body
const OT_BOX_N: usize = 1000;
const OT_SETS: usize = 0x21E0E; // Palico sets: +0x2A 3 x u16 Palico box index
const OT_SET_N: usize = 24;
const OT_SET: usize = 68;
const OT_RECS: usize = 0x23BB6; // the Palicoes: +0x100 7 x u16 Palico box index (0xFFFF: the part's empty piece)
const OT_REC_N: usize = 84;
const OT_REC: usize = 324;
const CARD_OT: usize = 0xC7455; // the own card's Palicoes: 3 x 580 B, 7 x 44-B entries each
const OT_SMITHY: usize = 0x4447; // the Palico Smithy: weapon, head, body x {listed 68 B, NEW 68 B}
const QUEST_MAP_BITS: u32 = 0x800;
const NONE: u32 = 0xFFFF;

// GU v1.4's own table counts: what is past them is the mod's
const ITEM_FIRST_ADDED: u32 = 2977;
const DECO_LO: u32 = 2889;
const DECO_HI: u32 = 2899;
const ARMOR: u32 = 1287;
const OT_WEAPON: u32 = 509;
const OT_ARMOR: u32 = 527;
const OT_WEAPON_CREATE: u32 = 508;
const OT_ARMOR_CREATE: u32 = 526;
const DECO_CREATE: u32 = 275;
const STARTER_CLASS: u32 = 1;
const STARTER_ID: u32 = 1;
const WEAPONS: [u32; 15] = [137, 129, 132, 127, 109, 0, 110, 127, 110, 115, 108, 126, 112, 83, 81];
// MHXX's collaboration content (shared/mhxx/events): IDs of GU's own tables, below its counts, that GU left without a
// name or a model and never gives out. (first, last), weapons (class, ID)
const CUT_ITEMS: &[(u32, u32)] = &[(2905, 2906), (2921, 2925), (2956, 2956), (2958, 2958), (2964, 2964), (2968, 2971)];
const CUT_ARMOR: &[(u32, u32)] = &[(670, 681), (712, 717), (1257, 1270)];
const CUT_WEAPONS: &[(u32, u32)] = &[(1, 100), (7, 100), (7, 126), (8, 109), (11, 99), (12, 88), (14, 59)];
const CUT_OT_WEAPON: &[(u32, u32)] =
    &[(251, 252), (264, 268), (280, 280), (494, 494), (496, 496), (500, 500), (504, 504), (508, 508)];
const CUT_OT_ARMOR: &[(u32, u32)] =
    &[(246, 246), (248, 248), (262, 266), (281, 281), (504, 504), (507, 507), (512, 512), (518, 518), (526, 526)];
/// its bits in the maps below GU's counts: (offset, first, end), tools/modsave.py CUT_BITS
#[rustfmt::skip]
const CUT_BITS: &[(usize, u32, u32)] = &[
    (0x22497, 2905, 2907), (0x22497, 2921, 2926), (0x22497, 2956, 2957), (0x22497, 2958, 2959),
    (0x22497, 2964, 2965), (0x22497, 2968, 2972), (0x3907, 2140, 2150), (0x3907, 2180, 2182),
    (0x3907, 2184, 2186), (0x3907, 2188, 2190), (0x3907, 2192, 2202), (0x3907, 2232, 2234),
    (0x3907, 2240, 2244), (0x3B47, 2076, 2086), (0x3B47, 2120, 2122), (0x3B47, 2124, 2126),
    (0x3B47, 2128, 2130), (0x3B47, 2132, 2142), (0x3B47, 2188, 2190), (0x3B47, 2196, 2200),
    (0x3D87, 2052, 2062), (0x3D87, 2084, 2086), (0x3D87, 2088, 2090), (0x3D87, 2092, 2094),
    (0x3D87, 2096, 2106), (0x3D87, 2132, 2134), (0x3D87, 2140, 2144), (0x3FC7, 1992, 2000),
    (0x3FC7, 2024, 2026), (0x3FC7, 2028, 2030), (0x3FC7, 2032, 2034), (0x3FC7, 2036, 2044),
    (0x3FC7, 2056, 2060), (0x4207, 2080, 2090), (0x4207, 2120, 2122), (0x4207, 2124, 2126),
    (0x4207, 2128, 2130), (0x4207, 2132, 2142), (0x4207, 2172, 2174), (0x4207, 2180, 2184),
    (0x36D7, 42, 43), (0x37C7, 27, 28), (0x37C7, 40, 41), (0x37EF, 42, 43), (0x3867, 46, 47),
    (0x388F, 30, 31), (0x38DF, 34, 35), (0x4447, 461, 464), (0x4447, 476, 481), (0x4447, 492, 493),
    (0x4447, 495, 496), (0x4447, 499, 500), (0x4447, 503, 504), (0x4447, 507, 508),
    (0x44CF, 464, 465), (0x44CF, 466, 467), (0x44CF, 468, 469), (0x44CF, 483, 488),
    (0x44CF, 502, 503), (0x44CF, 506, 507), (0x44CF, 511, 512), (0x44CF, 517, 518),
    (0x44CF, 525, 526), (0x4557, 464, 465), (0x4557, 466, 467), (0x4557, 468, 469),
    (0x4557, 483, 488), (0x4557, 502, 503), (0x4557, 506, 507), (0x4557, 511, 512),
    (0x4557, 517, 518), (0x4557, 525, 526),
];
const ARMOR_CREATE: [u32; 5] = [563, 554, 538, 517, 548];
const WEAPON_CREATE: [u32; 15] = [95, 82, 84, 86, 84, 0, 98, 82, 81, 80, 90, 86, 75, 66, 63];
const WEAPON_CLASS: [usize; 2] = [0x240, 0x23B47];
const QUEST_MAPS: [usize; 3] = [0x2C77, 0x2D77, 0x2E77];
const REGISTER: [(usize, usize); 2] = [(0x11D05A, 2), (0x11D05E, 4)];
const TALLIES: [(usize, usize); 3] = [(0x5EA6, 2), (0x5FB8, 2), (0x60CA, 4)];
const LINK_MAGIC: &[u8; 4] = b"MHDL";
const BASIS: u32 = 0x811C_9DC5;

const K_ITEM: u8 = 1;
const K_GEAR: u8 = 2;
const K_BYTES: u8 = 3;
const K_REGION: u8 = 4;
const K_BITS: u8 = 5;
const K_QUESTS: u8 = 6;
const K_ASIDE: u8 = 7;
const K_EXT: u8 = 8;
const K_OTGEAR: u8 = 9;

/// A quest list index that is the mod's, and its quest (the manifest's `save_format.quests`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quest {
    pub index: u32,
    pub id: u32,
}

/// The link record of a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub id: u32,
    pub generation: u32,
    pub state: u8,
}

/// A file's header fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub used: usize,
    pub link: u32,
    pub generation: u32,
    pub slot_hash: u32,
}

/// What a merge did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// the slot's hash matched the file's: unchanged since the split
    pub exact: bool,
    /// records put back, put back elsewhere, left as GU's slot has them, without a place (kept for the next file)
    pub placed: u32,
    pub moved: u32,
    pub kept: u32,
    pub aside: u32,
    /// where each piece of the file's hunter box is now (`NONE`: not put back), for `eq_merge` (empty after it)
    pub gear_moved: Vec<u32>,
}

// ------------------------------------------------------------------------------------------ helpers

pub fn fnv(p: &[u8], mut h: u32) -> u32 {
    for &x in p {
        h = (h ^ x as u32).wrapping_mul(0x0100_0193);
    }
    h
}

fn rd16(b: &[u8], o: usize) -> u32 {
    b[o] as u32 | (b[o + 1] as u32) << 8
}
fn rd32(b: &[u8], o: usize) -> u32 {
    rd16(b, o) | rd16(b, o + 2) << 16
}
fn wr16(b: &mut [u8], o: usize, v: u32) {
    b[o] = v as u8;
    b[o + 1] = (v >> 8) as u8;
}
fn wr32(b: &mut [u8], o: usize, v: u32) {
    wr16(b, o, v);
    wr16(b, o + 2, v >> 16);
}
fn any(b: &[u8]) -> bool {
    b.iter().any(|&x| x != 0)
}
fn getbit(s: &[u8], o: usize, b: u32) -> bool {
    s[o + (b >> 3) as usize] >> (b & 7) & 1 != 0
}
fn setbit(s: &mut [u8], o: usize, b: u32, v: bool) {
    let p = &mut s[o + (b >> 3) as usize];
    let m = 1u8 << (b & 7);
    *p = if v { *p | m } else { *p & !m };
}
fn getbits(s: &[u8], o: usize, b: u32, n: u32) -> u32 {
    (0..n).fold(0, |v, i| v | (getbit(s, o, b + i) as u32) << i)
}
fn setbits(s: &mut [u8], o: usize, b: u32, n: u32, v: u32) {
    for i in 0..n {
        setbit(s, o, b + i, v >> i & 1 != 0);
    }
}

fn within(i: u32, r: &[(u32, u32)]) -> bool {
    r.iter().any(|&(a, b)| (a..=b).contains(&i))
}

fn item_added(i: u32) -> bool {
    i >= ITEM_FIRST_ADDED || (DECO_LO..=DECO_HI).contains(&i) || within(i, CUT_ITEMS)
}

fn armor_added(i: u32) -> bool {
    i >= ARMOR || within(i, CUT_ARMOR)
}

/// entry kind: 0 empty, 1 armor (part), 2 talisman, 3 weapon (class), 4 other, 5 Palico (0 weapon, 1 head, 2 body)
fn kind_of(e: &[u8]) -> (u32, u32) {
    let t = rd16(e, 0) & 0x1F;
    match t {
        0 => (0, 0),
        1..=5 => (1, t),
        6 => (2, 0),
        7..=21 => (3, t - 7),
        22..=24 => (5, t - 22),
        _ => (4, t),
    }
}

fn entry_added(e: &[u8]) -> bool {
    let (k, c) = kind_of(e);
    let i = rd16(e, 2);
    match (k, c) {
        (1, _) => armor_added(i),
        (3, _) => i >= WEAPONS[c as usize] || CUT_WEAPONS.contains(&(c, i)),
        (5, 0) => i >= OT_WEAPON || within(i, CUT_OT_WEAPON),
        (5, _) => i >= OT_ARMOR || within(i, CUT_OT_ARMOR),
        _ => false,
    }
}

/// 3 x u16: the vanilla ones kept packed from the first
fn jewels_clean(j: &mut [u8]) {
    let d: Vec<u32> = (0..3).map(|x| rd16(j, 2 * x)).filter(|&v| v != 0 && !item_added(v)).collect();
    for x in 0..3 {
        wr16(j, 2 * x, d.get(x).copied().unwrap_or(0));
    }
}

fn entry_clean(e: &[u8]) -> [u8; ENTRY] {
    let mut out = [0u8; ENTRY];
    out.copy_from_slice(&e[..ENTRY]);
    jewels_clean(&mut out[6..12]);
    if kind_of(&out).0 == 1 && armor_added(rd16(&out, 4)) {
        wr16(&mut out, 4, 0);
        let v = rd16(&out, 0) & !(0x1F << 10);
        wr16(&mut out, 0, v);
    }
    out
}

fn starter_entry() -> [u8; ENTRY] {
    let mut e = [0u8; ENTRY];
    wr16(&mut e, 0, 7 + STARTER_CLASS);
    wr16(&mut e, 2, STARTER_ID);
    e
}

const GU_RANGES: usize = 1 + 10 + 45 + 8 + 6;
const BIT_RANGES: usize = GU_RANGES + CUT_BITS.len();

/// the bit maps keyed by an added ID: (offset, first added bit, end), the order of tools/modsave.py bit_ranges()
fn bit_range(k: usize) -> (usize, u32, u32) {
    if k >= GU_RANGES {
        return CUT_BITS[k - GU_RANGES];
    }
    if k == 0 {
        return (OBTAINED, ITEM_FIRST_ADDED, 3008);
    }
    let k = k - 1;
    if k < 10 {
        let p = k / 2;
        let listed = 4 * ARMOR_CREATE[p];
        let first = if k & 1 == 1 { listed.max(ARMOR) } else { listed };
        return (0x3907 + 576 * p + if k & 1 == 1 { 288 } else { 0 }, first, 288 * 8);
    }
    let k = k - 10;
    if k < 45 {
        let (t, w) = (k / 3, k % 3);
        return match w {
            0 => (0x36AF + 40 * t, WEAPON_CREATE[t], 160),
            1 => (0x36AF + 40 * t + 20, WEAPONS[t].max(WEAPON_CREATE[t]), 160),
            _ => (0x45DF + 128 * t, WEAPONS[t], 1024),
        };
    }
    match k - 45 {
        0 => (0x4D5F, ARMOR, 5248),
        1 => (0x31A7, DECO_CREATE, 288),
        2 => (0x31CB, DECO_CREATE, 288),
        3 => (0x32B7, 123, 128),
        4 => (0x32C7, 123, 128),
        n @ 5..=7 => (0x11CFD4 + 12 * (n - 5), 89, 96),
        n @ 8..=13 => {
            let (kind, new) = ((n - 8) / 2, (n - 8) & 1 == 1);
            let first = if kind > 0 { OT_ARMOR_CREATE } else { OT_WEAPON_CREATE };
            (OT_SMITHY + 136 * kind + if new { 68 } else { 0 }, first, 544)
        }
        _ => (0, 0, 0),
    }
}

// ------------------------------------------------------------------------------------------ split

struct Out<'a> {
    f: Vec<u8>,
    cap: usize,
    left: u32,
    slot: &'a mut [u8],
    clean: bool,
}

impl Out<'_> {
    /// a record header into the file when the record fits (its payload follows); false: past the budget
    fn put(&mut self, kind: u8, len: usize) -> bool {
        if self.f.len() + 4 + len > self.cap {
            self.left += 1;
            return false;
        }
        self.f.extend([kind, 0]);
        self.f.extend((len as u16).to_le_bytes());
        true
    }

    /// bytes: (offset, n, original, vanilla); the vanilla bytes go to the slot
    fn bytes(&mut self, o: usize, van: &[u8]) {
        let n = van.len();
        if !self.put(K_BYTES, 6 + 2 * n) {
            return;
        }
        self.f.extend((o as u32).to_le_bytes());
        self.f.extend((n as u16).to_le_bytes());
        self.f.extend_from_slice(&self.slot[o..o + n]);
        self.f.extend_from_slice(van);
        if self.clean {
            self.slot[o..o + n].copy_from_slice(van);
        }
    }

    fn region(&mut self, o: usize, n: usize) {
        if !self.put(K_REGION, 6 + n) {
            return;
        }
        self.f.extend((o as u32).to_le_bytes());
        self.f.extend((n as u16).to_le_bytes());
        self.f.extend_from_slice(&self.slot[o..o + n]);
        if self.clean {
            self.slot[o..o + n].fill(0);
        }
    }
}

/// What `split` writes back for the worn gear: the 7 worn pieces' box indices (u16 each), the box entry given the
/// starter weapon, and the weapon-class bytes to set (offset, class).
type WornRecord = ([u8; 14], Option<usize>, Vec<(usize, u8)>);

/// The split of one slot: the mod file (its bytes in use: pad to `FILE_SIZE` to write it) and the records the budget
/// left in the slot, or None when the slot cannot be split (the hunter holds an added weapon and the box has neither
/// a vanilla weapon nor an empty entry) and `ext` is empty; with something in `ext`, such a slot gets a file of the
/// extension record and the asides alone, the rest staying in it. With `clean`, the slot loses what the file holds
/// and gets the link record "split"; without, the slot is not changed. `aside` = records a merge could not place,
/// appended as aside records. The extension record comes first, so the budget never cuts it.
#[allow(clippy::too_many_arguments)]
pub fn split(
    slot: &mut [u8],
    ext: Option<&[u8]>, // the item box's slots 2300..4599 (`EXT_BYTES`); None or empty: nothing there
    q: &[Quest],
    link: u32,
    generation: u32,
    aside: &[u8],
    cap: usize,
    clean: bool,
) -> Option<(Vec<u8>, u32)> {
    assert_eq!(slot.len(), SLOT_SIZE);
    if cap < HEADER {
        return None;
    }
    let added: Vec<bool> = (0..EQBOX_N).map(|i| entry_added(&slot[EQBOX + ENTRY * i..])).collect();
    let empty0: Vec<bool> = (0..EQBOX_N).map(|i| !any(&slot[EQBOX + ENTRY * i..EQBOX + ENTRY * (i + 1)])).collect();
    let is_added = |b: u32| b != NONE && (b as usize) < EQBOX_N && added[b as usize];
    let ot_added: Vec<bool> = (0..OT_BOX_N).map(|i| entry_added(&slot[OT_BOX + ENTRY * i..])).collect();
    // the worn gear (before the file, which borrows the slot)
    let worn: Vec<u32> = (0..7).map(|k| rd16(slot, WORN + 2 * k)).collect();
    let mut van = worn.clone();
    let mut placeholder = NONE;
    let mut worn_rec: Option<WornRecord> = None;
    let mut stuck = false;
    if worn.iter().any(|&b| is_added(b)) {
        let mut starter_at = None;
        let mut cls_new = 0;
        for v in van.iter_mut().skip(1) {
            if is_added(*v) {
                *v = NONE;
            }
        }
        if is_added(worn[0]) {
            let (_, wcls) = kind_of(&slot[EQBOX + ENTRY * worn[0] as usize..]);
            let mut got = NONE;
            'pass: for pass in 0..2 {
                for j in 0..EQBOX_N {
                    let (k, c) = kind_of(&slot[EQBOX + ENTRY * j..]);
                    if k == 3 && !added[j] && (pass == 1 || c == wcls) {
                        got = j as u32;
                        cls_new = c;
                        break 'pass;
                    }
                }
            }
            if got == NONE {
                match (0..EQBOX_N).find(|&j| empty0[j]) {
                    Some(j) => {
                        got = j as u32;
                        starter_at = Some(j);
                        cls_new = STARTER_CLASS;
                    }
                    None => stuck = true, // nothing for the hunter to hold: the slot keeps the rest
                }
            }
            van[0] = got;
        }
        let mut v = [0u8; 14];
        for (k, &b) in van.iter().enumerate() {
            wr16(&mut v, 2 * k, b);
        }
        let mut cls = vec![];
        if van[0] != worn[0] {
            for &o in &WEAPON_CLASS {
                if slot[o] as u32 != cls_new {
                    cls.push((o, cls_new as u8));
                }
            }
            placeholder = van[0];
        }
        worn_rec = Some((v, starter_at, cls));
    }
    let mut w = Out { f: vec![0u8; HEADER], cap, left: 0, slot, clean };
    // the extension first, so the budget never cuts it (GU's slot never holds those slots: nothing to clean): u16 N
    // (the last stack holding anything + 1), N stacks as GU's own 19-bit stream (u12 ID, u7 count, LSB first)
    let ext_n =
        ext.map_or(0, |x| (0..EXT_N.min(x.len() / 4)).rev().find(|&i| rd32(x, 4 * i) != 0).map_or(0, |i| i + 1));
    let has_ext = ext_n > 0 && w.put(K_EXT, 2 + (19 * ext_n).div_ceil(8));
    if let Some(x) = ext.filter(|_| has_ext) {
        let mut p = vec![0u8; 2 + (19 * ext_n).div_ceil(8)];
        wr16(&mut p, 0, ext_n as u32);
        for i in 0..ext_n {
            setbits(&mut p, 2, 19 * i as u32, 12, rd16(x, 4 * i));
            setbits(&mut p, 2, 19 * i as u32 + 12, 7, rd16(x, 4 * i + 2));
        }
        w.f.extend_from_slice(&p);
    }
    if stuck && !has_ext {
        return None;
    }
    if !stuck {
        if let Some((v, starter_at, cls)) = worn_rec {
            w.bytes(WORN, &v);
            if let Some(j) = starter_at {
                w.bytes(EQBOX + ENTRY * j, &starter_entry());
            }
            for (o, b) in cls {
                w.bytes(o, &[b]);
            }
        }
        // the slot header's copies of the worn pieces
        for k in 0..7 {
            let o = WORN_CACHE + 44 * k + 4;
            if !any(&w.slot[o..o + ENTRY]) {
                continue;
            }
            let e = if entry_added(&w.slot[o..]) {
                if kind_of(&w.slot[o..]).0 == 5 {
                    // a Prowler's piece: the part's empty piece, as GU's loader makes it
                    let mut e = [0u8; ENTRY];
                    wr16(&mut e, 0, rd16(w.slot, o) & 0x1F);
                    e
                } else if k == 0 && placeholder != NONE {
                    let p = EQBOX + ENTRY * placeholder as usize;
                    if !any(&w.slot[p..p + ENTRY]) { starter_entry() } else { entry_clean(&w.slot[p..]) }
                } else {
                    // GU's own empty piece of the part (0x2756cc): a zero copy left the slot select's hunter unfinished
                    let mut e = [0u8; ENTRY];
                    e[0] = k as u8;
                    e
                }
            } else {
                entry_clean(&w.slot[o..])
            };
            if e[..] != w.slot[o..o + ENTRY] {
                w.bytes(o, &e);
            }
        }
        // the own Guild Card's equipment snapshot
        for k in 0..7 {
            let o = CARD_GEAR + 44 * k;
            if !any(&w.slot[o..o + 44]) {
                continue;
            }
            let mut cg = [0u8; 44];
            cg.copy_from_slice(&w.slot[o..o + 44]);
            let mut e36 = [0u8; ENTRY];
            e36[..4].copy_from_slice(&cg[..4]);
            if entry_added(&e36) {
                cg = [0; 44];
            } else {
                jewels_clean(&mut cg[8..14]);
                if kind_of(&e36).0 == 1 && armor_added(rd16(&cg, 0x28)) {
                    wr16(&mut cg, 0x28, 0);
                }
            }
            if cg[..] != w.slot[o..o + 44] {
                w.bytes(o, &cg);
            }
        }
        // the card's Palicoes' equipment: an added piece zeroed, as the hunter's
        for k in 0..21 {
            let o = CARD_OT + 580 * (k / 7) + 44 * (k % 7);
            if entry_added(&w.slot[o..]) {
                w.bytes(o, &[0u8; 44]);
            }
        }
        // the card's quest history
        for k in 0..HISTORY_N {
            let o = CARD_HISTORY + HISTORY * k;
            let id = rd16(w.slot, o + 6);
            if q.iter().any(|x| x.id == id) {
                w.bytes(o, &[0u8; HISTORY]);
            }
        }
        // the Item Register touch panels
        for &(o0, n) in &REGISTER {
            for j in 0..n {
                let o = o0 + 2 * j;
                let id = rd16(w.slot, o);
                if id != 0 && item_added(id) {
                    w.bytes(o, &[0, 0]);
                }
            }
        }
        // the Melding Pot's talismans
        for k in 0..MELDING_N {
            for j in 0..3 {
                let o = MELDING + MELDING_SZ * k + 4 + ENTRY * j;
                if !any(&w.slot[o..o + ENTRY]) {
                    continue;
                }
                let e = entry_clean(&w.slot[o..]);
                if e[..] != w.slot[o..o + ENTRY] {
                    w.bytes(o, &e);
                }
            }
        }
        // the dummy entries' tallies (D2)
        for &(o0, sz) in &TALLIES {
            let (o, n) = (o0 + sz * 105, sz * 7);
            if any(&w.slot[o..o + n]) {
                w.region(o, n);
            }
        }
        // My Sets
        for k in 0..MYSET_N {
            let o = MYSETS + MYSET * k;
            let mut v = [0u8; MYSET];
            v.copy_from_slice(&w.slot[o..o + MYSET]);
            for j in 0..7 {
                if is_added(rd16(&v, 0x30 + 2 * j)) {
                    wr16(&mut v, 0x30 + 2 * j, NONE);
                    v[0x3E + 6 * j..0x3E + 6 * j + 6].fill(0);
                }
                jewels_clean(&mut v[0x3E + 6 * j..0x3E + 6 * j + 6]);
            }
            if v[..] != w.slot[o..o + MYSET] {
                w.bytes(o, &v);
            }
        }
        // the Palicoes' gear, then the Palico sets: an added piece's index none
        let refs = (0..OT_REC_N).map(|k| (OT_RECS + OT_REC * k + 0x100, 7));
        for (o, n) in refs.chain((0..OT_SET_N).map(|k| (OT_SETS + OT_SET * k + 0x2A, 3))) {
            let mut v = [0u8; 14];
            let mut hit = false;
            for j in 0..n {
                let mut b = rd16(w.slot, o + 2 * j);
                if b != NONE && (b as usize) < OT_BOX_N && ot_added[b as usize] {
                    b = NONE;
                    hit = true;
                }
                wr16(&mut v, 2 * j, b);
            }
            if hit {
                w.bytes(o, &v[..2 * n]);
            }
        }
        // the reserved block past the link record: runs of non-zero bytes, gaps under 8 zeros inside a run
        let (lo, hi) = (RESERVED + LINK_N, RESERVED + RESERVED_N);
        let mut a = lo;
        while a < hi {
            if w.slot[a] == 0 {
                a += 1;
                continue;
            }
            let (mut b, mut z) = (a, 0);
            while b < hi && z < 8 {
                z = if w.slot[b] != 0 { 0 } else { z + 1 };
                b += 1;
            }
            b -= z;
            w.region(a, b - a);
            a = b;
        }
        // bit maps: runs of set bits
        for k in 0..BIT_RANGES {
            let (o, first, n) = bit_range(k);
            let mut b = first;
            while b < n {
                if !getbit(w.slot, o, b) {
                    b += 1;
                    continue;
                }
                let mut x = b;
                while x < n && x - b < 0xFFFF && getbit(w.slot, o, x) {
                    x += 1;
                }
                if w.put(K_BITS, 8) {
                    w.f.extend((o as u32).to_le_bytes());
                    w.f.extend((b as u16).to_le_bytes());
                    w.f.extend(((x - b) as u16).to_le_bytes());
                    if clean {
                        for y in b..x {
                            setbit(w.slot, o, y, false);
                        }
                    }
                }
                b = x;
            }
        }
        // quest bits by quest ID
        for (k, &map) in QUEST_MAPS.iter().enumerate() {
            let set: Vec<u32> =
                q.iter().filter(|x| x.index < QUEST_MAP_BITS && getbit(w.slot, map, x.index)).map(|x| x.id).collect();
            if set.is_empty() || !w.put(K_QUESTS, 3 + 4 * set.len()) {
                continue;
            }
            w.f.push(k as u8);
            w.f.extend((set.len() as u16).to_le_bytes());
            for id in &set {
                w.f.extend(id.to_le_bytes());
            }
            if clean {
                for x in q.iter().filter(|x| x.index < QUEST_MAP_BITS) {
                    setbit(w.slot, map, x.index, false);
                }
            }
        }
        // gear
        for (i, &is) in added.iter().enumerate() {
            let o = EQBOX + ENTRY * i;
            if is {
                if !w.put(K_GEAR, 2 + ENTRY) {
                    continue;
                }
                w.f.extend((i as u16).to_le_bytes());
                w.f.extend_from_slice(&w.slot[o..o + ENTRY]);
                if clean {
                    w.slot[o..o + ENTRY].fill(0);
                }
            } else if kind_of(&w.slot[o..]).0 != 0 {
                let e = entry_clean(&w.slot[o..]);
                if e[..] != w.slot[o..o + ENTRY] {
                    w.bytes(o, &e);
                }
            }
        }
        // the Palico box
        for (i, _) in ot_added.iter().enumerate().filter(|x| *x.1) {
            let o = OT_BOX + ENTRY * i;
            if !w.put(K_OTGEAR, 2 + ENTRY) {
                continue;
            }
            w.f.extend((i as u16).to_le_bytes());
            w.f.extend_from_slice(&w.slot[o..o + ENTRY]);
            if clean {
                w.slot[o..o + ENTRY].fill(0);
            }
        }
        // items
        for (k, &(o, n)) in [(BOX, BOX_N), (POUCH, POUCH_N)].iter().enumerate() {
            for i in 0..n as u32 {
                let id = getbits(w.slot, o, 19 * i, 12);
                let cnt = getbits(w.slot, o, 19 * i + 12, 7);
                if id == 0 || !item_added(id) || !w.put(K_ITEM, 6) {
                    continue;
                }
                w.f.push(k as u8);
                w.f.extend((i as u16).to_le_bytes());
                w.f.extend((id as u16).to_le_bytes());
                w.f.push(cnt as u8);
                if clean {
                    setbits(w.slot, o, 19 * i, 19, 0);
                }
            }
        }
        for k in 0..LOADOUT_N {
            for j in 0..32 {
                let o = LOADOUTS + LOADOUT_SZ * k + LOADOUT_ITEMS + 4 * j;
                let id = rd16(w.slot, o);
                if id == 0 || !item_added(id) || !w.put(K_ITEM, 6) {
                    continue;
                }
                let cnt = rd16(w.slot, o + 2);
                w.f.push(2);
                w.f.extend(((32 * k + j) as u16).to_le_bytes());
                w.f.extend((id as u16).to_le_bytes());
                w.f.push(cnt as u8);
                if clean {
                    w.slot[o..o + 4].fill(0);
                }
            }
        }
    }
    // records the last merge could not place
    let mut i = 0;
    while i + 4 <= aside.len() {
        let n = 4 + rd16(aside, i + 2) as usize;
        if i + n > aside.len() {
            break;
        }
        if w.put(K_ASIDE, n) {
            w.f.extend_from_slice(&aside[i..i + n]);
        }
        i += n;
    }
    if clean {
        set_link(w.slot, Link { id: link, generation, state: SPLIT });
    }
    let slot_hash = if clean { fnv(w.slot, BASIS) } else { 0 };
    let (mut f, left) = (w.f, w.left);
    let n = f.len() as u32;
    f[0..4].copy_from_slice(b"MHDE");
    wr16(&mut f, 4, if has_ext { VERSION_EXT } else { 1 });
    wr16(&mut f, 6, 0);
    wr32(&mut f, 8, n);
    wr32(&mut f, 16, link);
    wr32(&mut f, 20, generation);
    wr32(&mut f, 24, slot_hash);
    wr32(&mut f, 28, 0);
    let c = fnv(&f[16..], fnv(&f[0..12], BASIS)) ^ if has_ext { 0xFFFF_FFFF } else { 0 };
    wr32(&mut f, 12, c);
    Some((f, left))
}

/// Whether the slot holds anything of the mod's (a record to split, or an added weapon held with no way to swap it).
pub fn holds_added(slot: &[u8], q: &[Quest]) -> bool {
    let mut s = slot.to_vec();
    match split(&mut s, None, q, 0, 0, &[], usize::MAX, false) {
        Some((f, _)) => f.len() > HEADER,
        None => true,
    }
}

// ------------------------------------------------------------------------------------------ link

pub fn link(slot: &[u8]) -> Option<Link> {
    let p = &slot[RESERVED..RESERVED + LINK_N];
    (&p[..4] == LINK_MAGIC).then(|| Link { id: rd32(p, 4), generation: rd32(p, 8), state: p[12] })
}

/// Bytes 13..15 (the equipment pair's name, `eq_name`) are kept when the slot is linked already.
pub fn set_link(slot: &mut [u8], l: Link) {
    let p = &mut slot[RESERVED..RESERVED + LINK_N];
    if &p[..4] != LINK_MAGIC {
        p[13..16].fill(0);
    }
    p[..4].copy_from_slice(LINK_MAGIC);
    wr32(p, 4, l.id);
    wr32(p, 8, l.generation);
    p[12] = l.state;
}

// ------------------------------------------------------------------------------------------ merge

/// The file's header, when it is a valid file (magic, size, check word, every record inside the bytes used).
pub fn parse(f: &[u8]) -> Option<Header> {
    if f.len() < HEADER || &f[..4] != b"MHDE" {
        return None;
    }
    let (n, ver) = (rd32(f, 8) as usize, rd16(f, 4));
    if ver != 1 && ver != VERSION_EXT || n < HEADER || n > f.len() {
        return None;
    }
    if rd32(f, 12) != fnv(&f[16..n], fnv(&f[..12], BASIS)) ^ if ver == VERSION_EXT { 0xFFFF_FFFF } else { 0 } {
        return None;
    }
    let mut o = HEADER;
    while o < n {
        if o + 4 > n || o + 4 + rd16(f, o + 2) as usize > n {
            return None;
        }
        o += 4 + rd16(f, o + 2) as usize;
    }
    Some(Header { used: n, link: rd32(f, 16), generation: rd32(f, 20), slot_hash: rd32(f, 24) })
}

/// The records of a file in order, aside records unwrapped: (kind, flags, payload).
fn records(f: &[u8], used: usize) -> Vec<(u8, u8, &[u8])> {
    let mut out = vec![];
    let mut o = HEADER;
    while o + 4 <= used {
        let (mut kind, mut flags, len) = (f[o], f[o + 1], rd16(f, o + 2) as usize);
        let mut p = &f[o + 4..o + 4 + len];
        o += 4 + len;
        if kind == K_ASIDE && len >= 4 {
            let n = rd16(p, 2) as usize;
            if 4 + n > p.len() {
                continue; // a damaged aside record (parse checks the outer one only)
            }
            (kind, flags) = (p[0], p[1]);
            p = &p[4..4 + n];
        }
        out.push((kind, flags, p));
    }
    out
}

fn aside_put(a: &mut Vec<u8>, kind: u8, flags: u8, p: &[u8]) {
    a.extend([kind, flags]);
    a.extend((p.len() as u16).to_le_bytes());
    a.extend_from_slice(p);
}

/// The merge: the file's records back into the slot (notes/mod-save-format.md "The merge"). Returns what it did, the
/// records without a place (aside records for the next split) and the item box's slots 2300..4599 (`EXT_BYTES`, from
/// the extension record, else empty), or None when `f` is not a valid file.
pub fn merge(slot: &mut [u8], f: &[u8], q: &[Quest]) -> Option<(Stats, Vec<u8>, Vec<u8>)> {
    assert_eq!(slot.len(), SLOT_SIZE);
    let h = parse(f)?;
    let mut st = Stats { exact: fnv(slot, BASIS) == h.slot_hash, ..Default::default() };
    let mut aside = vec![];
    let mut ext = vec![0u8; EXT_BYTES];
    let mut got_ext = false;
    let mut moved = vec![NONE; EQBOX_N];
    let mut ot_moved = vec![NONE; OT_BOX_N];
    let recs = records(f, h.used);
    // gear first (the hunter's box, the Palico box): the references follow a piece that had to move
    for &(kind, fl, p) in &recs {
        if (kind != K_GEAR && kind != K_OTGEAR) || p.len() < 2 + ENTRY {
            continue;
        }
        let (box_, bn, mv) =
            if kind == K_GEAR { (EQBOX, EQBOX_N, &mut moved) } else { (OT_BOX, OT_BOX_N, &mut ot_moved) };
        let empty = |s: &[u8], j: usize| !any(&s[box_ + ENTRY * j..box_ + ENTRY * (j + 1)]);
        let i = rd16(p, 0) as usize;
        if i >= bn {
            aside_put(&mut aside, kind, fl, p);
            continue;
        }
        if slot[box_ + ENTRY * i..box_ + ENTRY * (i + 1)] == p[2..2 + ENTRY] {
            mv[i] = i as u32;
            continue;
        }
        let j = if empty(slot, i) { Some(i) } else { (0..bn).find(|&j| empty(slot, j)) };
        let Some(j) = j else {
            aside_put(&mut aside, kind, fl, p);
            continue;
        };
        slot[box_ + ENTRY * j..box_ + ENTRY * (j + 1)].copy_from_slice(&p[2..2 + ENTRY]);
        mv[i] = j as u32;
        st.placed += 1;
        st.moved += (j != i) as u32;
    }
    for &(kind, fl, p) in &recs {
        let n = p.len();
        match kind {
            K_BYTES => {
                let (at, m) = if n >= 6 { (rd32(p, 0) as usize, rd16(p, 4) as usize) } else { (0, usize::MAX / 4) };
                if n < 6 + 2 * m || at + m > SLOT_SIZE {
                    aside_put(&mut aside, kind, fl, p);
                    continue;
                }
                let (orig, van) = (&p[6..6 + m], &p[6 + m..6 + 2 * m]);
                if slot[at..at + m] == *orig {
                    continue;
                }
                if slot[at..at + m] != *van {
                    st.kept += 1;
                    continue;
                }
                slot[at..at + m].copy_from_slice(orig);
                if at == WORN && m == 14 {
                    for x in 0..7 {
                        let b = rd16(orig, 2 * x) as usize;
                        if b < EQBOX_N && moved[b] != NONE {
                            wr16(slot, at + 2 * x, moved[b]);
                        }
                    }
                } else if (MYSETS..MYSETS + MYSET * MYSET_N).contains(&at) && m == MYSET {
                    for x in 0..7 {
                        let b = rd16(orig, 0x30 + 2 * x) as usize;
                        if b < EQBOX_N && moved[b] != NONE {
                            wr16(slot, at + 0x30 + 2 * x, moved[b]);
                        }
                    }
                } else if ((OT_RECS..OT_RECS + OT_REC * OT_REC_N).contains(&at)
                    && (at - OT_RECS) % OT_REC == 0x100
                    && m == 14)
                    || ((OT_SETS..OT_SETS + OT_SET * OT_SET_N).contains(&at)
                        && (at - OT_SETS) % OT_SET == 0x2A
                        && m == 6)
                {
                    for x in 0..m / 2 {
                        let b = rd16(orig, 2 * x) as usize;
                        if b < OT_BOX_N && ot_moved[b] != NONE {
                            wr16(slot, at + 2 * x, ot_moved[b]);
                        }
                    }
                }
                st.placed += 1;
            }
            K_REGION => {
                let (at, m) = if n >= 6 { (rd32(p, 0) as usize, rd16(p, 4) as usize) } else { (0, usize::MAX / 4) };
                if n < 6 + m || at + m > SLOT_SIZE {
                    aside_put(&mut aside, kind, fl, p);
                    continue;
                }
                if slot[at..at + m] == p[6..6 + m] {
                    continue;
                }
                if any(&slot[at..at + m]) {
                    st.kept += 1;
                    continue;
                }
                slot[at..at + m].copy_from_slice(&p[6..6 + m]);
                st.placed += 1;
            }
            K_BITS => {
                if n < 8 || rd32(p, 0) as usize + ((rd16(p, 4) + rd16(p, 6) + 7) >> 3) as usize > SLOT_SIZE {
                    aside_put(&mut aside, kind, fl, p);
                    continue;
                }
                let (at, b, m) = (rd32(p, 0) as usize, rd16(p, 4), rd16(p, 6));
                for x in b..b + m {
                    setbit(slot, at, x, true);
                }
                st.placed += 1;
            }
            K_QUESTS => {
                let (m, c) = if n >= 3 { (p[0] as usize, rd16(p, 1) as usize) } else { (3, 0) };
                if n < 3 + 4 * c || m > 2 {
                    aside_put(&mut aside, kind, fl, p);
                    continue;
                }
                for x in 0..c {
                    let id = rd32(p, 3 + 4 * x);
                    match q.iter().find(|e| e.id == id).filter(|e| e.index < QUEST_MAP_BITS) {
                        Some(e) => setbit(slot, QUEST_MAPS[m], e.index, true),
                        None => {
                            let mut one = [m as u8, 1, 0, 0, 0, 0, 0];
                            wr32(&mut one, 3, id);
                            aside_put(&mut aside, K_QUESTS, 0, &one);
                        }
                    }
                }
                st.placed += 1;
            }
            K_ITEM => {
                if n < 6 {
                    aside_put(&mut aside, kind, fl, p);
                    continue;
                }
                let (s_, at, id, cnt) = (p[0], rd16(p, 1), rd16(p, 3), p[5] as u32);
                let j = if s_ < 2 {
                    let (base, cap) = if s_ == 1 { (POUCH, POUCH_N as u32) } else { (BOX, BOX_N as u32) };
                    if at >= cap {
                        aside_put(&mut aside, kind, fl, p);
                        continue;
                    }
                    if getbits(slot, base, 19 * at, 12) == id && getbits(slot, base, 19 * at + 12, 7) == cnt {
                        continue;
                    }
                    let free = if getbits(slot, base, 19 * at, 12) == 0 {
                        Some(at)
                    } else {
                        (0..cap).find(|&j| getbits(slot, base, 19 * j, 12) == 0)
                    };
                    let Some(f) = free else {
                        aside_put(&mut aside, kind, fl, p);
                        continue;
                    };
                    setbits(slot, base, 19 * f, 12, id);
                    setbits(slot, base, 19 * f + 12, 7, cnt);
                    f
                } else {
                    if s_ != 2 || at >= 32 * LOADOUT_N as u32 {
                        aside_put(&mut aside, kind, fl, p);
                        continue;
                    }
                    let lo = LOADOUTS + LOADOUT_SZ * (at / 32) as usize + LOADOUT_ITEMS + 4 * (at % 32) as usize;
                    if rd16(slot, lo) == id && rd16(slot, lo + 2) == cnt {
                        continue;
                    }
                    if rd16(slot, lo) != 0 {
                        aside_put(&mut aside, kind, fl, p);
                        continue;
                    }
                    wr16(slot, lo, id);
                    wr16(slot, lo + 2, cnt);
                    at
                };
                st.placed += 1;
                st.moved += (j != at) as u32;
            }
            K_EXT
                if !got_ext
                    && p.len() >= 2
                    && rd16(p, 0) as usize <= EXT_N
                    && p.len() >= 2 + (19 * rd16(p, 0) as usize).div_ceil(8) =>
            {
                // GU never changes those slots: back to their own index
                for i in 0..rd16(p, 0) as usize {
                    wr16(&mut ext, 4 * i, getbits(p, 2, 19 * i as u32, 12));
                    wr16(&mut ext, 4 * i + 2, getbits(p, 2, 19 * i as u32 + 12, 7));
                }
                got_ext = true;
                st.placed += 1;
            }
            K_GEAR | K_OTGEAR => {}
            _ => aside_put(&mut aside, kind, fl, p), // a kind this release doesn't know: kept
        }
    }
    let mut i = 0;
    while i + 4 <= aside.len() {
        st.aside += 1;
        i += 4 + rd16(&aside, i + 2) as usize;
    }
    st.gear_moved = moved;
    Some((st, aside, ext))
}

// ------------------------------------------------------------------------------------------ the equipment pair

/// The equipment box's entries 2000..3999 and My Sets 40..199 (notes/equip-box.md): in `mhgu_de_<slot>_eq0.bin` /
/// `_eq1.bin`, written alternately, each in its own commit before GU's; GU's slot never holds them.
pub const EQ_N: usize = 2000;
/// Their bytes: GU's 36-B file layout of each entry.
pub const EQ_BYTES: usize = ENTRY * EQ_N;
/// My Sets 40..199 (GU's slot keeps sets 0..39), each in sEquipBox's layout (+0x3e04c + 136 k): +0x2a 7 x u16 box
/// index, +0x38 7 x 3 x u16 decoration copies (GU's slot has the same bytes 6 later: `MYSETS` + 0x30, + 0x3E).
pub const EQ_SET_N: usize = 160;
pub const EQ_SET: usize = 0x88;
pub const EQ_SET_IDX: usize = 0x2A;
pub const EQ_SET_DECO: usize = 0x38;
pub const EQ_SET_BYTES: usize = EQ_SET * EQ_SET_N;
/// A pair's payload: the entries, then the sets.
pub const EQ_DATA: usize = EQ_BYTES + EQ_SET_BYTES;
/// Each pair file's size: the largest file fits (72,032 B of entries, 21,760 of sets, 10,858 of records). A smaller
/// file from before the sets is re-created at it.
pub const EQ_FILE_SIZE: usize = 0x1A000;

/// A pair file's header fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EqHeader {
    pub used: usize,
    pub link: u32,
    pub seq: u32,
    pub n: usize,
    /// the sets stored (40..40 + `sets`)
    pub sets: usize,
}

/// Which pair file a load takes, and where the next write goes (`eq_pick`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EqPick {
    /// 0 = `_eq0`, 1 = `_eq1`, None: no file of the character's
    pub pick: Option<usize>,
    /// the file the next write goes to, and its sequence
    pub to: usize,
    pub seq: u32,
    /// that file is newer than the one taken (its GU save never committed): write it at the next save even unchanged
    pub leftover: bool,
    /// the name GU's slot holds is in no valid file and some file can't be read: merge nothing, write nothing
    pub blocked: bool,
}

/// The sequence of the pair file GU's slot was saved with, 0 = none (a release from before the pair writes zeros).
pub fn eq_name(slot: &[u8]) -> u32 {
    if link(slot).is_some() { rd32(slot, RESERVED + 12) >> 8 } else { 0 }
}

/// The pair file of a slot as packed and its payload: the entries 2000..3999 (`EQ_BYTES`), then My Sets 40..199
/// (`EQ_SET_BYTES`, a set all zero is not stored; a payload of `EQ_BYTES` has none; None: empty). The sets go into the
/// file as they are; every box index past 1999 in the worn gear and My Sets 0..39 is replaced (tools/modsave.py
/// eq_split), the originals kept in the file. With `clean` the slot gets the replacements and its link record (made
/// "full", generation 0, when it has none) names `seq`. Run before `split`.
pub fn eq_split(slot: &mut [u8], entries: Option<&[u8]>, link_id: u32, seq: u32, clean: bool) -> Vec<u8> {
    assert_eq!(slot.len(), SLOT_SIZE);
    let zero = [0u8; ENTRY];
    let ent = |i: usize| entries.filter(|_| i < EQ_N).map_or(&zero[..], |x| &x[ENTRY * i..ENTRY * (i + 1)]);
    let n = (0..EQ_N).rev().find(|&i| any(ent(i))).map_or(0, |i| i + 1);
    let zero_set = [0u8; EQ_SET];
    let set = |k: usize| entries.and_then(|x| x.get(EQ_BYTES + EQ_SET * k..EQ_BYTES + EQ_SET * (k + 1)));
    let sn = (0..EQ_SET_N).rev().find(|&k| set(k).is_some_and(any)).map_or(0, |k| k + 1);
    let past = |b: u32| b != NONE && b as usize >= EQBOX_N;
    let worn: Vec<u32> = (0..7).map(|k| rd16(slot, WORN + 2 * k)).collect();
    // the worn weapon: a vanilla one below 2000 of its class, of any class, a starter in the first empty entry, none
    let (mut got, mut starter) = (NONE, false);
    if past(worn[0]) {
        let cls = kind_of(ent(worn[0] as usize - EQBOX_N)).1;
        let vanilla = |j: usize, same: bool| {
            let (k, c) = kind_of(&slot[EQBOX + ENTRY * j..]);
            k == 3 && !entry_added(&slot[EQBOX + ENTRY * j..]) && (!same || c == cls)
        };
        let found = (0..EQBOX_N).find(|&j| vanilla(j, true)).or_else(|| (0..EQBOX_N).find(|&j| vanilla(j, false)));
        got = match found {
            Some(j) => j as u32,
            None => match (0..EQBOX_N).find(|&j| !any(&slot[EQBOX + ENTRY * j..EQBOX + ENTRY * (j + 1)])) {
                Some(j) => {
                    starter = true;
                    j as u32
                }
                None => NONE,
            },
        };
    }
    let cls = if starter {
        STARTER_CLASS
    } else if got != NONE {
        kind_of(&slot[EQBOX + ENTRY * got as usize..]).1
    } else {
        0
    };
    let copy0 = if got == NONE {
        [0u8; ENTRY]
    } else if starter {
        starter_entry()
    } else {
        entry_clean(&slot[EQBOX + ENTRY * got as usize..])
    };
    let mut w = Out { f: vec![0u8; HEADER], cap: usize::MAX, left: 0, slot, clean };
    for i in 0..n {
        w.f.extend_from_slice(ent(i));
    }
    for k in 0..sn {
        w.f.extend_from_slice(set(k).unwrap_or(&zero_set));
    }
    let none = (NONE as u16).to_le_bytes();
    if past(worn[0]) {
        w.bytes(WORN, &(got as u16).to_le_bytes());
    }
    for (k, &b) in worn.iter().enumerate().skip(1) {
        if past(b) {
            w.bytes(WORN + 2 * k, &none);
        }
    }
    if starter {
        w.bytes(EQBOX + ENTRY * got as usize, &starter_entry());
    }
    if got != NONE {
        for &o in &WEAPON_CLASS {
            if w.slot[o] as u32 != cls {
                w.bytes(o, &[cls as u8]);
            }
        }
    }
    // the slot header's copy of the replaced weapon; armor and talisman keep theirs: GU's own pieces, which the slot
    // select draws before any merge (the main split cleans added ones)
    if past(worn[0]) && copy0[..] != w.slot[WORN_CACHE + 4..WORN_CACHE + 4 + ENTRY] {
        w.bytes(WORN_CACHE + 4, &copy0);
    }
    // My Sets
    for m in 0..MYSET_N {
        for j in 0..7 {
            let (o, d) = (MYSETS + MYSET * m + 0x30 + 2 * j, MYSETS + MYSET * m + 0x3E + 6 * j);
            if past(rd16(w.slot, o)) {
                w.bytes(o, &none);
                if any(&w.slot[d..d + 6]) {
                    w.bytes(d, &[0; 6]);
                }
            }
        }
    }
    if clean {
        if link(w.slot).is_none() {
            set_link(w.slot, Link { id: link_id, generation: 0, state: FULL });
        }
        w.slot[RESERVED + 13..RESERVED + 16].copy_from_slice(&seq.to_le_bytes()[..3]);
    }
    let mut f = w.f;
    let used = f.len() as u32;
    f[0..4].copy_from_slice(b"MHEQ");
    wr16(&mut f, 4, if sn > 0 { 2 } else { 1 }); // a file without sets stays as before them
    wr32(&mut f, 8, used);
    wr32(&mut f, 16, link_id);
    wr32(&mut f, 20, seq);
    wr16(&mut f, 24, n as u32);
    wr16(&mut f, 26, sn as u32);
    let c = fnv(&f[16..], fnv(&f[..12], BASIS));
    wr32(&mut f, 12, c);
    f
}

/// The pair file's header, when it is a valid file of versions 1 and 2 (2 adds the sets; bytes records only, each
/// inside the slot).
pub fn eq_parse(f: &[u8]) -> Option<EqHeader> {
    if f.len() < HEADER || &f[..4] != b"MHEQ" || !(1..=2).contains(&rd16(f, 4)) {
        return None;
    }
    let (u, n, sn) = (rd32(f, 8) as usize, rd16(f, 24) as usize, rd16(f, 26) as usize);
    if u < HEADER || u > f.len() || rd32(f, 12) != fnv(&f[16..u], fnv(&f[..12], BASIS)) {
        return None;
    }
    if n > EQ_N || HEADER + ENTRY * n > u {
        return None;
    }
    if (sn > 0 && rd16(f, 4) == 1) || sn > EQ_SET_N || HEADER + ENTRY * n + EQ_SET * sn > u {
        return None;
    }
    let mut o = HEADER + ENTRY * n + EQ_SET * sn;
    while o < u {
        if o + 10 > u {
            return None;
        }
        let (at, m) = (rd32(f, o + 4) as usize, rd16(f, o + 8) as usize);
        if f[o] != K_BYTES || rd16(f, o + 2) as usize != 6 + 2 * m || o + 10 + 2 * m > u || at + m > SLOT_SIZE {
            return None;
        }
        o += 10 + 2 * m;
    }
    Some(EqHeader { used: u, link: rd32(f, 16), seq: rd32(f, 20), n, sets: sn })
}

/// Run after `merge`: the file's payload (`EQ_DATA`: entries, then sets) and its records back where GU's slot still
/// holds what the split gave it (`placed`, else `kept`: GU's wins), or None when `f` is not a valid file. `moved` is
/// the merge's `gear_moved` (empty: none), applied to the sets' indexes below 2000 as the merge applies it to sets
/// 0..39.
pub fn eq_merge(slot: &mut [u8], f: &[u8], moved: &[u32]) -> Option<(Stats, Vec<u8>)> {
    assert_eq!(slot.len(), SLOT_SIZE);
    let h = eq_parse(f)?;
    let sets = HEADER + ENTRY * h.n;
    let mut ents = f[HEADER..sets].to_vec();
    ents.resize(EQ_BYTES, 0);
    ents.extend_from_slice(&f[sets..sets + EQ_SET * h.sets]);
    ents.resize(EQ_DATA, 0);
    for k in 0..EQ_SET_N {
        // a set not stored (all zero) has no piece: its zeros are no index 0
        if ents[EQ_BYTES + EQ_SET * k..EQ_BYTES + EQ_SET * (k + 1)].iter().all(|&b| b == 0) {
            continue;
        }
        for x in 0..7 {
            let o = EQ_BYTES + EQ_SET * k + EQ_SET_IDX + 2 * x;
            let b = rd16(&ents, o) as usize;
            if b < EQBOX_N && moved.get(b).is_some_and(|&j| j != NONE) {
                wr16(&mut ents, o, moved[b]);
            }
        }
    }
    let mut st = Stats::default();
    let mut o = sets + EQ_SET * h.sets;
    while o < h.used {
        let (at, m) = (rd32(f, o + 4) as usize, rd16(f, o + 8) as usize);
        let (orig, van) = (&f[o + 10..o + 10 + m], &f[o + 10 + m..o + 10 + 2 * m]);
        o += 10 + 2 * m;
        if slot[at..at + m] == *orig {
            continue;
        }
        if slot[at..at + m] != *van {
            st.kept += 1;
            continue;
        }
        slot[at..at + m].copy_from_slice(orig);
        st.placed += 1;
    }
    Some((st, ents))
}

/// Which pair file a load takes (`files` = `_eq0`, `_eq1`, None: no file) and where the next write goes: the valid
/// files of the slot's link, the one GU's slot names, else the newest (tools/modsave.py eq_pick).
pub fn eq_pick(slot: &[u8], files: [Option<&[u8]>; 2]) -> EqPick {
    let (l, name) = (link(slot), eq_name(slot));
    let mut bad = false;
    let hd: Vec<Option<EqHeader>> = files
        .iter()
        .map(|f| {
            let h = f.and_then(eq_parse);
            bad |= f.is_some() && h.is_none();
            h.filter(|h| l.is_some_and(|l| l.id == h.link))
        })
        .collect();
    let seq = |i: usize| hd[i].map_or(0, |h| h.seq);
    let exact = (0..2).find(|&i| hd[i].is_some() && name != 0 && seq(i) == name);
    let mut pick = exact;
    for i in (0..2).filter(|&i| exact.is_none() && hd[i].is_some()) {
        if pick.is_none_or(|p| seq(i) > seq(p)) {
            pick = Some(i);
        }
    }
    let top = (0..2).filter(|&i| hd[i].is_some()).map(seq).fold(name, u32::max);
    if exact.is_none() && name != 0 && bad {
        return EqPick { pick: None, to: 0, seq: top + 1, leftover: false, blocked: true };
    }
    let to = pick.map_or(0, |p| 1 - p);
    let leftover = pick.is_some_and(|p| hd[to].is_some() && seq(to) > seq(p));
    EqPick { pick, to, seq: top + 1, leftover, blocked: false }
}

/// A file ready to write: the bytes in use, then zeros up to `FILE_SIZE` (the size the game creates it at and never
/// grows: its write fails past the end).
pub fn padded(f: &[u8]) -> Vec<u8> {
    let mut v = f.to_vec();
    v.resize(FILE_SIZE.max(f.len()), 0);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    const Q: [Quest; 2] = [Quest { index: 1509, id: 10542 }, Quest { index: 40, id: 10501 }];

    /// a slot holding one of each kind (no game data: numbers only)
    pub(crate) fn synthetic() -> Vec<u8> {
        let mut s = vec![0u8; SLOT_SIZE];
        setbits(&mut s, BOX, 0, 12, 100); // a GU item
        setbits(&mut s, BOX, 12, 7, 5);
        setbits(&mut s, BOX, 19, 12, 2991); // an added item
        setbits(&mut s, BOX, 31, 7, 3);
        setbits(&mut s, POUCH, 19 * 4, 12, 2980);
        setbits(&mut s, POUCH, 19 * 4 + 12, 7, 1);
        wr16(&mut s, LOADOUTS + LOADOUT_ITEMS, 2995);
        wr16(&mut s, LOADOUTS + LOADOUT_ITEMS + 2, 2);
        let e = |t: u32, id: u32| {
            let mut e = [0u8; ENTRY];
            wr16(&mut e, 0, t);
            wr16(&mut e, 2, id);
            e
        };
        s[EQBOX..EQBOX + ENTRY].copy_from_slice(&e(7 + 4, 200)); // an added weapon, class 4
        s[EQBOX + ENTRY..EQBOX + 2 * ENTRY].copy_from_slice(&e(7 + 4, 3)); // a GU weapon of the class
        let mut h = e(1, 1300); // an added head
        wr16(&mut h, 6, 2890); // an added jewel
        s[EQBOX + 2 * ENTRY..EQBOX + 3 * ENTRY].copy_from_slice(&h);
        let mut c = e(2, 40); // a GU chest with a jewel of each
        wr16(&mut c, 6, 2891);
        wr16(&mut c, 8, 1500);
        s[EQBOX + 3 * ENTRY..EQBOX + 4 * ENTRY].copy_from_slice(&c);
        for k in 0..7 {
            wr16(&mut s, WORN + 2 * k, NONE);
        }
        wr16(&mut s, WORN, 0);
        wr16(&mut s, WORN + 2, 2);
        wr16(&mut s, WORN + 4, 3);
        s[WEAPON_CLASS[0]] = 4;
        s[WEAPON_CLASS[1]] = 4;
        wr16(&mut s, MYSETS + 0x30, 0);
        setbit(&mut s, OBTAINED, 2991, true);
        setbit(&mut s, OBTAINED, 2992, true);
        setbit(&mut s, 0x4D5F, 1300, true);
        setbit(&mut s, QUEST_MAPS[0], 1509, true);
        setbit(&mut s, QUEST_MAPS[0], 40, true);
        setbit(&mut s, QUEST_MAPS[0], 39, true); // a GU quest
        s[RESERVED + 0x3900 - 0x3684..RESERVED + 0x3900 - 0x3684 + 4].copy_from_slice(b"MH4S");
        wr16(&mut s, TALLIES[0].0 + 2 * 106, 7);
        wr16(&mut s, CARD_HISTORY + 6, 10542);
        s[CARD_HISTORY + 8] = 1;
        s
    }

    #[test]
    fn split_then_merge_gives_the_slot_back_byte_for_byte() {
        let orig = synthetic();
        let mut s = orig.clone();
        let (f, left) = split(&mut s, None, &Q, 0x1234_5679, 1, &[], FILE_SIZE, true).unwrap();
        assert_eq!(left, 0);
        assert!(!holds_added(&s, &Q), "nothing of the mod's left in GU's slot");
        assert_eq!(link(&s), Some(Link { id: 0x1234_5679, generation: 1, state: SPLIT }));
        assert_eq!(rd16(&s, WORN), 1, "the hunter holds the GU weapon of the class");
        assert!(getbit(&s, QUEST_MAPS[0], 39) && !getbit(&s, QUEST_MAPS[0], 1509));
        let h = parse(&f).unwrap();
        assert_eq!((h.used, h.link, h.generation), (f.len(), 0x1234_5679, 1));
        // the compute-only split writes the same records and leaves the slot alone
        let mut t = orig.clone();
        let (g, _) = split(&mut t, None, &Q, 0x1234_5679, 1, &[], FILE_SIZE, false).unwrap();
        assert_eq!(t, orig);
        assert_eq!((&g[..12], &g[16..24], &g[32..]), (&f[..12], &f[16..24], &f[32..]));
        let (st, aside, _) = merge(&mut s, &f, &Q).unwrap();
        assert!(st.exact && aside.is_empty() && st.moved == 0 && st.kept == 0, "{st:?}");
        s[RESERVED..RESERVED + LINK_N].fill(0);
        assert!(s == orig, "merge(split(x)) == x");
    }

    #[test]
    fn a_careful_merge_moves_what_found_its_place_taken() {
        let mut s = synthetic();
        let (f, _) = split(&mut s, None, &Q, 7, 1, &[], FILE_SIZE, true).unwrap();
        // without the mod: a GU item where the added one was, a GU piece in the added head's entry
        setbits(&mut s, BOX, 19, 12, 101);
        setbits(&mut s, BOX, 31, 7, 1);
        s[EQBOX + 2 * ENTRY] = 3;
        let (st, aside, _) = merge(&mut s, &f, &Q).unwrap();
        assert!(!st.exact && st.moved == 2 && aside.is_empty(), "{st:?}");
        assert_eq!(getbits(&s, BOX, 19, 12), 101, "GU's item kept");
        assert_eq!(getbits(&s, BOX, 19 * 2, 12), 2991, "the added item in the next free place");
        assert_eq!(rd16(&s, EQBOX + 4 * ENTRY + 2), 1300, "the head in the first empty entry");
        assert_eq!(rd16(&s, WORN + 2), 4, "and the worn head follows it");
    }

    #[test]
    fn damaged_files_are_refused_and_unknown_kinds_kept() {
        let mut s = synthetic();
        let (mut f, _) = split(&mut s, None, &Q, 7, 1, &[], FILE_SIZE, true).unwrap();
        assert!(parse(&f[..f.len() - 1]).is_none(), "cut short");
        let mut g = f.clone();
        g[40] ^= 1;
        assert!(parse(&g).is_none(), "check word");
        assert!(merge(&mut s.clone(), &g, &Q).is_none());
        // an unknown kind (10) appended: kept aside, and written back by the next split
        f.extend([10, 0, 2, 0, 0xAB, 0xCD]);
        let n = f.len() as u32;
        wr32(&mut f, 8, n);
        let c = fnv(&f[16..], fnv(&f[..12], BASIS));
        wr32(&mut f, 12, c);
        let (st, aside, _) = merge(&mut s, &f, &Q).unwrap();
        assert_eq!((st.aside, &aside[..]), (1, &[10u8, 0, 2, 0, 0xAB, 0xCD][..]));
        let (f2, _) = split(&mut s, None, &Q, 7, 2, &aside, FILE_SIZE, true).unwrap();
        assert!(f2.ends_with(&[7, 0, 6, 0, 10, 0, 2, 0, 0xAB, 0xCD]));
    }

    #[test]
    fn a_tiny_budget_leaves_the_rest_in_the_slot() {
        let orig = synthetic();
        let mut s = orig.clone();
        let (f, left) = split(&mut s, None, &Q, 7, 1, &[], HEADER + 30, true).unwrap();
        assert!(f.len() <= HEADER + 30 && left > 0);
        assert!(holds_added(&s, &Q), "what the budget left is still in the slot");
        merge(&mut s, &f, &Q).unwrap();
        s[RESERVED..RESERVED + LINK_N].fill(0);
        assert!(s == orig);
    }

    #[test]
    fn the_item_box_extension_round_trips_and_survives_a_weapon_it_cannot_swap() {
        let mut ext = vec![0u8; EXT_BYTES];
        wr16(&mut ext, 0, 100);
        wr16(&mut ext, 2, 99);
        wr16(&mut ext, 4 * (EXT_N - 1), 2991);
        wr16(&mut ext, 4 * (EXT_N - 1) + 2, 7);
        let orig = synthetic();
        let mut s = orig.clone();
        let (f, _) = split(&mut s, Some(&ext), &Q, 7, 1, &[], FILE_SIZE, true).unwrap();
        assert_eq!((rd16(&f, 4), f[HEADER]), (VERSION_EXT, K_EXT), "version 2, the record first");
        let (_, aside, back) = merge(&mut s, &f, &Q).unwrap();
        assert!(aside.is_empty() && back == ext);
        // a file without it: version 1, the extension comes back empty
        let (f1, _) = split(&mut orig.clone(), None, &Q, 7, 1, &[], FILE_SIZE, true).unwrap();
        assert_eq!(rd16(&f1, 4), 1);
        assert!(merge(&mut orig.clone(), &f1, &Q).unwrap().2.iter().all(|&b| b == 0));
        // the worn added weapon with neither a GU weapon nor an empty entry: only the extension leaves the slot
        let mut w = orig.clone();
        w[EQBOX + ENTRY..EQBOX + 2 * ENTRY].fill(0);
        for j in 1..EQBOX_N {
            if !any(&w[EQBOX + ENTRY * j..EQBOX + ENTRY * (j + 1)]) {
                wr16(&mut w, EQBOX + ENTRY * j, 1);
                wr16(&mut w, EQBOX + ENTRY * j + 2, 10);
            }
        }
        assert!(split(&mut w.clone(), None, &Q, 7, 1, &[], FILE_SIZE, true).is_none());
        let mut g = w.clone();
        let (f, _) = split(&mut g, Some(&ext), &Q, 7, 1, &[], FILE_SIZE, true).unwrap();
        assert_eq!(records(&f, f.len()).iter().map(|r| r.0).collect::<Vec<_>>(), [K_EXT]);
        g[RESERVED..RESERVED + LINK_N].fill(0);
        assert!(g == w, "everything else stays in GU's slot");
    }

    #[test]
    fn the_equipment_pair_leaves_no_index_past_1999_and_comes_back() {
        let mut ents = vec![0u8; EQ_BYTES];
        wr16(&mut ents, ENTRY * 500, 7 + 4); // entry 2500: a weapon of class 4
        wr16(&mut ents, ENTRY * 500 + 2, 30);
        let orig = synthetic();
        let mut s = orig.clone();
        wr16(&mut s, WORN, 2500);
        wr16(&mut s, MYSETS + 0x30 + 2, 2600);
        let packed = s.clone();
        let f = eq_split(&mut s, Some(&ents), 7, 3, true);
        assert_eq!((rd16(&s, WORN), rd16(&s, MYSETS + 0x30 + 2)), (1, NONE), "the GU weapon of the class, none");
        assert_eq!(eq_name(&s), 3);
        let (mf, _) = split(&mut s, None, &Q, 7, 1, &[], FILE_SIZE, true).unwrap();
        assert_eq!(eq_name(&s), 3, "the main split keeps the name");
        let (mst, _, _) = merge(&mut s, &mf, &Q).unwrap();
        let (st, back) = eq_merge(&mut s, &f, &mst.gear_moved).unwrap();
        assert!(back[..EQ_BYTES] == ents[..] && !any(&back[EQ_BYTES..]) && st.kept == 0);
        assert_eq!((rd16(&f, 4), eq_parse(&f).unwrap().sets), (1, 0), "no set: version 1, as before the sets");
        s[RESERVED..RESERVED + LINK_N].copy_from_slice(&packed[RESERVED..RESERVED + LINK_N]);
        assert!(s == packed, "merge(split) == the slot as packed");
        let p = eq_pick(&s, [Some(&f), None]);
        assert_eq!((p.pick, p.to, p.seq), (None, 0, 1), "the link record put back: unlinked, nothing taken");
    }

    #[test]
    fn my_sets_past_39_round_trip_in_the_pair() {
        let mut ents = vec![0u8; EQ_DATA];
        wr16(&mut ents, ENTRY * 500, 7 + 4);
        wr16(&mut ents, ENTRY * 500 + 2, 30);
        // set 46: a name, pieces 2500, 3, 2700 (the rest none), the second piece's decorations; set 200: piece 1
        let set = |k: usize| EQ_BYTES + EQ_SET * k;
        ents[set(5)..set(5) + 6].copy_from_slice(b"Set 46");
        for (x, b) in [2500, 3, 2700, NONE, NONE, NONE, NONE].into_iter().enumerate() {
            wr16(&mut ents, set(5) + EQ_SET_IDX + 2 * x, b);
        }
        wr16(&mut ents, set(5) + EQ_SET_DECO + 6, 2890);
        wr16(&mut ents, set(5) + EQ_SET_DECO + 8, 5);
        ents[set(EQ_SET_N - 1)..set(EQ_SET_N - 1) + 7].copy_from_slice(b"Set 200");
        wr16(&mut ents, set(EQ_SET_N - 1) + EQ_SET_IDX, 1);
        for k in 1..7 {
            wr16(&mut ents, set(EQ_SET_N - 1) + EQ_SET_IDX + 2 * k, NONE);
        }
        let orig = synthetic();
        let mut s = orig.clone();
        let f = eq_split(&mut s, Some(&ents), 7, 3, true);
        let h = eq_parse(&f).unwrap();
        assert_eq!((rd16(&f, 4), h.n, h.sets, f.len()), (2, 501, EQ_SET_N, HEADER + ENTRY * 501 + EQ_SET_BYTES));
        let (st, back) = eq_merge(&mut s.clone(), &f, &[]).unwrap();
        assert!(back == ents && st.kept == 0);
        // the main merge put entry 3 back at 9: the set follows it; 2700 is no index of GU's box
        let mut moved = vec![NONE; EQBOX_N];
        moved[3] = 9;
        let back = eq_merge(&mut s.clone(), &f, &moved).unwrap().1;
        assert_eq!((rd16(&back, set(5) + EQ_SET_IDX + 2), rd16(&back, set(5) + EQ_SET_IDX + 4)), (9, 2700));
        // the last set alone: stored up to it, the ones before as zeros
        let mut last = vec![0u8; EQ_DATA];
        last[set(EQ_SET_N - 1)..].copy_from_slice(&ents[set(EQ_SET_N - 1)..]);
        let g = eq_split(&mut orig.clone(), Some(&last), 7, 3, false);
        assert_eq!(eq_parse(&g).unwrap().sets, EQ_SET_N);
        assert!(eq_merge(&mut orig.clone(), &g, &[]).unwrap().1 == last);
        // a version-1 file with sets, and version 3: refused
        for v in [1, 3] {
            let mut b = f.clone();
            wr16(&mut b, 4, v);
            let c = fnv(&b[16..], fnv(&b[..12], BASIS));
            wr32(&mut b, 12, c);
            assert!(eq_parse(&b).is_none(), "version {v}");
        }
    }
}
