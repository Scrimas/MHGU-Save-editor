//! MHGU Definitive Edition's own save files. From its core 3.0.0 the mod
//! (github.com/Scrimas/MHGU-Definitive-Edition) keeps everything it adds to a character in a file of its own,
//! `mhgu_de_<slot>.bin` beside `system`, so GU's files hold vanilla data only (that repo's notes/mod-save-format.md).
//! The game merges a character's file in when it loads the character and splits it out again at each save: `open`
//! shows every character as the game sees it, `write` splits it out again as the mod's installer does (modsave.rs is
//! a copy of its code).
//!
//! From its 4.0.1 the file also holds the item box's slots 2300..4599 (the extension record), and from 4.0.2, off a
//! Switch, the equipment box's entries 2000..3999 live in a pair of files per character, `mhgu_de_<slot>_eq0.bin` and
//! `_eq1.bin`, written alternately; from 6.1.0 with My Sets 40..199. Both are kept in the character's Definitive
//! Edition room of the `Save` (`Save::de_room`), never in GU's bytes; `open` fills it, `write` gives it back to the
//! splits.
//!
//! The mod's quest list (the list entries that are its own) comes with each of its releases: the caller passes the
//! one it knows (the editor's asset pack: the release its names come from), and both the merge and the split use it, as
//! the game does: its quests' cleared and seen bits show at their list slots (the Quests page edits them), and a hunt of
//! them on the Guild Card leaves GU's slot too. A quest of another release goes back to the file untouched. Quest bits
//! never make a save the mod's: some of its quests reuse list slots of GU event quests, which a player without the mod
//! clears too.

use crate::equipment::{self, Kind, Owner};
use crate::items::{self, Store};
use crate::modsave as ms;
use crate::save::{DE_EQ, DE_EXT, DE_LEN, Error, Save};
use crate::store::{self, Copies, Location};
use std::fs;
use std::path::{Path, PathBuf};

/// The file of character `slot` (0-2).
pub fn file_name(slot: usize) -> String {
    format!("mhgu_de_{}.bin", slot + 1)
}

/// File `w` (0, 1) of character `slot`'s equipment pair.
pub fn eq_file_name(slot: usize, w: usize) -> String {
    format!("mhgu_de_{}_eq{w}.bin", slot + 1)
}

/// Every file of the mod's beside a save: the main files, then each character's pair.
pub fn names() -> Vec<String> {
    (0..3).map(file_name).chain((0..3).flat_map(|k| (0..2).map(move |w| eq_file_name(k, w)))).collect()
}

/// The mod's part of one character of the open save.
#[derive(Clone, Debug, Default)]
pub struct Char {
    /// the header of its file beside the opened one
    header: Option<ms::Header>,
    /// a file is there but damaged or from a newer release of the mod (or its pair can't be told apart): never merged
    /// nor written
    pub damaged: bool,
    /// the file was merged into the open save (the game would merge it)
    pub merged: bool,
    /// GU's slot held the mod's things when opened (a save from before core 3.0.0, or one whose file write failed)
    pub held: bool,
    /// the character links to a file that is not beside the opened one: what it holds does not show
    pub missing: bool,
    /// the merge's records without a place: the next file gets them back
    aside: Vec<u8>,
    /// the equipment pair as the game reads it (None: not read, a Switch's save): which file it takes and where the
    /// next write goes, and both files as on disk
    eq_pick: Option<ms::EqPick>,
    eq_files: [Option<Vec<u8>>; 2],
}

#[derive(Clone, Debug, Default)]
pub struct ModFiles {
    pub chars: [Char; 3],
    /// No file can be created beside the save (an Android pick): a character without one is written as it is, and
    /// the game splits it at its next save.
    pub no_new_files: bool,
    /// the mod's quest list the files are split by
    quests: Vec<ms::Quest>,
}

impl ModFiles {
    /// Whether the save is one of the mod's: a character has a file, or holds the mod's things.
    pub fn active(&self) -> bool {
        self.chars.iter().any(|c| c.header.is_some() || c.damaged || c.held || c.missing || c.eq_files.iter().any(Option::is_some))
    }

