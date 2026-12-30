//! Whole character slots: copy, swap, delete, export and import.
//!
//! A slot is self-contained (docs/11-save-map.md, "File layout"): the three slots share
//! one layout at a fixed stride, and making a character in game wrote only its own slot
//! and the slot-use byte (CONFIRMED with two new characters). So a slot's bytes moved to
//! another slot, or to another save, are that character there. Copy, swap, delete (the
//! slot-use byte and `LAST_PLAYED`) and import of an editor character file (the same write
//! as a copy) are CONFIRMED in game (2026-10-10); import of an MHXX character stays
//! DERIVED.

use crate::character;
use crate::save::{DE_EQ, DE_LEN, DE_SETS, LAST_PLAYED, SLOT_SIZE, Save};
use crate::sets;
use std::fmt;

/// Bytes of a slot: the stride's last byte is alignment, and slot 3 ends before it.
pub const LEN: usize = SLOT_SIZE - 1;
/// Start of an exported character file, then the slot's `LEN` bytes, then the character's
/// Definitive Edition room (`DE_LEN` bytes) when it holds anything: without it the file is
/// the one earlier versions wrote and read.
pub const MAGIC: &[u8; 8] = b"MHGUCHR1";

/// A file that is not an exported character.
#[derive(Debug, PartialEq, Eq)]
pub struct NotACharacter;

impl fmt::Display for NotACharacter {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "not a character exported by this editor")
    }
}

impl std::error::Error for NotACharacter {}

/// Why `import` took nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum ImportError {
    NotACharacter,
    /// The character has Definitive Edition item box slots (2300..), equipment (2000..) or
    /// My Sets (40..) this save cannot hold (`Save::de_box`, `Save::de_eq`): no room for
    /// them, and its worn gear and My Sets would point at nothing.
    NoRoom,
}

/// A slot no character was made in, as the game writes it (tools/empty_slot.py).
pub fn empty() -> Vec<u8> {
    let v = miniz_oxide::inflate::decompress_to_vec_zlib(include_bytes!("../../../data/empty-slot.zlib")).expect("empty-slot.zlib is a zlib stream");
    assert_eq!(v.len(), LEN, "empty-slot.zlib holds one slot");
    v
}

fn bytes(s: &Save, slot: usize) -> Vec<u8> {
    s.get(s.base(slot), LEN).to_vec()
}

/// The character's Definitive Edition room (`Save::de_room`): it follows the character.
fn room(s: &Save, slot: usize) -> Vec<u8> {
    s.get(s.de_room(s.base(slot)), DE_LEN).to_vec()
}

fn set_room(s: &mut Save, slot: usize, b: &[u8]) {
    s.put(s.de_room(s.base(slot)), b);
}

/// The character of `from` also in `to`, over what `to` held.
pub fn copy(s: &mut Save, from: usize, to: usize) {
    if from != to {
        let (b, r) = (bytes(s, from), room(s, from));
        s.put(s.base(to), &b);
        set_room(s, to, &r);
        s.set_slot_used(to, s.slot_used(from));
    }
}

/// The two slots trade places; the slot played last follows its character.
pub fn swap(s: &mut Save, a: usize, b: usize) {
    if a == b {
        return;
    }
    let (x, y) = (bytes(s, a), bytes(s, b));
    let (rx, ry) = (room(s, a), room(s, b));
    let (ua, ub) = (s.slot_used(a), s.slot_used(b));
    s.put(s.base(a), &y);
    s.put(s.base(b), &x);
    set_room(s, a, &ry);
    set_room(s, b, &rx);
    s.set_slot_used(a, ub);
    s.set_slot_used(b, ua);
    let last = s.u8(LAST_PLAYED) as usize;
    if last == a || last == b {
        s.set_u8(LAST_PLAYED, (a + b - last) as u8);
    }
}

/// The slot as one never used: no character, the game's initial bytes. The slot played
/// last moves to the first slot still in use.
pub fn delete(s: &mut Save, slot: usize) {
    s.put(s.base(slot), &empty());
    set_room(s, slot, &[0; DE_LEN]);
    s.set_slot_used(slot, false);
    if s.u8(LAST_PLAYED) as usize == slot {
        let first = (0..3).find(|&k| s.slot_used(k)).unwrap_or(0);
        s.set_u8(LAST_PLAYED, first as u8);
    }
}

