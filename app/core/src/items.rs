//! Item box, pouch and loadouts (docs/11-save-map.md; tools/items.py).
//!
//! A box or pouch slot is 19 bits of an LSB-first bit stream: item ID (12 bits), then
//! count (7 bits). ID 0 = empty.

use crate::save::{DE_EXT, Save};

pub const BOX: usize = 0x278;
pub const BOX_N: usize = 2300;
/// MHGU Definitive Edition's box (its 4.0.1, notes/item-box.md): slots 2300.. are in the mod's file, kept in the
/// character's Definitive Edition room (`Save::de_room`).
pub const DE_BOX_N: usize = BOX_N + crate::modsave::EXT_N;
pub const POUCH: usize = 0x27BF;
pub const POUCH_N: usize = 32;
pub const LOADOUTS: usize = 0x17CF;
pub const LOADOUT_N: usize = 24;
pub const LOADOUT_SZ: usize = 170;
pub const LOADOUT_NAME: usize = 42;
pub const LOADOUT_ITEMS: usize = 32;
pub const MAX_ID: u16 = 0xFFF;
pub const MAX_COUNT: u8 = 99;
/// Items obtained, bit = item ID (sItem `+0x9c`, 94 x u32; CONFIRMED by the save
/// timeline). The game sets a bit when the item first enters the box or pouch, for IDs
/// 1-2990 (`0x1943d4`). The Smithy, the Palico smithy, the shop, the Trader and the talk
/// conditions read it: a Smithy entry needs its key materials obtained, and material
/// names show only once obtained (`0x6fa928`, `0x6ffd40`).
pub const OBTAINED: usize = 0x22497;
pub const OBTAINED_MAX_ID: u16 = 2990;
/// MHGU Definitive Edition's items past GU's last (2991 and up): the mod's hooks keep their
/// obtained bits in the same map up to 3007, and from 3008 at the start of its part of the
/// reserved block (sUserInfo `+0x3700`, the mod's module/items.c). CONFIRMED in game
/// (2026-11-29, MHGU PC Recomp, Definitive Edition 3.1.1): items 2985 and 3024-3057 put in
/// the box with their bits set were known to the Smithy.
const OBTAINED_EXT: usize = 0x513A;
const OBTAINED_EXT_FIRST: u16 = 3008;

/// Where item `id`'s obtained bit is: (offset, bit).
fn obtained_at(id: u16) -> Option<(usize, usize)> {
    match id {
        1..OBTAINED_EXT_FIRST => Some((OBTAINED, id as usize)),
        OBTAINED_EXT_FIRST..=MAX_ID => Some((OBTAINED_EXT, (id - OBTAINED_EXT_FIRST) as usize)),
        _ => None,
    }
}

pub fn obtained(s: &Save, base: usize, id: u16) -> bool {
    obtained_at(id).is_some_and(|(o, b)| s.bit(base + o, b))
}