    /// Whether a write splits character `k` into its file, `held` = it holds the mod's things.
    fn writes(&self, k: usize, held: bool) -> bool {
        let c = &self.chars[k];
        !c.damaged && (c.merged || held) && (c.header.is_some() || !self.no_new_files)
    }
}

/// How many items, armor sets, weapons of each class, Palico weapons and Palico armors GU has.
const ITEMS: u16 = 2977;
const ARMOR: u16 = 1287;
const WEAPONS: [u16; 15] = [137, 129, 132, 127, 109, 0, 110, 127, 110, 115, 108, 126, 112, 83, 81];
const PALICO_WEAPONS: u16 = 509;
const PALICO_ARMOR: u16 = 527;
/// GU's unused decoration items, the mod's first ones.
const DECOS: std::ops::RangeInclusive<u16> = 2889..=2899;
/// Bytes of the block GU leaves empty (`ms::RESERVED`), the link to the character's file first.
const RESERVED_N: usize = 3444;

/// Whether a character holds something only the mod adds: an item or a piece past GU's own, or data in the block GU
/// leaves empty. A split moves more to its file (`ms::holds_added`), which says nothing about the mod: marks of GU's
/// own tables (the Smithy's lists, items obtained), the hunts of its dummy monsters, which save tools fill, and MHXX's
/// collaboration items and gear, which GU has without a name and an imported MHXX character brings along.
fn holds_the_mods(s: &Save, base: usize) -> bool {
    let item = |id: u16| id >= ITEMS || DECOS.contains(&id);
    let piece = |o: Owner, i: usize| {
        let e = equipment::get(s, base, o, i);
        let added = match e.kind() {
            Kind::Weapon(c) => e.id() >= WEAPONS[c as usize],
            k if k.is_armor() => e.id() >= ARMOR || e.transmog() >= ARMOR,
            Kind::Other(22) => e.id() >= PALICO_WEAPONS,
            Kind::Other(23 | 24) => e.id() >= PALICO_ARMOR,
            _ => false,
        };
        added || (o == Owner::Hunter && e.decos().into_iter().any(item))
    };
    s.get(base + ms::RESERVED + ms::LINK_N, RESERVED_N - ms::LINK_N).iter().any(|&b| b != 0)
        || (0..items::BOX_N).any(|i| item(items::get(s, base, Store::Box, i).id))
        || (0..items::POUCH_N).any(|i| item(items::get(s, base, Store::Pouch, i).id))
        || (0..equipment::BOX_N).any(|i| piece(Owner::Hunter, i))
        || (0..equipment::PALICO_BOX_N).any(|i| piece(Owner::Palico, i))
}