/// Whether a room holds item box slots, and equipment or My Sets. The mod names each set it
/// saves: an unused one is nothing held.
fn held(room: &[u8]) -> (bool, bool) {
    let any = |b: &[u8]| b.iter().any(|&x| x != 0);
    let (eq, set) = room[DE_EQ..].split_at(DE_SETS - DE_EQ);
    (any(&room[..DE_EQ]), any(eq) || set.chunks(sets::MY_SET).any(sets::record_used))
}

/// The character of `slot` as a file.
pub fn export(s: &Save, slot: usize) -> Vec<u8> {
    let r = room(s, slot);
    let r = if held(&r) == (false, false) { &[] } else { r.as_slice() };
    [MAGIC.as_slice(), s.get(s.base(slot), LEN), r].concat()
}

/// The slot bytes of a file made by `export`, and its Definitive Edition room if it has one.
fn body(file: &[u8]) -> Result<(&[u8], Option<&[u8]>), NotACharacter> {
    let b = file.strip_prefix(MAGIC.as_slice()).ok_or(NotACharacter)?;
    match b.len() {
        LEN => Ok((b, None)),
        // a room from before the mod's My Sets ends at them
        n if n == LEN + DE_LEN || n == LEN + DE_SETS => Ok((&b[..LEN], Some(&b[LEN..]))),
        _ => Err(NotACharacter),
    }
}

/// The name of the character in a file made by `export`.
pub fn name_of(file: &[u8]) -> Result<String, NotACharacter> {
    let n = &body(file)?.0[character::PLAYER_NAME..character::PLAYER_NAME + character::NAME_LEN];
    let end = n.iter().position(|&c| c == 0).unwrap_or(n.len());
    Ok(String::from_utf8_lossy(&n[..end]).into_owned())
}

/// Whether `import` takes the file into this save.
pub fn importable(s: &Save, file: &[u8]) -> Result<(), ImportError> {
    let (_, room) = body(file).map_err(|_| ImportError::NotACharacter)?;
    let (item_box, equipment) = room.map_or((false, false), held);
    if (item_box && !s.de_box()) || (equipment && !s.de_eq()) { Err(ImportError::NoRoom) } else { Ok(()) }
}

/// A file made by `export` becomes the character of `slot`, over what it held.
pub fn import(s: &mut Save, slot: usize, file: &[u8]) -> Result<(), ImportError> {
    importable(s, file)?;
    let (b, room) = body(file).map_err(|_| ImportError::NotACharacter)?;
    put(s, slot, b);
    if let Some(r) = room {
        set_room(s, slot, r);
    }
    Ok(())
}

/// The slot bytes `b` (`LEN`, as `export` or `mhxx::Mhxx::character` give them) become
/// the character of `slot`; what the character before held in Definitive Edition's room goes.
pub fn put(s: &mut Save, slot: usize, b: &[u8]) {
    assert_eq!(b.len(), LEN, "one slot");
    s.put(s.base(slot), b);
    set_room(s, slot, &[0; DE_LEN]);
    s.set_slot_used(slot, true);
}

