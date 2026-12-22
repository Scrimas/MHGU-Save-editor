//! Editor state: the open save, the edit list and undo.
//!
//! Every edit is recorded as the bytes it wrote and the values it changed. Undoing edit k
//! rebuilds the buffer from the file as read and replays every other edit, so edits that
//! touch the same bytes stay consistent. One value of a bulk edit can be put back on its
//! own: its bytes go back to the file's inside that edit.

use crate::fix::Other;
use crate::targets::Target;
use mhgu_save::Save;
use mhgu_save::modfiles::{self, ModFiles};
use mhgu_save::store::{CopyState, Location};
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Conf {
    Confirmed,
    Derived,
    Unresolved,
}

/// What an edit is, before it runs.
pub struct Edit {
    /// Edits with the same key merge (e.g. clicking a spin box ten times); "" never merges.
    pub key: String,
    pub title: String,
    /// Second line in Review ("Quick goal", "Item box").
    pub detail: String,
    /// What else it does, in game terms ("Also rebuilds the Guild Card monster log").
    pub note: String,
    pub conf: Conf,
    /// The values it changes; the edit function can add more.
    pub targets: Vec<Target>,
}

impl Edit {
    /// An edit of one value, titled with its name.
    pub fn one(t: Target, title: String, conf: Conf) -> Edit {
        Edit { key: t.key(), title, detail: String::new(), note: String::new(), conf, targets: vec![t] }
    }

    pub fn note(mut self, n: &str) -> Edit {
        self.note = n.into();
        self
    }
}

#[derive(Clone, Debug)]
pub struct Op {
    pub id: i32,
    pub key: String,
    pub title: String,
    pub detail: String,
    pub note: String,
    pub conf: Conf,
    pub slot: usize,
    /// The values it changed, each with its value right after the edit.
    pub values: Vec<(Target, String)>,
    pub bytes: Vec<(usize, u8)>,
}

pub struct Doc {
    pub save: Save,
    /// The save as read (or as last written), for the "was" values.
    pub orig: Save,
    pub loc: Location,
    pub copies: Vec<(PathBuf, CopyState)>,
    /// The copies that held something else when the save was read, for Fix save.
    pub others: Vec<Rc<Other>>,
    /// MHGU Definitive Edition's files of its characters, merged into `save`.
    pub de: ModFiles,
}

/// The byte at each address as edit `k` found it: the file's, or the last earlier edit's.
fn before_op<'a>(ops: &[Op], k: usize, orig: &'a [u8]) -> impl Fn(usize) -> u8 + 'a {
    let mut m = std::collections::HashMap::new();
    for op in &ops[..k] {
        m.extend(op.bytes.iter().copied());
    }
    move |a| m.get(&a).copied().unwrap_or(orig[a])
}

#[derive(Default)]
pub struct State {
    pub doc: Option<Doc>,
    pub slot: usize,
    pub ops: Vec<Op>,
    /// Edits removed by Undo all, until the next edit (Redo).
    pub redo: Vec<Op>,
    /// One edit undone on its own with a Redo offered (Review on phones, a row swiped
    /// away), and its place among the others; until the next edit.
    pub undone: Option<(usize, Op)>,
    next_id: i32,
    /// Changes whenever the save's bytes or its original may have: what is computed
    /// from them (the Overview's goal plans) is kept until it moves.
    pub version: u64,
}

impl State {
    pub fn open(&mut self, path: &Path) -> Result<(), String> {
        self.version += 1;
        // a Switch's backup: the game there never reads Definitive Edition's equipment pair
        let pair = crate::system::console_backup(path).is_none();
        let (save, loc, copies, mut de) = modfiles::open(path, &crate::assets::de_quests(), pair).map_err(|e| e.to_string())?;
        // Android: the editor writes into the picked files only, it cannot add one beside them
        de.no_new_files = cfg!(target_os = "android");
        crate::assets::set_de(de.active());
        self.slot = (0..3).find(|&s| save.slot_used(s)).unwrap_or(0);
        let orig = save.clone();
        let others = crate::fix::others(&save, &loc, &copies, pair);
        self.doc = Some(Doc { save, orig, loc, copies, others, de });
        self.ops.clear();
        self.redo.clear();
        self.undone = None;
        Ok(())
    }

