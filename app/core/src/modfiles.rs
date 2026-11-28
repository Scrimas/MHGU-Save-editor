//! MHGU Definitive Edition's own save files. From its core 3.0.0 the mod
//! (github.com/Scrimas/MHGU-Definitive-Edition) keeps everything it adds to a character in a file of its own,
//! `mhgu_de_<slot>.bin` beside `system`, so GU's files hold vanilla data only (that repo's notes/mod-save-format.md).
//! The game merges a character's file in when it loads the character and splits it out again at each save: `open`
//! shows every character as the game sees it, `write` splits it out again as the mod's installer does (modsave.rs is
//! a copy of its code).
//!
//! The mod's quest list (the list entries that are its own) comes with each of its releases: the caller passes the
//! one it knows (the editor's asset pack: the release its names come from), and only the split uses it, as the game
//! does, so that a hunt of the mod's quests on the Guild Card leaves GU's slot too. The merge goes without it: the
//! mod's quests never show among GU's (their records go back to the file untouched). Nor do quest bits make a save the
//! mod's: some of its quests reuse list slots of GU event quests, which a player without the mod clears too.

use crate::modsave as ms;
use crate::save::{Error, Save};
use crate::store::{self, Copies, Location};
use std::fs;
use std::path::{Path, PathBuf};

/// The file of character `slot` (0-2).
pub fn file_name(slot: usize) -> String {
    format!("mhgu_de_{}.bin", slot + 1)
}

/// The mod's part of one character of the open save.
#[derive(Clone, Debug, Default)]
pub struct Char {
    /// the header of its file beside the opened one
    header: Option<ms::Header>,
    /// a file is there but damaged or from a newer release of the mod: never merged nor written
    pub damaged: bool,
    /// the file was merged into the open save (the game would merge it)
    pub merged: bool,
    /// GU's slot held the mod's things when opened (a save from before core 3.0.0, or one whose file write failed)
    pub held: bool,
    /// the character links to a file that is not beside the opened one: what it holds does not show
    pub missing: bool,
    /// the merge's records without a place: the next file gets them back
    aside: Vec<u8>,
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
        self.chars.iter().any(|c| c.header.is_some() || c.damaged || c.held || c.missing)
    }

    /// Whether a write splits character `k` into its file, `held` = it holds the mod's things.
    fn writes(&self, k: usize, held: bool) -> bool {
        let c = &self.chars[k];
        !c.damaged && (c.merged || held) && (c.header.is_some() || !self.no_new_files)
    }
}