/// The bytes of `slot`, `LEN` of them.
pub fn get(s: &Save, slot: usize) -> &[u8] {
    s.get(s.base(slot), LEN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::blank;

    /// Slots 1 and 2 in use, each marked at its start and end.
    fn two() -> Save {
        let mut s = blank();
        for k in 0..2 {
            s.set_slot_used(k, true);
            s.set_u8(s.base(k), 10 + k as u8);
            s.set_u8(s.base(k) + LEN - 1, 20 + k as u8);
            s.set_u8(s.de_room(s.base(k)) + DE_LEN - 1, 30 + k as u8);
        }
        s.set_u8(LAST_PLAYED, 1);
        s
    }

    #[test]
    fn copy_takes_every_byte_and_the_use_byte() {
        let mut s = two();
        copy(&mut s, 0, 2);
        assert!(s.slot_used(2));
        assert_eq!(s.get(s.base(2), LEN), s.get(s.base(0), LEN));
        assert_eq!(s.u8(s.de_room(s.base(2)) + DE_LEN - 1), 30, "Definitive Edition's room follows");
        // slot 3's last byte is the file's last slot byte, and the zero tail stays
        assert_eq!(s.u8(s.base(2) + LEN), 0);
    }

    #[test]
    fn swap_moves_the_last_played_slot_with_its_character() {
        let mut s = two();
        swap(&mut s, 1, 2);
        assert_eq!((s.slot_used(1), s.slot_used(2)), (false, true));
        assert_eq!((s.u8(s.base(2)), s.u8(s.base(2) + LEN - 1)), (11, 21));
        assert_eq!((s.u8(s.de_room(s.base(1)) + DE_LEN - 1), s.u8(s.de_room(s.base(2)) + DE_LEN - 1)), (0, 31));
        assert_eq!(s.u8(s.base(1)), 0);
        assert_eq!(s.u8(LAST_PLAYED), 2);
    }

    #[test]
    fn delete_writes_the_empty_slot() {
        let mut s = two();
        delete(&mut s, 1);
        assert!(!s.slot_used(1));
        assert_eq!(s.get(s.base(1), LEN), empty().as_slice());
        assert_eq!(s.u8(LAST_PLAYED), 0);
        // slot 1 untouched
        assert_eq!(s.u8(s.base(0)), 10);
    }

    #[test]
    fn export_import_round_trip() {
        let mut s = two();
        set_room(&mut s, 1, &[0; DE_LEN]);
        s.set_str(s.base(1) + character::PLAYER_NAME, character::NAME_LEN, "Scrimas2");
        let f = export(&s, 1);
        assert_eq!(name_of(&f).as_deref(), Ok("Scrimas2"));
        assert_eq!(f.len(), MAGIC.len() + LEN, "no room: the file earlier versions read");
        import(&mut s, 2, &f).unwrap();
        assert!(s.slot_used(2));
        assert_eq!(s.get(s.base(2), LEN), s.get(s.base(1), LEN));
        assert_eq!(import(&mut s, 2, &f[..100]), Err(ImportError::NotACharacter));
        assert_eq!(import(&mut s, 2, &[b"XXXXXXXX".as_slice(), &f[8..]].concat()), Err(ImportError::NotACharacter));
    }

    #[test]
    fn a_definitive_edition_character_takes_its_room_along_where_it_fits() {
        let mut s = two();
        s.set_u8(s.de_room(s.base(1)), 7);
        let f = export(&s, 1);
        assert_eq!(f.len(), MAGIC.len() + LEN + DE_LEN);
        // slot 2's room holds box slots (its first byte) and equipment (its last)
        assert_eq!(import(&mut s, 2, &f), Err(ImportError::NoRoom), "no Definitive Edition files");
        assert!(!s.slot_used(2), "nothing written");
        s.set_de(true, false);
        assert_eq!(import(&mut s, 2, &f), Err(ImportError::NoRoom), "a Switch save: no room for equipment");
        s.set_de(true, true);
        import(&mut s, 2, &f).unwrap();
        assert_eq!(room(&s, 2), room(&s, 1));
        assert_eq!(name_of(&f).map(|_| ()), Ok(()));
        // a file from before the mod's My Sets
        import(&mut s, 2, &f[..MAGIC.len() + LEN + DE_SETS]).unwrap();
        assert_eq!(room(&s, 2)[..DE_SETS], room(&s, 1)[..DE_SETS]);
        assert!(room(&s, 2)[DE_SETS..].iter().all(|&b| b == 0));
    }

    #[test]
    fn unused_definitive_edition_sets_are_no_reason_to_refuse_a_character() {
        let mut s = two();
        s.set_de(true, true);
        set_room(&mut s, 1, &[0; DE_LEN]);
        let b = s.base(1);
        for k in sets::MY_SETS_N..sets::DE_MY_SETS_N {
            sets::clear_my_set(&mut s, b, k);
        }
        assert_eq!(export(&s, 1).len(), MAGIC.len() + LEN, "the file every save takes");
        sets::set_my_set_piece(&mut s, b, 50, 0, Some(3));
        let f = export(&s, 1);
        s.set_de(false, false);
        assert_eq!(import(&mut s, 2, &f), Err(ImportError::NoRoom));
    }
}