    /// Read the save again (the game saved meanwhile) and replay the staged edits on it.
    /// Bytes an edit wrote that no longer change anything are dropped, and with them
    /// edits left empty. Returns the edits kept.
    pub fn reload_keep(&mut self) -> Result<usize, String> {
        let Some(path) = self.path() else { return Ok(0) };
        let (slot, ops) = (self.slot, std::mem::take(&mut self.ops));
        self.open(&path)?;
        let orig = self.save().all_original().to_vec();
        self.ops = ops;
        for k in 0..self.ops.len() {
            let prev = before_op(&self.ops, k, &orig);
            let keep: Vec<(usize, u8)> = self.ops[k].bytes.iter().copied().filter(|&(a, v)| prev(a) != v).collect();
            self.ops[k].bytes = keep;
        }
        self.ops.retain(|o| !o.bytes.is_empty());
        if self.save().slot_used(slot) {
            self.slot = slot;
        }
        self.replay();
        Ok(self.ops.len())
    }

    pub fn save(&self) -> &Save {
        &self.doc.as_ref().unwrap().save
    }

    pub fn orig(&self) -> &Save {
        &self.doc.as_ref().unwrap().orig
    }

    pub fn base(&self) -> usize {
        self.save().base(self.slot)
    }

    /// Run `f` on the save and record what it changed as one edit; `f` returns the values
    /// it changed beyond `e.targets`. Returns whether an edit holds it afterwards. With
    /// Confirmed only on (Settings), edits not confirmed in game are refused.
    pub fn edit(&mut self, e: Edit, f: impl FnOnce(&mut Save, usize) -> Vec<Target>) -> bool {
        self.edit_at(self.slot, true, e, f)
    }

    /// `edit` on character `slot`, which the edit is listed under; `need_char` false lets
    /// it run on an empty slot (a character copied or imported into it).
    pub fn edit_at(&mut self, slot: usize, need_char: bool, e: Edit, f: impl FnOnce(&mut Save, usize) -> Vec<Target>) -> bool {
        if e.conf != Conf::Confirmed && crate::settings::get().confirmed_only {
            return false;
        }
        let Some(doc) = self.doc.as_mut() else { return false };
        // an empty slot has no character: its bytes are not a character's yet
        if slot > 2 || (need_char && !doc.save.slot_used(slot)) {
            return false;
        }
        self.version += 1;
        let before = doc.save.all().to_vec();
        let base = doc.save.base(slot);
        let mut targets = e.targets;
        for t in f(&mut doc.save, base) {
            if !targets.contains(&t) {
                targets.push(t);
            }
        }
        let after = doc.save.all();
        let bytes: Vec<(usize, u8)> = before.iter().zip(after).enumerate().filter(|(_, (a, b))| a != b).map(|(i, (_, b))| (i, *b)).collect();
        // Definitive Edition's room (box slots 2300.., equipment entries 2000..): written as the mod's own code
        // splits it, not checked in game yet
        let conf = if bytes.iter().any(|&(a, _)| a >= mhgu_save::save::FILE_SIZE) { Conf::Derived } else { e.conf };
        if conf != Conf::Confirmed && crate::settings::get().confirmed_only {
            self.replay();
            return false;
        }
        let merge = !e.key.is_empty() && self.ops.last().is_some_and(|o| o.key == e.key && o.slot == slot);
        if bytes.is_empty() && !merge {
            return false;
        }
        self.redo.clear();
        self.undone = None;
        let values: Vec<(Target, String)> = targets.iter().map(|t| (*t, t.read(&doc.save, slot))).collect();
        if merge {
            let k = self.ops.len() - 1;
            let prev = before_op(&self.ops, k, doc.save.all_original());
            let last = &mut self.ops[k];
            for (a, v) in bytes {
                match last.bytes.iter_mut().find(|(x, _)| *x == a) {
                    Some(b) => b.1 = v,
                    None => last.bytes.push((a, v)),
                }
            }
            // an edit that went back to the value before it disappears
            last.bytes.retain(|&(a, v)| prev(a) != v);
            drop(prev);
            last.title = e.title;
            last.detail = e.detail;
            last.note = e.note;
            if conf != Conf::Confirmed {
                last.conf = conf;
            }
            for (t, v) in values {
                match last.values.iter_mut().find(|(x, _)| *x == t) {
                    Some(x) => x.1 = v,
                    None => last.values.push((t, v)),
                }
            }
            if last.bytes.is_empty() {
                self.ops.pop();
                self.replay();
                return false;
            }
            return true;
        }
        self.next_id += 1;
        self.ops.push(Op { id: self.next_id, key: e.key, title: e.title, detail: e.detail, note: e.note, conf, slot, values, bytes });
        true
    }