/// `store::open`, with each character's file merged in when the game would merge it: the character links to it, or
/// has no link and holds the mod's things (a restored backup). A "full" character (its last file write failed) and
/// another character's file are not merged.
pub fn open(path: &Path, quests: &[ms::Quest]) -> Result<(Save, Location, Copies, ModFiles), Error> {
    let (mut save, loc, copies) = store::open(path)?;
    let dir = path.parent().unwrap_or(Path::new(""));
    let mut m = ModFiles { quests: quests.to_vec(), ..Default::default() };
    for (k, c) in m.chars.iter_mut().enumerate() {
        if !save.slot_used(k) {
            continue;
        }
        let base = save.base(k);
        let mut slot = save.get(base, ms::SLOT_SIZE).to_vec();
        c.held = ms::holds_added(&slot, &[]);
        let p = dir.join(file_name(k));
        let b = match fs::read(&p) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                c.missing = ms::link(&slot).is_some_and(|l| l.state == ms::SPLIT);
                continue;
            }
            Err(e) => return Err(Error::File(p, e)),
        };
        let Some(h) = ms::parse(&b) else {
            c.damaged = true;
            continue;
        };
        let take = match ms::link(&slot) {
            Some(l) => l.state == ms::SPLIT && l.id == h.link,
            None => c.held,
        };
        if take {
            let (_, aside) = ms::merge(&mut slot, &b, &[]).expect("parsed");
            save.put(base, &slot);
            c.merged = true;
            c.aside = aside;
        }
        c.header = Some(h);
    }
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
/// put back when that fails). A character whose file is damaged is written as it is, its file left alone; so is one
/// without a file when `no_new_files`. `save` keeps every character merged. Returns the files written and, of them, the
/// mod files that did not exist before (they have to travel with the save from now on).
pub fn write(save: &mut Save, loc: &mut Location, m: &mut ModFiles) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Error> {
    if let Some(p) = store::changed_on_disk(loc) {
        return Err(Error::ChangedOnDisk(p));
    }
    let mut out = save.clone();
    let mut files = vec![];
    let links = links(save, m);
    for k in (0..3).filter(|&k| save.slot_used(k)) {
        let base = save.base(k);
        let mut slot = save.get(base, ms::SLOT_SIZE).to_vec();
        if !m.writes(k, m.chars[k].merged || ms::holds_added(&slot, &[])) {
            continue;
        }
        let (id, generation) = links[k];
        match ms::split(&mut slot, &m.quests, id, generation, &m.chars[k].aside, ms::FILE_SIZE, true) {
            Some((f, _)) => files.push((k, f)),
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
        for (k, f) in &files {
            let p = d.join(file_name(*k));
            let tmp = p.with_extension("mhgu-editor-tmp");
            was.push((p.clone(), fs::read(&p).ok()));
            // padded: the game created the file at that size and never grows it
            if let Err(e) = fs::write(&tmp, ms::padded(f)).and_then(|_| fs::rename(&tmp, &p)) {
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
    for (k, f) in &files {
        let c = &mut m.chars[*k];
        c.header = ms::parse(f);
        c.merged = true;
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
        v.extend((0..3).map(|k| (d.join(file_name(k)), to.join(file_name(k)))));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self, Stack, Store};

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
            file = ms::split(&mut slot, &[], 7, 1, &[], ms::FILE_SIZE, true).map(|(f, _)| ms::padded(&f));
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
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[]).unwrap();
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
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[]).unwrap();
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
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[]).unwrap();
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
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &q).unwrap();
        let base = s.base(0);
        // a hunt of the mod's quest, as the game records it on the card
        s.set_u16(base + CARD_HISTORY_QUEST, 11491);
        write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(on_disk(&dir, "0").u16(base + CARD_HISTORY_QUEST), 0, "GU's slot holds no quest of the mod's");
        assert_eq!(s.u16(base + CARD_HISTORY_QUEST), 11491, "the open save still shows it");
        let (s, ..) = open(&dir.join("0/system"), &q).unwrap();
        assert_eq!(s.u16(base + CARD_HISTORY_QUEST), 11491, "and it comes back from the file");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_save_without_the_mod_stays_one_with_a_cleared_quest_on_its_list() {
        const CLEARED: usize = 0x2C77;
        let q = [ms::Quest { index: 1509, id: 11491 }];
        let dir = folder("vanilla", false);
        // no added item, a quest cleared at a list index the mod uses (as an event quest it shares one)
        for c in ["0", "1"] {
            let mut s = on_disk(&dir, c);
            let base = s.base(0);
            items::set(&mut s, base, Store::Box, 1, Stack::default());
            s.set_bit(base + CLEARED, 1509, true);
            for f in store::FILES {
                fs::write(dir.join(c).join(f), s.bytes()).unwrap();
            }
        }
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &q).unwrap();
        assert!(!m.active(), "not the mod's: nothing of it is offered");
        let (_, created) = write(&mut s, &mut loc, &mut m).unwrap();
        assert!(created.is_empty() && !dir.join("0").join(file_name(0)).exists());
        assert!(on_disk(&dir, "0").bit(s.base(0) + CLEARED, 1509), "the quest stays cleared in GU's slot");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_damaged_file_is_neither_merged_nor_written() {
        let dir = folder("damaged", true);
        let p = dir.join("0").join(file_name(0));
        let mut f = fs::read(&p).unwrap();
        f[40] ^= 1;
        fs::write(&p, &f).unwrap();
        let (mut s, mut loc, _, mut m) = open(&dir.join("0/system"), &[]).unwrap();
        assert!(m.chars[0].damaged && !m.chars[0].merged);
        assert_eq!(items::get(&s, s.base(0), Store::Box, 1), Stack::default());
        write(&mut s, &mut loc, &mut m).unwrap();
        assert_eq!(fs::read(&p).unwrap(), f, "left as it is");
        fs::remove_dir_all(&dir).unwrap();
    }
}