/// `store::open`, with each character's file merged in when the game would merge it: the character links to it, or
/// has no link and holds the mod's things (a restored backup). A "full" character (its last file write failed) and
/// another character's file are not merged; one full with the item box's slots 2300.. in a file gets those back.
/// With `pair` (not a Switch's save: a Switch never reads it), each character's equipment pair is merged after its
/// file. The save gets the mod's room (`Save::set_de`) when it is one of the mod's.
pub fn open(path: &Path, quests: &[ms::Quest], pair: bool) -> Result<(Save, Location, Copies, ModFiles), Error> {
    let (mut save, loc, copies) = store::open(path)?;
    let dir = path.parent().unwrap_or(Path::new(""));
    let mut m = ModFiles { quests: quests.to_vec(), ..Default::default() };
    let read = |p: PathBuf| match fs::read(&p) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Error::File(p, e)),
    };
    for (k, c) in m.chars.iter_mut().enumerate() {
        if !save.slot_used(k) {
            continue;
        }
        let base = save.base(k);
        let room = save.de_room(base);
        let raw = save.get(base, ms::SLOT_SIZE).to_vec();
        c.held = holds_the_mods(&save, base);
        if pair {
            // picked on GU's slot as on disk (the mod's savefile.c eq_read)
            c.eq_files = [read(dir.join(eq_file_name(k, 0)))?, read(dir.join(eq_file_name(k, 1)))?];
            let pick = ms::eq_pick(&raw, [c.eq_files[0].as_deref(), c.eq_files[1].as_deref()]);
            if pick.blocked {
                c.damaged = true;
                continue;
            }
            c.eq_pick = Some(pick);
        }
        let mut slot = raw.clone();
        // where the merge put the box's pieces back: My Sets 40.. follow them, as the merge makes sets 0..39
        let mut moved = vec![];
        match read(dir.join(file_name(k)))? {
            None => c.missing = ms::link(&raw).is_some_and(|l| l.state == ms::SPLIT),
            Some(b) => {
                let Some(h) = ms::parse(&b) else {
                    c.damaged = true;
                    continue;
                };
                let take = match ms::link(&raw) {
                    Some(l) => l.state == ms::SPLIT && l.id == h.link,
                    // the game's own rule
                    None => ms::holds_added(&raw, &[]),
                };
                if take {
                    let (stats, aside, ext) = ms::merge(&mut slot, &b, &m.quests).expect("parsed");
                    moved = stats.gear_moved;
                    save.put(room + DE_EXT, &ext);
                    c.merged = true;
                    c.aside = aside;
                } else if ms::link(&raw).is_some_and(|l| l.state == ms::FULL_EXT && l.id == h.link && l.generation == h.generation) {
                    // full: GU's slot holds everything but the item box's slots 2300.., which only that file holds
                    save.put(room + DE_EXT, &ms::merge(&mut raw.clone(), &b, &[]).expect("parsed").2);
                }
                c.header = Some(h);
            }
        }
        if let Some(w) = c.eq_pick.and_then(|p| p.pick) {
            let (_, eq) = ms::eq_merge(&mut slot, c.eq_files[w].as_deref().expect("picked"), &moved).expect("picked");
            save.put(room + DE_EQ, &eq);
        }
        save.put(base, &slot);
    }
    save.set_de(m.active(), m.active() && pair);
    save.commit();
    Ok((save, loc, copies, m))
}

/// The folders holding the copies of a save (Ryujinx `0/` and `1/`, else the file's own folder).
fn copy_dirs(loc: &Location) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = loc.copies.iter().filter_map(|p| p.parent().map(Path::to_path_buf)).collect();
    v.dedup();
    v
}

/// The link and generation of each character's next file: its own link, else its file's (a restored backup), else a
/// new one. Characters sharing a link (one copied over another slot) leave it to the one whose file has it, else to
/// the first: the others get a new one, so that no two files claim the same character.
fn links(save: &Save, m: &ModFiles) -> [(u32, u32); 3] {
    let own: Vec<Option<ms::Link>> = (0..3).map(|k| if save.slot_used(k) { ms::link(save.get(save.base(k), ms::SLOT_SIZE)) } else { None }).collect();
    let has = |j: usize, id: u32| m.chars[j].header.is_some_and(|h| h.link == id);
    std::array::from_fn(|k| {
        let c = &m.chars[k];
        let mut id = own[k].map_or(0, |l| l.id);
        let sharing: Vec<usize> = (0..3).filter(|&j| id != 0 && own[j].is_some_and(|l| l.id == id)).collect();
        if sharing.len() > 1 && sharing.iter().copied().find(|&j| has(j, id)).unwrap_or(sharing[0]) != k {
            id = 0;
        }
        if id == 0 && own[k].is_none() && c.merged {
            id = c.header.map_or(0, |h| h.link);
        }
        if id == 0 {
            use std::hash::{BuildHasher, Hasher};
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_usize(k);
            id = h.finish() as u32 | 1;
        }
        (id, own[k].map_or(0, |l| l.generation).max(c.header.map_or(0, |h| h.generation)) + 1)
    })
}