    fn replay(&mut self) {
        self.version += 1;
        let Some(doc) = self.doc.as_mut() else { return };
        doc.save.revert();
        for op in &self.ops {
            for &(a, v) in &op.bytes {
                doc.save.put(a, &[v]);
            }
        }
    }

    pub fn undo(&mut self, id: i32) {
        self.ops.retain(|o| o.id != id);
        self.replay();
    }

    /// Undo one edit and keep it for `redo_one`; its title.
    pub fn undo_one(&mut self, id: i32) -> Option<String> {
        let i = self.ops.iter().position(|o| o.id == id)?;
        let op = self.ops.remove(i);
        let title = op.title.clone();
        self.undone = Some((i, op));
        self.replay();
        Some(title)
    }

    /// Bring back the edit `undo_one` removed, where it was.
    pub fn redo_one(&mut self) -> bool {
        let Some((i, op)) = self.undone.take() else { return false };
        self.ops.insert(i.min(self.ops.len()), op);
        self.replay();
        true
    }

    pub fn undo_all(&mut self) -> usize {
        let n = self.ops.len();
        if n > 0 {
            self.redo = std::mem::take(&mut self.ops);
            self.replay();
        }
        n
    }

    /// Bring back what Undo all removed, if nothing was edited since.
    pub fn redo_all(&mut self) -> usize {
        if !self.ops.is_empty() {
            return 0;
        }
        self.ops = std::mem::take(&mut self.redo);
        self.replay();
        self.ops.len()
    }

    /// The value with this key goes back to the file's value: its latest edit is undone
    /// when that edit changed only it, otherwise its bytes are restored inside that edit.
    pub fn undo_value(&mut self, key: &str) {
        let slot = self.slot;
        let Some(k) = self.ops.iter().rposition(|o| o.slot == slot && o.values.iter().any(|(t, _)| t.key() == key)) else { return };
        if self.ops[k].values.len() == 1 {
            let id = self.ops[k].id;
            return self.undo(id);
        }
        let Some(doc) = self.doc.as_mut() else { return };
        let t = self.ops[k].values.iter().find(|(t, _)| t.key() == key).unwrap().0;
        let before = doc.save.all().to_vec();
        t.restore(&mut doc.save, &doc.orig, slot);
        let prev = before_op(&self.ops, k, doc.save.all_original());
        let op = &mut self.ops[k];
        for (a, (b, n)) in before.iter().zip(doc.save.all()).enumerate() {
            if b != n {
                match op.bytes.iter_mut().find(|(x, _)| *x == a) {
                    Some(e) => e.1 = *n,
                    None => op.bytes.push((a, *n)),
                }
            }
        }
        op.bytes.retain(|&(a, v)| prev(a) != v);
        drop(prev);
        op.values.retain(|(x, _)| x.key() != key);
        if op.bytes.is_empty() || op.values.is_empty() {
            self.ops.remove(k);
        }
        self.replay();
    }

    /// The file the save was read from, if one is open.
    pub fn path(&self) -> Option<PathBuf> {
        self.doc.as_ref().map(|d| d.loc.opened.clone())
    }

    /// After a write the written bytes are the new original.
    pub fn written(&mut self) {
        self.version += 1;
        self.ops.clear();
        self.redo.clear();
        self.undone = None;
        if let Some(doc) = self.doc.as_mut() {
            doc.orig = doc.save.clone();
            doc.copies = doc.loc.copies.iter().map(|p| (p.clone(), CopyState::Same)).collect();
            doc.others.clear();
        }
    }

    /// Absolute offsets touched by pending edits (to mark changed rows).
    pub fn changed(&self, abs: usize, len: usize) -> bool {
        let Some(doc) = self.doc.as_ref() else { return false };
        doc.save.all()[abs..abs + len] != doc.save.all_original()[abs..abs + len]
    }