pub fn set_obtained(s: &mut Save, base: usize, id: u16, v: bool) {
    if let Some((o, b)) = obtained_at(id) {
        s.set_bit(base + o, b, v);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stack {
    pub id: u16,
    pub count: u8,
}

impl Stack {
    pub fn is_empty(&self) -> bool {
        self.id == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    Box,
    Pouch,
}

impl Store {
    fn at(self) -> usize {
        match self {
            Store::Box => BOX,
            Store::Pouch => POUCH,
        }
    }
    // the number of slots of a store, never empty
    #[allow(clippy::len_without_is_empty)]
    pub fn len(self, s: &Save) -> usize {
        match self {
            Store::Box if s.de_box() => DE_BOX_N,
            Store::Box => BOX_N,
            Store::Pouch => POUCH_N,
        }
    }
}

/// Where box slot `i` past GU's last is: {u16 item ID, u16 count} in the Definitive Edition room.
pub fn de_slot(s: &Save, base: usize, i: usize) -> usize {
    s.de_room(base) + DE_EXT + 4 * (i - BOX_N)
}

pub fn get(s: &Save, base: usize, store: Store, i: usize) -> Stack {
    assert!(i < store.len(s));
    if store == Store::Box && i >= BOX_N {
        let o = de_slot(s, base, i);
        return Stack { id: s.u16(o), count: s.u16(o + 2) as u8 };
    }
    let off = store.at();
    Stack { id: s.bits(base + off, 19 * i, 12) as u16, count: s.bits(base + off, 19 * i + 12, 7) as u8 }
}

pub fn set(s: &mut Save, base: usize, store: Store, i: usize, st: Stack) {
    assert!(i < store.len(s));
    // an ID that does not fit the 12-bit field would become another item: empty instead
    let st = if st.id == 0 || st.id > MAX_ID || st.count == 0 { Stack::default() } else { st };
    if store == Store::Box && i >= BOX_N {
        let o = de_slot(s, base, i);
        s.set_u16(o, st.id);
        s.set_u16(o + 2, st.count.min(MAX_COUNT) as u16);
        return;
    }
    let off = store.at();
    s.set_bits(base + off, 19 * i, 12, st.id as u32);
    s.set_bits(base + off, 19 * i + 12, 7, st.count.min(MAX_COUNT) as u32);
}

pub fn all(s: &Save, base: usize, store: Store) -> Vec<Stack> {
    (0..store.len(s)).map(|i| get(s, base, store, i)).collect()
}

pub fn set_all(s: &mut Save, base: usize, store: Store, v: &[Stack]) {
    for i in 0..store.len(s) {
        set(s, base, store, i, v.get(i).copied().unwrap_or_default());
    }
}

/// Merge stacks of the same item and move used slots to the front, sorted by item ID.
/// Returns the new slot list. Box: stacks of up to 99, overflow kept as extra stacks
/// while slots remain. Pouch: one stack per item of at most `max(id)` (its carry limit);
/// the excess is dropped.
pub fn compact(v: &[Stack], sort: bool, store: Store, max: impl Fn(u16) -> u8) -> Vec<Stack> {
    let mut order: Vec<u16> = vec![];
    let mut totals: std::collections::HashMap<u16, u32> = Default::default();
    for st in v.iter().filter(|s| !s.is_empty()) {
        if !totals.contains_key(&st.id) {
            order.push(st.id);
        }
        *totals.entry(st.id).or_default() += st.count as u32;
    }
    if sort {
        order.sort_unstable();
    }
    let mut out = vec![];
    for id in order {
        let m = max(id).clamp(1, MAX_COUNT) as u32;
        let mut t = if store == Store::Pouch { totals[&id].min(m) } else { totals[&id] };
        while t > 0 && out.len() < v.len() {
            let c = t.min(m);
            out.push(Stack { id, count: c as u8 });
            t -= c;
        }
    }
    out.resize(v.len(), Stack::default());
    out
}

/// The Fill box dialog's categories (data/item-fill.csv, tools/item_fill.py), in the
/// order its tabs list them. DERIVED: an editor grouping; the items the game never keeps
/// in the box (supply, quest, appraised and carried items) are in none.
pub const FILL: [&str; 23] = [
    "low", "high", "g", "hyper", "deviant", "ore", "bone", "plant", "bug", "fish", "heal", "tool", "food", "ammo", "coating", "extract", "deco1", "deco2",
    "deco3", "scrap", "ticket", "trade", "other",
];

/// Put one stack of `count` of each item of `ids` that the box does not hold yet into its
/// empty slots, from the first, in the order given; marks each one obtained, as the game
/// does when an item first enters the box. Stops when the box is full. Returns how many
/// were put in. CONFIRMED in game (2026-11-29, Fill box).
pub fn fill(s: &mut Save, base: usize, ids: &[u16], count: u8) -> usize {
    let v = all(s, base, Store::Box);
    let held: std::collections::HashSet<u16> = v.iter().map(|x| x.id).collect();
    let mut empty = v.iter().enumerate().filter(|(_, x)| x.is_empty()).map(|(i, _)| i);
    let mut seen = std::collections::HashSet::new();
    let mut n = 0;
    for &id in ids.iter().filter(|&&id| id != 0 && !held.contains(&id)) {
        if !seen.insert(id) {
            continue;
        }
        let Some(i) = empty.next() else { break };
        set(s, base, Store::Box, i, Stack { id, count: count.clamp(1, MAX_COUNT) });
        set_obtained(s, base, id, true);
        n += 1;
    }
    n
}

#[derive(Debug, Clone, PartialEq)]
pub struct Loadout {
    pub name: String,
    pub items: Vec<(u16, u16)>,
}

fn loadout_at(base: usize, k: usize) -> usize {
    assert!(k < LOADOUT_N, "loadout {k} out of range");
    base + LOADOUTS + LOADOUT_SZ * k
}

pub fn loadout(s: &Save, base: usize, k: usize) -> Loadout {
    let o = loadout_at(base, k);
    Loadout {
        name: s.str(o, LOADOUT_NAME),
        items: (0..LOADOUT_ITEMS).map(|j| (s.u16(o + LOADOUT_NAME + 4 * j), s.u16(o + LOADOUT_NAME + 4 * j + 2))).collect(),
    }
}

pub fn set_loadout(s: &mut Save, base: usize, k: usize, l: &Loadout) {
    let o = loadout_at(base, k);
    s.set_str(o, LOADOUT_NAME, &l.name);
    for j in 0..LOADOUT_ITEMS {
        let (id, c) = l.items.get(j).copied().unwrap_or((0, 0));
        let (id, c) = if id == 0 || id > MAX_ID || c == 0 { (0, 0) } else { (id, c.min(MAX_COUNT as u16)) };
        s.set_u16(o + LOADOUT_NAME + 4 * j, id);
        s.set_u16(o + LOADOUT_NAME + 4 * j + 2, c);
    }
}

/// MHGU Definitive Edition's Wystones (module/wystone_ui.c): the two slots of its Manage
/// Wystones menu, in the reserved block (sUserInfo `+0x3694`; the mod's split keeps them in its
/// file): each slot's type, 0 none. From its 5.0.0 (the Wystone rework, notes/WYSTONES.md) a
/// stone has no level: 1 Brace, 2 Element, 3 Force, 4 Drive (items 3071-3074), then 5 Focus ..
/// 15 Overdrive (items 3101-3111, module/wystone.h order); 4.x's level bytes after the types
/// are no longer read. From its 6.0.0 the Prowler has a pair of its own at `+0x3698`, picked in
/// the Palico Board. Slots 0-1 are the hunter's, 2-3 the Prowler's. CONFIRMED in game
/// (2026-12-22).
pub const WYSTONES: usize = 0x50CE;
pub const WYSTONE_TYPES: u8 = 15;
pub const WYSTONE_SLOTS: usize = 4;

/// Slot `k`'s byte: the Prowler's pair follows the hunter's two unread level bytes.
fn wystone_at(k: usize) -> usize {
    WYSTONES + k + 2 * (k / 2)
}

/// The item of the stone of type `t` (module/wystone.c wystone_item).
pub fn wystone_item(t: u8) -> u16 {
    if t <= 4 { 3070 + t as u16 } else { 3096 + t as u16 }
}

/// Slot `k`'s stone type; None for no stone, as the mod reads any other value.
pub fn wystone(s: &Save, base: usize, k: usize) -> Option<u8> {
    let t = s.u8(base + wystone_at(k));
    (1..=WYSTONE_TYPES).contains(&t).then_some(t)
}

/// Whether slot `k` may take a stone of type `t`: not while the other slot of its pair holds
/// that type (the mod's menu takes a type once).
pub fn wystone_allowed(s: &Save, base: usize, k: usize, t: u8) -> bool {
    wystone(s, base, k ^ 1) != Some(t)
}

/// Slot `k` takes stone `v` (None: no stone); false, nothing written, for a type the other
/// slot of its pair holds.
pub fn set_wystone(s: &mut Save, base: usize, k: usize, v: Option<u8>) -> bool {
    v.is_none_or(|t| wystone_allowed(s, base, k, t)) && {
        s.set_u8(base + wystone_at(k), v.unwrap_or(0));
        true
    }
}

/// Loadout `from` moves to place `to`, the loadouts between shifting one place.
pub fn move_loadout(s: &mut Save, base: usize, from: usize, to: usize) {
    assert!(from < LOADOUT_N && to < LOADOUT_N, "loadout {from} -> {to}");
    s.move_record(base + LOADOUTS, LOADOUT_SZ, from, to);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{SLOT1_BASE, blank};

    #[test]
    fn slots_pack_at_the_field_limits() {
        let mut s = blank();
        set(&mut s, SLOT1_BASE, Store::Box, 1, Stack { id: MAX_ID, count: 127 });
        assert_eq!(get(&s, SLOT1_BASE, Store::Box, 1), Stack { id: MAX_ID, count: MAX_COUNT });
        assert_eq!(get(&s, SLOT1_BASE, Store::Box, 0), Stack::default());
        assert_eq!(get(&s, SLOT1_BASE, Store::Box, 2), Stack::default());
        // too big for 12 bits: the slot is emptied, not turned into item ID & 0xFFF
        set(&mut s, SLOT1_BASE, Store::Box, 1, Stack { id: MAX_ID + 2, count: 5 });
        assert_eq!(get(&s, SLOT1_BASE, Store::Box, 1), Stack::default());
        set(&mut s, SLOT1_BASE, Store::Pouch, POUCH_N - 1, Stack { id: 7, count: 3 });
        assert_eq!(all(&s, SLOT1_BASE, Store::Box).iter().filter(|x| !x.is_empty()).count(), 0, "pouch apart from the box");
    }

    #[test]
    fn moving_a_loadout_keeps_its_items() {
        let mut s = blank();
        let l = Loadout { name: "Capture".into(), items: vec![(5, 2)] };
        set_loadout(&mut s, SLOT1_BASE, 1, &l);
        move_loadout(&mut s, SLOT1_BASE, 1, LOADOUT_N - 1);
        let r = loadout(&s, SLOT1_BASE, LOADOUT_N - 1);
        assert_eq!((r.name.as_str(), r.items[0]), ("Capture", (5, 2)));
        assert_eq!(loadout(&s, SLOT1_BASE, 1), loadout(&blank(), SLOT1_BASE, 2), "the next one moved up");
    }

    #[test]
    fn loadout_round_trip_and_bounds() {
        let mut s = blank();
        let l = Loadout { name: "Hunt".into(), items: vec![(1, 5), (0x1000, 3), (2, 200)] };
        set_loadout(&mut s, SLOT1_BASE, LOADOUT_N - 1, &l);
        let r = loadout(&s, SLOT1_BASE, LOADOUT_N - 1);
        assert_eq!(r.name, "Hunt");
        assert_eq!(&r.items[..3], &[(1, 5), (0, 0), (2, 99)]);
        assert_eq!(get(&s, SLOT1_BASE, Store::Pouch, 0), Stack::default(), "the last loadout ends before the pouch");
        assert!(std::panic::catch_unwind(|| loadout(&blank(), SLOT1_BASE, LOADOUT_N)).is_err());
    }

    #[test]
    fn fill_takes_empty_slots_and_skips_held_items() {
        let mut s = blank();
        set(&mut s, SLOT1_BASE, Store::Box, 0, Stack { id: 7, count: 1 });
        set(&mut s, SLOT1_BASE, Store::Box, 2, Stack { id: 9, count: 3 });
        assert_eq!(fill(&mut s, SLOT1_BASE, &[7, 12, 12, 0, 30], 99), 2);
        let v = all(&s, SLOT1_BASE, Store::Box);
        assert_eq!(&v[..4], &[Stack { id: 7, count: 1 }, Stack { id: 12, count: 99 }, Stack { id: 9, count: 3 }, Stack { id: 30, count: 99 }]);
        assert!(obtained(&s, SLOT1_BASE, 12) && obtained(&s, SLOT1_BASE, 30) && !obtained(&s, SLOT1_BASE, 7));
        // a full box takes nothing more
        let ids: Vec<u16> = (100..100 + BOX_N as u16).collect();
        assert_eq!(fill(&mut s, SLOT1_BASE, &ids, 1), BOX_N - 4);
        assert_eq!(fill(&mut s, SLOT1_BASE, &[5], 1), 0);
    }

    #[test]
    fn the_definitive_edition_box_goes_past_gus_last_slot_in_the_characters_room() {
        let mut s = blank();
        assert_eq!(Store::Box.len(&s), BOX_N);
        s.set_de(true, false);
        assert_eq!(Store::Box.len(&s), DE_BOX_N);
        let file = s.bytes().to_vec();
        set(&mut s, SLOT1_BASE, Store::Box, BOX_N + 1, Stack { id: 3071, count: 5 });
        assert_eq!(s.bytes(), &file[..], "GU's file never holds those slots");
        let o = s.de_room(SLOT1_BASE) + 4;
        assert_eq!((s.u16(o), s.u16(o + 2)), (3071, 5), "u16 ID, u16 count, as the mod's extension");
        assert_eq!(get(&s, SLOT1_BASE, Store::Box, BOX_N + 1), Stack { id: 3071, count: 5 });
        assert_eq!(get(&s, s.base(1), Store::Box, BOX_N + 1), Stack::default(), "each character has its own");
    }

    #[test]
    fn the_mods_items_get_their_obtained_bit_where_its_hooks_keep_it() {
        let mut s = blank();
        set_obtained(&mut s, SLOT1_BASE, 3000, true);
        set_obtained(&mut s, SLOT1_BASE, 3050, true);
        assert!(s.bit(SLOT1_BASE + OBTAINED, 3000), "up to 3007: GU's map");
        assert!(s.bit(SLOT1_BASE + 0x513A, 3050 - 3008), "from 3008: the reserved block's +0x3700");
        assert!(obtained(&s, SLOT1_BASE, 3050) && !obtained(&s, SLOT1_BASE, 3051));
    }

    #[test]
    fn a_wystone_type_goes_in_one_slot() {
        let mut s = blank();
        assert!(set_wystone(&mut s, SLOT1_BASE, 0, Some(15)));
        assert!(!set_wystone(&mut s, SLOT1_BASE, 1, Some(15)), "Overdrive is in slot 1");
        assert!(set_wystone(&mut s, SLOT1_BASE, 1, Some(1)));
        assert_eq!((s.u8(SLOT1_BASE + WYSTONES), s.u8(SLOT1_BASE + WYSTONES + 1)), (15, 1), "sUserInfo +0x3694 / +0x3695");
        assert!(set_wystone(&mut s, SLOT1_BASE, 0, None));
        assert_eq!((wystone(&s, SLOT1_BASE, 0), wystone(&s, SLOT1_BASE, 1)), (None, Some(1)));
        assert_eq!((wystone_item(4), wystone_item(5), wystone_item(15)), (3074, 3101, 3111), "Drive, Focus, Overdrive");
        // the Prowler's pair: its own, at +0x3698 / +0x3699
        assert!(set_wystone(&mut s, SLOT1_BASE, 2, Some(1)), "Brace in the hunter's pair only");
        assert!(!set_wystone(&mut s, SLOT1_BASE, 3, Some(1)));
        assert!(set_wystone(&mut s, SLOT1_BASE, 3, Some(7)));
        assert_eq!((s.u8(SLOT1_BASE + WYSTONES + 4), s.u8(SLOT1_BASE + WYSTONES + 5)), (1, 7), "sUserInfo +0x3698 / +0x3699");
        assert_eq!(s.u8(SLOT1_BASE + WYSTONES + 2), 0, "4.x's level bytes untouched");
    }

    #[test]
    fn compact_merges_and_sorts() {
        let v = [Stack { id: 5, count: 60 }, Stack::default(), Stack { id: 2, count: 1 }, Stack { id: 5, count: 60 }];
        let c = compact(&v, true, Store::Box, |_| MAX_COUNT);
        assert_eq!(c, vec![Stack { id: 2, count: 1 }, Stack { id: 5, count: 99 }, Stack { id: 5, count: 21 }, Stack::default()]);
    }

    #[test]
    fn compact_pouch_keeps_one_stack_at_carry_limit() {
        let v = [Stack { id: 29, count: 2 }, Stack { id: 10, count: 8 }, Stack { id: 10, count: 7 }, Stack::default()];
        let c = compact(&v, true, Store::Pouch, |id| if id == 29 { 1 } else { 10 });
        assert_eq!(c, vec![Stack { id: 10, count: 10 }, Stack { id: 29, count: 1 }, Stack::default(), Stack::default()]);
    }
}