/// Writes the save as the game leaves it: every character whose file was merged, or that holds the mod's things, is
/// split into its file, written into every copy's folder before GU's files (`store::write_all`; the mod's files are
/// put back when that fails). The equipment pair's split comes first, as in the game: its file goes to the one not
/// taken, only when its content changed (or that file is a leftover newer than the one taken); else GU's slot names
/// the file taken. A character whose file is damaged is written as it is, its files left alone; so is one without a
/// file when `no_new_files`. `save` keeps every character merged. Returns the files written and, of them, the mod
/// files that did not exist before (they have to travel with the save from now on).
pub fn write(save: &mut Save, loc: &mut Location, m: &mut ModFiles) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Error> {
    if let Some(p) = store::changed_on_disk(loc) {
        return Err(Error::ChangedOnDisk(p));
    }
    let mut out = save.clone();
    // (character, file name, bytes), written in this order before GU's file
    let mut files: Vec<(usize, String, Vec<u8>)> = vec![];
    let links = links(save, m);
    for k in (0..3).filter(|&k| save.slot_used(k)) {
        let c = &m.chars[k];
        let base = save.base(k);
        let room = save.get(save.de_room(base), DE_LEN);
        let (ext, eq) = (&room[DE_EXT..DE_EQ], &room[DE_EQ..]);
        let mut slot = save.get(base, ms::SLOT_SIZE).to_vec();
        // a character whose file is elsewhere keeps it as it is: a new one here would stand in for it
        let pair_or_room = !c.missing && (room.iter().any(|&b| b != 0) || c.eq_files.iter().any(Option::is_some));
        let held = c.merged || holds_the_mods(save, base) || pair_or_room;
        if !m.writes(k, held) {
            continue;
        }
        let (id, generation) = links[k];
        if let Some(pick) = c.eq_pick {
            let taken = pick.pick.and_then(|w| c.eq_files[w].as_deref()).map(|t| (t, ms::eq_parse(t).expect("picked"))).filter(|(_, h)| h.link == id);
            let file = ms::eq_split(&mut slot, Some(eq), id, pick.seq, false);
            if taken.is_some() || file.len() > ms::HEADER {
                let name = match taken {
                    Some((t, h)) if t[24..h.used] == file[24..] && !pick.leftover => h.seq,
                    _ => {
                        let n = eq_file_name(k, pick.to);
                        if m.no_new_files && c.eq_files[pick.to].is_none() {
                            let why = std::io::Error::new(std::io::ErrorKind::NotFound, "this equipment file of Definitive Edition was not picked");
                            return Err(Error::File(PathBuf::from(n), why));
                        }
                        let mut b = file;
                        // created at the size the game writes into
                        b.resize(ms::EQ_FILE_SIZE, 0);
                        files.push((k, n, b));
                        pick.seq
                    }
                };
                ms::eq_split(&mut slot, Some(eq), id, name, true);
            }
        }
        match ms::split(&mut slot, Some(ext), &m.quests, id, generation, &c.aside, ms::FILE_SIZE, true) {
            // padded: the game created the file at that size and never grows it
            Some((f, _)) => files.push((k, file_name(k), ms::padded(&f))),
            // the hunter holds an added weapon and the box has no vanilla weapon or empty entry to swap in: GU's slot
            // keeps everything and says so, its file stays as it is (the game does the same)
            None => ms::set_link(&mut slot, ms::Link { id, generation, state: ms::FULL }),
        }
        out.put(base, &slot);
    }
    let mut was: Vec<(PathBuf, Option<Vec<u8>>)> = vec![];
    let undo = |was: &[(PathBuf, Option<Vec<u8>>)]| {
        for (p, b) in was {
            let _ = match b {
                Some(b) => fs::write(p, b),
                None => fs::remove_file(p),
            };
        }
    };
    for d in copy_dirs(loc) {
        for (_, n, f) in &files {
            let p = d.join(n);
            let tmp = p.with_extension("mhgu-editor-tmp");
            was.push((p.clone(), fs::read(&p).ok()));
            if let Err(e) = fs::write(&tmp, f).and_then(|_| fs::rename(&tmp, &p)) {
                let _ = fs::remove_file(&tmp);
                undo(&was);
                return Err(Error::File(p, e));
            }
        }
    }
    let mut written = match store::write_all(&mut out, loc) {
        Ok(w) => w,
        Err(e) => {
            undo(&was);
            return Err(e);
        }
    };
    save.commit();
    for (k, n, f) in files {
        let c = &mut m.chars[k];
        match (0..2).find(|&w| n == eq_file_name(k, w)) {
            Some(w) => c.eq_files[w] = Some(f),
            None => {
                c.header = ms::parse(&f);
                c.merged = true;
            }
        }
    }
    // the next write goes to the other file of each pair, as after the game's save
    for k in (0..3).filter(|&k| out.slot_used(k)) {
        let c = &mut m.chars[k];
        if c.eq_pick.is_some() {
            c.eq_pick = Some(ms::eq_pick(out.get(out.base(k), ms::SLOT_SIZE), [c.eq_files[0].as_deref(), c.eq_files[1].as_deref()]));
        }
    }
    let created = was.iter().filter(|(_, b)| b.is_none()).map(|(p, _)| p.clone()).collect();
    written.extend(was.into_iter().map(|(p, _)| p));
    Ok((written, created))
}