    /// The file's value of `t` in the current character when it differs from the staged
    /// one ("was 830"), else "".
    pub fn was(&self, t: Target) -> String {
        let (Some(doc), slot) = (self.doc.as_ref(), self.slot) else { return String::new() };
        let o = t.read(&doc.orig, slot);
        if o == t.read(&doc.save, slot) { String::new() } else { o }
    }

    /// Values not written yet: each staged (character, value) once, if it still differs
    /// from the file.
    pub fn staged(&self) -> Vec<(usize, Target)> {
        let Some(doc) = self.doc.as_ref() else { return vec![] };
        let mut out: Vec<(usize, Target)> = vec![];
        let mut seen = std::collections::HashSet::new();
        for op in &self.ops {
            for (t, _) in &op.values {
                if seen.insert((op.slot, t.key())) && t.read(&doc.orig, op.slot) != t.read(&doc.save, op.slot) {
                    out.push((op.slot, *t));
                }
            }
        }
        out
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use mhgu_save::character::{self, FUNDS};
    use mhgu_save::save::FILE_SIZE;
    use mhgu_save::store;

    /// A save folder with characters in slots 1 and 2, slot 3 empty.
    pub fn fake(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mhgu-state-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut v = vec![0u8; FILE_SIZE];
        v[0x28..0x2B].copy_from_slice(&[1, 1, 0]);
        v[0x34..0x40].copy_from_slice(&[0x78, 0xCC, 0x18, 0, 0x3C, 0xC5, 0x2A, 0, 0x00, 0xBE, 0x3C, 0]);
        for c in ["0", "1"] {
            std::fs::create_dir_all(d.join(c)).unwrap();
            for f in store::FILES {
                std::fs::write(d.join(c).join(f), &v).unwrap();
            }
        }
        d
    }

    fn funds(st: &mut State, v: u32) -> bool {
        st.edit(Edit::one(Target::Funds, "Zenny".into(), Conf::Confirmed), |sv, base| {
            character::set_funds(sv, base, v);
            vec![]
        })
    }

    #[test]
    fn empty_slot_is_not_edited() {
        let d = fake("empty");
        let mut st = State::default();
        st.open(&d.join("0/system")).unwrap();
        st.slot = 2;
        assert!(!funds(&mut st, 500));
        assert!(st.ops.is_empty() && !st.save().is_dirty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn merged_edit_back_to_the_previous_edit_disappears() {
        let d = fake("merge");
        let mut st = State::default();
        st.open(&d.join("0/system")).unwrap();
        let base = st.base();
        // a goal sets zenny; then a spin box goes +1 and back: the goal's value stays
        st.edit(
            Edit {
                key: "goal:money".into(),
                title: "Max zenny".into(),
                detail: String::new(),
                note: String::new(),
                conf: Conf::Confirmed,
                targets: vec![Target::Funds],
            },
            |sv, base| {
                character::set_funds(sv, base, 9_000);
                vec![]
            },
        );
        assert!(funds(&mut st, 9_001));
        assert!(!funds(&mut st, 9_000));
        assert_eq!(st.ops.len(), 1);
        assert_eq!(st.save().u32(base + FUNDS), 9_000);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn reload_keeps_staged_edits_on_the_new_file() {
        let d = fake("reload");
        let mut st = State::default();
        st.open(&d.join("0/system")).unwrap();
        let base = st.base();
        funds(&mut st, 777);
        // the game saves meanwhile: play time changed in every copy
        for c in ["0", "1"] {
            for f in store::FILES {
                let p = d.join(c).join(f);
                let mut b = std::fs::read(&p).unwrap();
                b[base + character::PLAYTIME] = 42;
                std::fs::write(&p, b).unwrap();
            }
        }
        assert!(store::changed_on_disk(&st.doc.as_ref().unwrap().loc).is_some());
        assert_eq!(st.reload_keep().unwrap(), 1);
        assert_eq!(st.save().u32(base + FUNDS), 777);
        assert_eq!(st.save().u8(base + character::PLAYTIME), 42, "the game's save is the new original");
        assert!(store::changed_on_disk(&st.doc.as_ref().unwrap().loc).is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