/// `store::snapshot`, the mod's files of each copy beside GU's (`0/mhgu_de_1.bin` ...).
pub fn snapshot(loc: &Location, dest_root: &Path, stamp: &str) -> std::io::Result<PathBuf> {
    let dest = store::snapshot(loc, dest_root, stamp)?;
    for (from, to) in pairs(loc, &dest) {
        if from.is_file() {
            fs::copy(&from, &to)?;
        }
    }
    Ok(dest)
}

/// `store::restore`, then the mod's files the snapshot holds. Returns the files restored.
pub fn restore(loc: &Location, snap: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut done = store::restore(loc, snap)?;
    for (to, from) in pairs(loc, snap) {
        if from.is_file() {
            fs::copy(&from, &to).map_err(|e| Error::File(to.clone(), e))?;
            done.push(to);
        }
    }
    Ok(done)
}

/// Each place a mod file can have beside a copy of the save, and its place in snapshot `snap` (beside that copy's
/// own: `0/`, `1/`, or the snapshot's folder).
fn pairs(loc: &Location, snap: &Path) -> Vec<(PathBuf, PathBuf)> {
    let mut v = vec![];
    for d in copy_dirs(loc) {
        let to = match &loc.save_dir {
            Some(s) => snap.join(d.strip_prefix(s).unwrap_or(Path::new(""))),
            None => snap.to_path_buf(),
        };
        v.extend(names().into_iter().map(|n| (d.join(&n), to.join(&n))));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::Entry;
    use crate::items::Stack;
    use crate::sets;

    const ADDED: Stack = Stack { id: 2991, count: 3 };

    /// A save folder (`0/`, `1/`) whose character 1 holds an added item in box slot 1; with `split`, as the mod
    /// leaves it: GU's slot without the item, linked to `mhgu_de_1.bin` (link 7) in both folders.
    fn folder(name: &str, split: bool) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mhgu-mod-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut v = vec![0u8; crate::save::FILE_SIZE];
        v[0x34..0x40].copy_from_slice(&[0x78, 0xCC, 0x18, 0, 0x3C, 0xC5, 0x2A, 0, 0x00, 0xBE, 0x3C, 0]);
        let mut s = Save::from_bytes(v).unwrap();
        s.set_slot_used(0, true);
        let base = s.base(0);
        items::set(&mut s, base, Store::Box, 1, ADDED);
        let mut file = None;
        if split {
            let mut slot = s.get(base, ms::SLOT_SIZE).to_vec();
            file = ms::split(&mut slot, None, &[], 7, 1, &[], ms::FILE_SIZE, true).map(|(f, _)| ms::padded(&f));
            s.put(base, &slot);
        }
        for c in ["0", "1"] {
            fs::create_dir_all(dir.join(c)).unwrap();
            for f in store::FILES {
                fs::write(dir.join(c).join(f), s.bytes()).unwrap();
            }
            if let Some(f) = &file {
                fs::write(dir.join(c).join(file_name(0)), f).unwrap();
            }
        }
        dir
    }

    fn on_disk(dir: &Path, c: &str) -> Save {
        Save::from_bytes(fs::read(dir.join(c).join("system")).unwrap()).unwrap()
    }

    #[test]
    fn a_split_character_opens_merged_and_is_split_again_on_write() {
        let dir = folder("split", true);
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], true).unwrap();
        let base = s.base(0);
        assert!(m.chars[0].merged && m.active());
        assert_eq!(items::get(&s, base, Store::Box, 1), ADDED, "the mod's item shows");
        let snap = snapshot(&loc, &dir.join("snap"), "t").unwrap();
        assert!(snap.join("1").join(file_name(0)).is_file());
        items::set(&mut s, base, Store::Box, 0, Stack { id: 100, count: 5 });
        write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(items::get(&s, base, Store::Box, 1), ADDED, "still merged after the write");
        for c in ["0", "1"] {
            let gu = on_disk(&dir, c);
            assert_eq!(items::get(&gu, base, Store::Box, 0), Stack { id: 100, count: 5 });
            assert_eq!(items::get(&gu, base, Store::Box, 1), Stack::default(), "{c}: GU's slot stays vanilla");
            let f = fs::read(dir.join(c).join(file_name(0))).unwrap();
            assert_eq!(f.len(), ms::FILE_SIZE);
            let h = ms::parse(&f).unwrap();
            assert_eq!((h.link, h.generation), (7, 2));
            let mut slot = gu.get(base, ms::SLOT_SIZE).to_vec();
            assert!(ms::merge(&mut slot, &f, &[]).unwrap().0.exact, "{c}: the game merges it as it was left");
        }
        restore(&loc, &snap).unwrap();
        assert_eq!(ms::parse(&fs::read(dir.join("1").join(file_name(0))).unwrap()).unwrap().generation, 1, "restored");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_character_holding_the_mods_things_without_a_file_is_split_on_write() {
        let dir = folder("held", false);
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], true).unwrap();
        let base = s.base(0);
        assert!(m.chars[0].held && !m.chars[0].merged && m.active());
        let (_, created) = write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(created, [dir.join("0").join(file_name(0)), dir.join("1").join(file_name(0))], "new files are named");
        for c in ["0", "1"] {
            let gu = on_disk(&dir, c);
            assert_eq!(items::get(&gu, base, Store::Box, 1), Stack::default(), "{c}");
            let l = ms::link(gu.get(base, ms::SLOT_SIZE)).unwrap();
            assert_eq!(l.state, ms::SPLIT);
            assert_eq!(ms::parse(&fs::read(dir.join(c).join(file_name(0))).unwrap()).unwrap().link, l.id);
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_copied_character_gets_a_file_and_link_of_its_own() {
        let dir = folder("copy", true);
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], true).unwrap();
        let (b0, b1) = (s.base(0), s.base(1));
        let slot = s.get(b0, ms::SLOT_SIZE).to_vec();
        s.put(b1, &slot);
        s.set_slot_used(1, true);
        write(&mut s, &mut loc, &mut m).unwrap();
        let gu = on_disk(&dir, "0");
        let (l0, l1) = (ms::link(gu.get(b0, ms::SLOT_SIZE)).unwrap(), ms::link(gu.get(b1, ms::SLOT_SIZE)).unwrap());
        assert_eq!(l0.id, 7, "the original keeps its link");
        assert_ne!(l1.id, 7);
        assert_eq!(ms::parse(&fs::read(dir.join("0").join(file_name(1))).unwrap()).unwrap().link, l1.id);
        assert_eq!(items::get(&gu, b1, Store::Box, 1), Stack::default(), "the copy's item is in its own file");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_mods_quests_in_the_card_history_go_to_its_file() {
        const CARD_HISTORY_QUEST: usize = 0xC7AD5 + 6;
        let q = [ms::Quest { index: 1509, id: 11491 }];
        let dir = folder("quests", true);
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &q, true).unwrap();
        let base = s.base(0);
        // a hunt of the mod's quest, as the game records it on the card, and the quest cleared
        s.set_u16(base + CARD_HISTORY_QUEST, 11491);
        s.set_bit(base + 0x2C77, 1509, true);
        write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(on_disk(&dir, "0").u16(base + CARD_HISTORY_QUEST), 0, "GU's slot holds no quest of the mod's");
        assert!(!on_disk(&dir, "0").bit(base + 0x2C77, 1509));
        assert_eq!(s.u16(base + CARD_HISTORY_QUEST), 11491, "the open save still shows it");
        let (s, ..) = open(&dir.join("0/system"), &q, true).unwrap();
        assert_eq!(s.u16(base + CARD_HISTORY_QUEST), 11491, "and it comes back from the file");
        assert!(s.bit(base + 0x2C77, 1509), "as does the cleared bit");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_save_without_the_mod_stays_one() {
        const CLEARED: usize = 0x2C77;
        // upgrades listed at the Smithy: row 143 of weapon class 14, row 2437 of armor
        const LISTED: [(usize, usize); 2] = [(0x45DF + 128 * 14, 143), (0x4D5F, 2437)];
        const DUMMY_HUNTS: usize = 0x5EA6 + 2 * 105;
        // what an imported MHXX character brings: a USJ ticket, the Star Knight sword, marked obtained
        const TICKET: Stack = Stack { id: 2905, count: 1 };
        let sword = Entry::new(Kind::Weapon(1), 100);
        let q = [ms::Quest { index: 1509, id: 11491 }];
        let dir = folder("vanilla", false);
        // no added item, a quest cleared at a list index the mod uses (as an event quest it shares one)
        for c in ["0", "1"] {
            let mut s = on_disk(&dir, c);
            let base = s.base(0);
            items::set(&mut s, base, Store::Box, 1, Stack::default());
            s.set_bit(base + CLEARED, 1509, true);
            for (at, bit) in LISTED {
                s.set_bit(base + at, bit, true);
            }
            s.set_u16(base + DUMMY_HUNTS, 5);
            items::set(&mut s, base, Store::Box, 2, TICKET);
            items::set_obtained(&mut s, base, TICKET.id, true);
            equipment::set(&mut s, base, Owner::Hunter, 3, &sword);
            for f in store::FILES {
                fs::write(dir.join(c).join(f), s.bytes()).unwrap();
            }
        }
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &q, true).unwrap();
        assert!(!m.active() && !s.de_box(), "not the mod's: nothing of it is offered");
        let (_, created) = write(&mut s, &mut loc, &mut m).unwrap();
        assert!(created.is_empty() && !dir.join("0").join(file_name(0)).exists());
        let gu = on_disk(&dir, "0");
        assert!(gu.bit(s.base(0) + CLEARED, 1509), "the quest stays cleared in GU's slot");
        assert!(LISTED.iter().all(|&(at, bit)| gu.bit(s.base(0) + at, bit)), "the upgrades stay listed");
        assert_eq!(items::get(&gu, s.base(0), Store::Box, 2), TICKET, "MHXX's items stay");
        assert_eq!(equipment::get(&gu, s.base(0), Owner::Hunter, 3), sword, "and its gear");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_damaged_file_is_neither_merged_nor_written() {
        let dir = folder("damaged", true);
        let p = dir.join("0").join(file_name(0));
        let mut f = fs::read(&p).unwrap();
        f[40] ^= 1;
        fs::write(&p, &f).unwrap();
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], true).unwrap();
        assert!(m.chars[0].damaged && !m.chars[0].merged);
        assert_eq!(items::get(&s, s.base(0), Store::Box, 1), Stack::default());
        write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(fs::read(&p).unwrap(), f, "left as it is");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_item_box_past_gus_last_slot_goes_to_the_file_and_back() {
        let dir = folder("ext", true);
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], true).unwrap();
        let base = s.base(0);
        assert!(s.de_box(), "the mod's save has its 4600 slots");
        items::set(&mut s, base, Store::Box, items::BOX_N + 5, Stack { id: 3071, count: 2 });
        write(&mut s, &mut loc, &mut m).unwrap();
        let f = fs::read(dir.join("0").join(file_name(0))).unwrap();
        assert_eq!(u16::from_le_bytes([f[4], f[5]]), 2, "a version 2 file: it holds the extension record");
        let (s, ..) = open(&dir.join("0/system"), &[], true).unwrap();
        assert_eq!(items::get(&s, base, Store::Box, items::BOX_N + 5), Stack { id: 3071, count: 2 });
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn equipment_past_gus_last_entry_goes_to_the_pair_written_only_when_changed() {
        let dir = folder("pair", true);
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], true).unwrap();
        let base = s.base(0);
        assert!(s.de_eq());
        let i = equipment::BOX_N + 3;
        equipment::set(&mut s, base, Owner::Hunter, i, &Entry::new(Kind::Weapon(1), 5));
        s.set_u16(base + equipment::WORN, i as u16);
        write(&mut s, &mut loc, &mut m).unwrap();
        let p0 = dir.join("0").join(eq_file_name(0, 0));
        assert_eq!(fs::read(&p0).unwrap().len(), ms::EQ_FILE_SIZE);
        let gu = on_disk(&dir, "0");
        assert!((gu.u16(base + equipment::WORN) as usize) < equipment::BOX_N, "GU's slot holds no index past its box");
        let snap = snapshot(&loc, &dir.join("snap"), "t").unwrap();
        assert!(snap.join("1").join(eq_file_name(0, 0)).is_file(), "snapshots keep the pair");
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], true).unwrap();
        assert_eq!(equipment::get(&s, base, Owner::Hunter, i).id(), 5);
        assert_eq!(s.u16(base + equipment::WORN) as usize, i, "worn again as the game merges it");
        let p1 = dir.join("0").join(eq_file_name(0, 1));
        write(&mut s, &mut loc, &mut m).unwrap();
        assert!(!p1.exists(), "nothing changed: the slot names the file it has");
        equipment::set(&mut s, base, Owner::Hunter, i + 1, &Entry::new(Kind::Weapon(1), 6));
        write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(ms::eq_parse(&fs::read(&p1).unwrap()).unwrap().seq, 2, "a change goes to the other file");
        let (s, ..) = open(&dir.join("0/system"), &[], true).unwrap();
        assert_eq!(equipment::get(&s, base, Owner::Hunter, i + 1).id(), 6);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn my_sets_past_gus_last_go_to_the_pair_and_follow_their_pieces() {
        let dir = folder("sets", true);
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], true).unwrap();
        let base = s.base(0);
        assert_eq!(sets::my_sets_n(&s, base), sets::MY_SETS_N, "a file from before the sets: 40");
        // as Definitive Edition 6.1.0 leaves the character: every set named
        for k in sets::MY_SETS_N..sets::DE_MY_SETS_N {
            sets::clear_my_set(&mut s, base, k);
        }
        assert_eq!(sets::my_sets_n(&s, base), sets::DE_MY_SETS_N);
        // entry 6, a piece of the mod's, in the last set
        equipment::set(&mut s, base, Owner::Hunter, 6, &Entry::new(Kind::Head, ARMOR + 1));
        let k = sets::DE_MY_SETS_N - 1;
        sets::set_my_set_piece(&mut s, base, k, 1, Some(6));
        write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(ms::eq_parse(&fs::read(dir.join("0").join(eq_file_name(0, 0))).unwrap()).unwrap().sets, ms::EQ_SET_N);
        // a player without the mod fills the entry its split left empty: the piece moves, the set with it
        for c in ["0", "1"] {
            let mut gu = on_disk(&dir, c);
            assert!(equipment::get(&gu, base, Owner::Hunter, 6).is_empty());
            equipment::set(&mut gu, base, Owner::Hunter, 6, &Entry::new(Kind::Head, 5));
            for f in store::FILES {
                fs::write(dir.join(c).join(f), gu.bytes()).unwrap();
            }
        }
        let (s, ..) = open(&dir.join("0/system"), &[], true).unwrap();
        let i = sets::my_set(&s, base, k).gear[1] as usize;
        assert_ne!(i, 6);
        assert_eq!(equipment::get(&s, base, Owner::Hunter, i).id(), ARMOR + 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_switch_save_never_reads_nor_writes_the_pair() {
        let dir = folder("switch", true);
        let p = dir.join("0").join(eq_file_name(0, 0));
        fs::write(&p, b"not read").unwrap();
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[], false).unwrap();
        assert!(s.de_box() && !s.de_eq() && !m.chars[0].damaged, "a Switch has the box, not the pair");
        write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"not read");
        fs::remove_dir_all(&dir).unwrap();
    }
}
