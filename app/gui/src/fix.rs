//! Fix save: what is broken in the open save's characters with the repairs that suit each
//! value, and what the save's other copies (system_backup) hold instead. `warnings::of`
//! finds what is broken, and a repair is offered only when it leaves no warning. Nothing
//! here writes: a repair picked becomes an edit like any other. DERIVED.

use crate::i18n::{tr, trf, trn};
use crate::state::Doc;
use crate::targets::{Mon, PALICO_PIECES, Pal, SET_PARTS, SetPart, Target};
use crate::views::{deco_slots, deco_used, piece};
use crate::{assets, diff, warnings};
use mhgu_save::data::tables;
use mhgu_save::equipment::{self, Entry, Kind, Owner, Talisman};
use mhgu_save::guildcard as gc;
use mhgu_save::items::{self, Stack, Store};
use mhgu_save::store::{CopyState, HEADER, Location};
use mhgu_save::{Save, arena, character as ch, modfiles, monsters, otomo, palico, sets, transfer};
use std::rc::Rc;

/// Another copy of the save that holds something else than the opened file.
pub struct Other {
    /// "system_backup", "1/system"
    pub name: String,
    pub save: Save,
    /// The values that differ from the opened file's.
    differs: Vec<(usize, Target)>,
    /// Fields of the save map that differ where the editor has no value.
    pub unnamed: usize,
    /// Every character has the same play time in both: one is not an earlier save.
    pub same_moment: bool,
}

/// The copies that differ from `save`, each content once. One that does not read is left
/// out: Write names it.
pub fn others(save: &Save, loc: &Location, copies: &[(std::path::PathBuf, CopyState)], pair: bool) -> Vec<Rc<Other>> {
    let mut out: Vec<Rc<Other>> = vec![];
    for (p, _) in copies.iter().filter(|c| c.1 == CopyState::Differs) {
        let Ok((mut o, ..)) = modfiles::open(p, &assets::de_quests(), pair) else { continue };
        o.set_de(save.de_box(), save.de_eq());
        if (0..3).any(|k| o.base(k) != save.base(k)) || out.iter().any(|x| x.save.all()[HEADER..] == o.all()[HEADER..]) {
            continue;
        }
        let lines = diff::diff(save, &o);
        let time = |s: &Save, k: usize| s.u32(s.base(k) + ch::PLAYTIME);
        out.push(Rc::new(Other {
            name: loc.rel(p).display().to_string(),
            differs: lines.iter().filter_map(|l| l.target).collect(),
            unnamed: lines.iter().filter(|l| l.target.is_none() && !l.label.is_empty()).count(),
            same_moment: (0..3).all(|k| !save.slot_used(k) || !o.slot_used(k) || time(save, k) == time(&o, k)),
            save: o,
        }));
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// The open save's value stays.
    Keep,
    /// The value of copy `Doc::others[i]`.
    Take(usize),
    /// The value's own repair (`mend`).
    Mend,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// Garbage, a link to nothing, a list the game rejects: proposed ticked.
    Broken,
    /// A value the game never makes, which may be deliberate: proposed unticked.
    Odd,
    /// The copies disagree.
    Differs,
}

pub struct Row {
    pub slot: usize,
    pub part: Part,
    /// The values it is about: one, a run of box slots, or a record's parts.
    pub targets: Vec<Target>,
    pub label: String,
    pub what: String,
    /// What can be done, the one proposed at `pick`; none when only the user can tell.
    pub options: Vec<(Act, String)>,
    pub pick: usize,
}

impl Row {
    /// Whether it needs a look: the sidebar's count.
    pub fn counts(&self) -> bool {
        match self.part {
            Part::Broken => true,
            Part::Odd => false,
            Part::Differs => self.options[self.pick].0 != Act::Keep,
        }
    }

    /// The id its choice is kept under.
    pub fn key(&self) -> String {
        format!("{}|{}", self.slot, self.targets[0].key())
    }
}

/// What is broken in the save as it stands, then where its copies disagree.
pub fn scan(doc: &Doc) -> Vec<Row> {
    let s = &doc.save;
    let mut rows = vec![];
    // the repairs are tried here, and each one taken back
    let mut trial: Option<Save> = None;
    let mut all = Target::all(s).0;
    all.extend((0..palico::LIST_N).map(|i| Target::Palico(i, Pal::InUse)));
    for slot in (0..3).filter(|&k| s.slot_used(k)) {
        for &t in &all {
            if matches!(t, Target::Palico(i, _) if palico::is_empty(s, s.base(slot), i)) {
                continue;
            }
            let Some(why) = warnings::of(t, s, slot) else { continue };
            let trial = trial.get_or_insert_with(|| s.clone());
            let mut options = vec![];
            for act in (0..doc.others.len()).map(Act::Take).chain([Act::Mend]) {
                if let Some(text) = attempt(act, t, trial, doc, slot) {
                    options.push((act, text));
                }
            }
            let part = if broken(t, s, slot) { Part::Broken } else { Part::Odd };
            // the value the game loads is whole: the other save's comes after it
            let pick = if copied(t) { options.len().saturating_sub(1) } else { 0 };
            join(&mut rows, Row { slot, part, targets: vec![t], label: t.label(s, slot), what: why, options, pick }, doc);
        }
    }
    // the value itself, where the reason does not already say it
    for r in &mut rows {
        if let [t] = r.targets[..]
            && (r.part == Part::Odd || matches!(t, Target::Item(..) | Target::Equip(..)))
        {
            r.what = format!("{} · {}", r.what, t.read(s, r.slot));
        }
    }
    rows.sort_by_key(|r| (r.part == Part::Odd, r.slot));
    rows.extend(conflicts(doc));
    rows
}

/// What `act` does to `t`, when that leaves no warning, or only that of a value the game never
/// makes in place of garbage.
fn attempt(act: Act, t: Target, trial: &mut Save, doc: &Doc, slot: usize) -> Option<String> {
    if let Act::Take(j) = act
        && !same_record(t, &doc.save, &doc.others[j].save, slot)
    {
        return None;
    }
    let changed = run(act, &[t], trial, slot, &doc.others);
    let better = broken(t, &doc.save, slot) && !broken(t, trial, slot);
    let text = (better || warnings::of(t, trial, slot).is_none()).then(|| {
        // a list's value is what is equipped of it: how much of the list goes says more
        let n = if let Target::Palico(i, f) = t { replaced(f, &doc.save, trial, slot, i) } else { 0 };
        match act {
            Act::Take(j) => format!("{}: {}", doc.others[j].name, t.read(trial, slot)),
            _ if n > 0 => trn("Replace {n} entry that does not fit", "Replace {n} entries that do not fit", n as i64, &[]),
            _ => trf("Change to: {}", &[&t.read(trial, slot)]),
        }
    });
    for c in changed {
        c.restore(trial, &doc.save, slot);
    }
    text
}

/// How many entries of Palico `i`'s list `f` of `a` are no longer in that of `b`.
fn replaced(f: Pal, a: &Save, b: &Save, slot: usize, i: usize) -> usize {
    let (a, b) = (palico::get(a, a.base(slot), i), palico::get(b, b.base(slot), i));
    let gone = |x: &[u8], y: &[u8], none: u8| x.iter().filter(|&&id| id != 0 && id != none && !y.contains(&id)).count();
    match f {
        Pal::Moves => gone(a.move_list(), b.move_list(), palico::NO_MOVE),
        Pal::Skills => gone(a.skill_list(), b.skill_list(), palico::NO_SKILL),
        _ => 0,
    }
}

/// Whether `t` of both saves belongs to the same thing: a character, a Palico of one name.
fn same_record(t: Target, a: &Save, b: &Save, slot: usize) -> bool {
    let name = |s: &Save, i: usize| palico::get(s, s.base(slot), i).name;
    b.slot_used(slot) && !matches!(t, Target::Palico(i, _) if name(a, i) != name(b, i))
}

/// What the save keeps in more than one place (`warnings::copies`).
fn copied(t: Target) -> bool {
    matches!(t, Target::Name | Target::Hr | Target::Funds | Target::Playtime)
}

/// Garbage, broken links and lists the game rejects; the other warnings are of values that
/// work, if none the game makes.
fn broken(t: Target, s: &Save, slot: usize) -> bool {
    let base = s.base(slot);
    let bad = |id: u16| id != 0 && !warnings::real_item(id);
    match t {
        Target::Item(st, i) => bad(items::get(s, base, st, i).id),
        Target::Loadout(k) => items::loadout(s, base, k).items.iter().any(|x| bad(x.0)),
        Target::Equip(o, i) => {
            let e = equipment::get(s, base, o, i);
            e.talisman().is_none() && !warnings::real_piece(o, &e)
        }
        Target::Worn | Target::PalRole(_) | Target::PalicoSet(_) | Target::MySet(_, SetPart::Gear) => true,
        Target::Palico(_, f) => matches!(f, Pal::Moves | Pal::Skills | Pal::Gear | Pal::InUse),
        _ => copied(t),
    }
}

/// Add `r`, or make it one with the row before when both are garbage in neighbouring box
/// slots with the same ways out: 148 slots overwritten are one problem.
fn join(rows: &mut Vec<Row>, r: Row, doc: &Doc) {
    let next = |a: Target, b: Target| match (a, b) {
        (Target::Item(s, i), Target::Item(t, j)) => s == t && i + 1 == j,
        (Target::Equip(o, i), Target::Equip(p, j)) => o == p && i + 1 == j,
        _ => false,
    };
    let acts = |r: &Row| r.options.iter().map(|o| o.0).collect::<Vec<_>>();
    let same = |l: &Row| l.part == Part::Broken && r.part == l.part && l.slot == r.slot && l.what == r.what && acts(l) == acts(&r);
    let Some(last) = rows.last_mut().filter(|l| same(l) && next(l.targets[l.targets.len() - 1], r.targets[0])) else {
        rows.push(r);
        return;
    };
    last.targets.push(r.targets[0]);
    let (first, n) = (last.targets[0], last.targets.len());
    last.label = match first {
        Target::Item(Store::Pouch, i) => trf("Pouch slots {}–{}", &[&(i + 1), &(i + n)]),
        Target::Item(_, i) => trf("Item box slots {}–{}", &[&(i + 1), &(i + n)]),
        Target::Equip(Owner::Palico, i) => trf("Palico box slots {}–{}", &[&(i + 1), &(i + n)]),
        Target::Equip(_, i) => trf("Box slots {}–{}", &[&(i + 1), &(i + n)]),
        _ => unreachable!("only box slots are joined"),
    };
    for (act, text) in &mut last.options {
        *text = match act {
            Act::Take(j) => trf("Take them from {}", &[&doc.others[*j].name]),
            _ => tr("Empty them").into(),
        };
    }
}

/// The values the copies disagree on and neither has broken, as long as no edit changed
/// them. What only one copy has is proposed, so nothing is lost; not from a copy of another
/// moment of play, where the difference is what was played since.
fn conflicts(doc: &Doc) -> Vec<Row> {
    let (orig, save) = (&doc.orig, &doc.save);
    let opened = doc.loc.rel(&doc.loc.opened).display().to_string();
    let mut rows: Vec<Row> = vec![];
    for (j, o) in doc.others.iter().enumerate() {
        for &(slot, t) in &o.differs {
            let targets = whole(t, orig, &o.save, slot);
            let edited = |t: &Target| t.bytes(save, slot).iter().any(|&a| save.u8(a) != orig.u8(a));
            let bad = |s: &Save| targets.iter().any(|&t| warnings::of(t, s, slot).is_some());
            // a value the game never makes is still one to lose
            let garbage = targets.iter().any(|&t| warnings::of(t, &o.save, slot).is_some() && broken(t, &o.save, slot));
            // a character only the opened file has is not in danger
            let gone = matches!(t, Target::Slot(k) if !o.save.slot_used(k));
            if gone || targets.iter().any(edited) || bad(orig) || garbage {
                continue;
            }
            let (here, there) = (empty(targets[0], orig, slot), empty(targets[0], &o.save, slot));
            let text = |name: &str, s: &Save| format!("{name}: {}", value(&targets, s, slot));
            let theirs = (Act::Take(j), text(&o.name, &o.save));
            if let Some(r) = rows.iter_mut().find(|r| r.slot == slot && r.targets == targets) {
                // another part of the same record
                if !r.options.iter().any(|x| x.0 == theirs.0) {
                    r.options.push(theirs);
                }
                continue;
            }
            rows.push(Row {
                slot,
                part: Part::Differs,
                label: heading(targets[0], if here { &o.save } else { orig }, slot),
                what: match (here, there) {
                    (true, _) => trf("Only in {}", &[&o.name]),
                    (_, true) => trf("Only in {}", &[&opened]),
                    _ => tr("Another value in each").into(),
                },
                pick: (here && !there && o.same_moment) as usize,
                options: vec![(Act::Keep, text(&opened, orig)), theirs],
                targets,
            });
        }
    }
    rows.sort_by_key(|r| r.slot);
    rows
}

/// `t`, or the whole record it is part of when only one of the saves has that record.
fn whole(t: Target, a: &Save, b: &Save, slot: usize) -> Vec<Target> {
    match t {
        Target::Palico(i, _) if empty(t, a, slot) != empty(t, b, slot) => vec![Target::Palico(i, Pal::All)],
        Target::MySet(k, _) if empty(t, a, slot) != empty(t, b, slot) => SET_PARTS.map(|p| Target::MySet(k, p)).to_vec(),
        _ => vec![t],
    }
}

/// Whether `t` or the record it is part of is an unused one.
fn empty(t: Target, s: &Save, slot: usize) -> bool {
    let base = s.base(slot);
    match t {
        Target::Item(st, i) => items::get(s, base, st, i).is_empty(),
        Target::Loadout(k) => items::loadout(s, base, k).items.iter().all(|x| x.0 == 0),
        Target::Equip(o, i) => equipment::get(s, base, o, i).is_empty(),
        Target::Palico(i, _) => palico::is_empty(s, base, i),
        Target::MySet(k, _) => !sets::my_set(s, base, k).used(),
        Target::PalicoSet(k) => !sets::palico_set(s, base, k).used(),
        Target::Slot(k) => !s.slot_used(k),
        _ => false,
    }
}

/// The record's name when the row is about a whole one.
fn heading(t: Target, s: &Save, slot: usize) -> String {
    match t {
        Target::Palico(i, Pal::All) => palico::get(s, s.base(slot), i).name,
        Target::MySet(k, SetPart::Name) if !empty(t, s, slot) => trf("My Set {} “{}”", &[&(k + 1), &sets::my_set(s, s.base(slot), k).name]),
        _ => t.label(s, slot),
    }
}

fn value(targets: &[Target], s: &Save, slot: usize) -> String {
    match targets[0] {
        t if empty(t, s, slot) => tr("Empty").into(),
        // a whole My Set: its gear says more than its name, which the row has
        Target::MySet(k, _) if targets.len() > 1 => Target::MySet(k, SetPart::Gear).read(s, slot),
        t => t.read(s, slot),
    }
}

/// Do `act` to each of `targets`; the values that may have changed.
pub fn run(act: Act, targets: &[Target], s: &mut Save, slot: usize, others: &[Rc<Other>]) -> Vec<Target> {
    match act {
        Act::Keep => vec![],
        Act::Mend => targets.iter().flat_map(|&t| mend(t, s, slot)).collect(),
        Act::Take(j) => {
            let from = &others[j].save;
            for &t in targets {
                match t {
                    // the record alone: its gear is in the box, compared on its own
                    Target::Palico(i, Pal::All) => {
                        let base = s.base(slot);
                        s.put(base + palico::offset(i), from.get(base + palico::offset(i), palico::RECORD));
                        otomo::sync_flag(s, base, i, otomo::USE_FLAGS.len());
                    }
                    _ => t.restore(s, from, slot),
                }
            }
            targets.to_vec()
        }
    }
}

/// The nearest value to `t`'s the game would take; the values that may have changed.
fn mend(t: Target, s: &mut Save, slot: usize) -> Vec<Target> {
    let base = s.base(slot);
    match t {
        // each setter writes every copy
        Target::Name => {
            let names = [ch::get(s, base).name, s.str(base + ch::HDR_NAME, ch::NAME_LEN), ch::card_name(s, base)];
            if let Some(n) = names.iter().find(|n| !n.is_empty() && !n.contains(char::REPLACEMENT_CHARACTER)) {
                ch::set_name(s, base, n);
            }
        }
        Target::Hr | Target::Funds | Target::Playtime => {
            let c = ch::get(s, base);
            match t {
                Target::Hr => ch::set_hr_points(s, base, c.hr_points),
                Target::Funds => ch::set_funds(s, base, c.funds),
                _ => ch::set_playtime(s, base, c.playtime),
            }
        }
        Target::Item(st, i) => {
            let x = items::get(s, base, st, i);
            let to = if warnings::real_item(x.id) { Stack { id: x.id, count: x.count.min(assets::item_max(x.id, st)) } } else { Stack::default() };
            items::set(s, base, st, i, to);
        }
        Target::Loadout(k) => {
            let mut l = items::loadout(s, base, k);
            for x in &mut l.items {
                *x = if warnings::real_item(x.0) { (x.0, x.1.min(assets::item_max(x.0, Store::Pouch) as u16)) } else { (0, 0) };
            }
            items::set_loadout(s, base, k, &l);
        }
        Target::Equip(o, i) => {
            let e = equipment::get(s, base, o, i);
            // what is worn or in a set would be left pointing at nothing
            if let Some(e) = mend_entry(o, e)
                && (!e.is_empty() || !transfer::referenced(s, base, o).contains(&i))
            {
                equipment::set(s, base, o, i, &e);
            }
        }
        Target::Worn => {
            for j in 0..sets::PIECES {
                let at = base + equipment::WORN + 2 * j;
                // no hunter is without a weapon: which one is the user's to say
                if j > 0 && warnings::link(s, base, Owner::Hunter, j, s.u16(at)).is_some() {
                    s.set_u16(at, sets::NO_BOX);
                }
            }
        }
        Target::MySet(k, SetPart::Gear) => {
            for (j, g) in sets::my_set(s, base, k).gear.into_iter().enumerate() {
                if warnings::link(s, base, Owner::Hunter, j, g).is_some() {
                    sets::set_my_set_piece(s, base, k, j, None);
                }
            }
        }
        Target::PalicoSet(k) => {
            for (j, g) in sets::palico_set(s, base, k).gear.into_iter().enumerate() {
                if warnings::link(s, base, Owner::Palico, j, g).is_some() {
                    sets::set_palico_set_piece(s, base, k, j, None);
                }
            }
        }
        Target::MySet(k, SetPart::Arts) => {
            let m = sets::my_set(s, base, k);
            let a = mend_arts(s, base, m.arts, warnings::box_weapon(s, base, m.gear[0]));
            sets::set_my_set_arts(s, base, k, a);
        }
        Target::Arts => {
            let a = mend_arts(s, base, sets::arts(s, base), Some(sets::weapon_class(s, base)));
            sets::set_arts(s, base, a);
        }
        Target::PalRole(r) => {
            otomo::set_role(s, base, r, None);
        }
        Target::Palico(i, Pal::InUse) => otomo::sync_flag(s, base, i, otomo::USE_FLAGS.len()),
        Target::Palico(i, Pal::Gear) => {
            for j in 0..PALICO_PIECES {
                let at = base + palico::offset(i) + palico::GEAR + 2 * j;
                let g = s.u16(at);
                if warnings::link(s, base, Owner::Palico, j, g).is_some() || warnings::shared(s, base, i, g).is_some() {
                    s.set_u16(at, palico::NO_GEAR);
                }
            }
        }
        Target::Palico(i, f) => {
            let mut p = palico::get(s, base, i);
            match f {
                Pal::Level => p.level = palico::MAX_LEVEL,
                // Balanced
                Pal::Target => p.target = 3,
                Pal::Looks => mend_looks(&mut p),
                Pal::Moves | Pal::Skills => {
                    p.mend(f == Pal::Moves);
                }
                _ => {}
            }
            palico::set(s, base, i, &p);
            // a skill list without Support Move +1 has one move less equipped
            if matches!(f, Pal::Moves | Pal::Skills) {
                return vec![Target::Palico(i, Pal::Moves), Target::Palico(i, Pal::Skills)];
            }
        }
        Target::Monster(i, f) => {
            let mut r = monsters::get(s, base, i);
            if matches!(f, Mon::Min | Mon::Max) {
                (r.min, r.max) = (r.min.min(r.max), r.min.max(r.max));
                let (lo, hi) = if monsters::meta(i).fixed_size { (100, 100) } else { monsters::quest_range(i).unwrap_or((0, u16::MAX)) };
                for v in [&mut r.min, &mut r.max].into_iter().filter(|v| **v != 0) {
                    *v = (*v).clamp(lo, hi);
                }
            }
            // the counts are capped as they are written
            monsters::set(s, base, i, r);
            return [Mon::Hunts, Mon::Captures, Mon::Min, Mon::Max].map(|f| Target::Monster(i, f)).to_vec();
        }
        Target::Title | Target::Scene | Target::Pose => mend_card(t, s, base),
        Target::Arena(q) => {
            if let Some(mut e) = arena::best(s, base, q) {
                let sets = &arena::quests()[q].sets;
                e.time = e.time.min(arena::MAX_TIME);
                e.set = e.set.min(sets.len() as u8 - 1);
                e.weapon = sets[e.set as usize];
                e.grade = arena::grade(q, e.time);
                s.set_u32(base + arena::LOG + 20 * q, arena::encode(q, e));
            }
        }
        Target::Appearance => {
            let top = [
                (ch::LOOK_FACE, 0, ch::FACES - 1),
                (ch::LOOK_EYES, 0, ch::EYE_COLOURS - 1),
                (ch::LOOK_HAIR, 0, ch::HAIRSTYLES - 1),
                (ch::LOOK_VOICE, 1, ch::VOICES),
                (ch::LOOK_FEATURES, 0, ch::FEATURES - 1),
                (ch::LOOK_CLOTHING, 0, ch::CLOTHING - 1),
            ];
            for (k, lo, hi) in top {
                let v = ch::look(s, base, k);
                if !(lo..=hi).contains(&v) {
                    ch::set_look(s, base, k, v.clamp(lo, hi));
                }
            }
        }
        _ => {}
    }
    vec![t]
}

/// Entry `e` as the game could have made it, emptied when it is no piece of the game.
/// None when that takes a choice: a talisman type or first skill that does not exist.
fn mend_entry(owner: Owner, mut e: Entry) -> Option<Entry> {
    if let Some(mut t) = e.talisman() {
        mend_talisman(&mut t);
        e.set_talisman(t);
    } else if !warnings::real_piece(owner, &e) {
        return Some(Entry { raw: [0; equipment::ENTRY] });
    } else if let (Kind::Weapon(_), Some(p)) = (e.kind(), piece(owner, e.kind(), e.id()))
        && p.max_lv > 0
        && e.level() as u32 > p.max_lv + p.lim
    {
        e.set_level((p.max_lv + p.lim) as u8);
    }
    for k in (0..3).rev() {
        let d = e.decos()[k];
        if d != 0 && assets::deco_size(d).is_none() {
            e.remove_deco(k);
        }
    }
    while deco_slots(owner, &e).is_some_and(|n| deco_used(&e) > n) {
        let last = e.decos().iter().rposition(|&d| d != 0)?;
        e.remove_deco(last);
    }
    warnings::equip(owner, &e).is_none().then_some(e)
}

/// The skills its type rolls, with points in their range and no more slots than it gives.
fn mend_talisman(t: &mut Talisman) {
    let rows: Vec<_> = tables().talisman.iter().filter(|r| r.tier == t.tier).collect();
    if t.skills[0] == 0 {
        t.skills.swap(0, 1);
        t.points.swap(0, 1);
    }
    if t.skills[0] == t.skills[1] {
        t.skills[1] = 0;
    }
    for (k, kind) in ["skill1", "skill2"].into_iter().enumerate() {
        match rows.iter().find(|r| r.kind == kind && r.skill == t.skills[k]) {
            Some(r) if t.skills[k] != 0 => {
                let v = t.points[k].clamp(r.min, r.max);
                t.points[k] = if v == 0 { r.max.min(1) } else { v };
            }
            _ if k == 1 => (t.skills[1], t.points[1]) = (0, 0),
            _ => {}
        }
    }
    t.slots = t.slots.min(rows.iter().find(|r| r.kind == "slots").map_or(3, |r| r.max as u8));
}

/// Without the arts its style, weapon or unlocks do not allow, nor one twice.
fn mend_arts(s: &Save, base: usize, mut a: sets::Arts, weapon: Option<u8>) -> sets::Arts {
    a.set_style(if a.style > 5 { 0 } else { a.style });
    for k in 0..3 {
        let mut one = sets::Arts { ids: [0; 3], sp: 0, ..a };
        one.ids[k] = a.ids[k];
        a.set_art(k, if warnings::arts(s, base, &one, weapon).is_some() { 0 } else { a.ids[k] });
        a.set_sp(k, a.sp >> k & 1 != 0);
    }
    a
}

/// Each look to the nearest choice new Palicoes get.
fn mend_looks(p: &mut palico::Palico) {
    for f in palico::look_fields() {
        if f.fits(p) {
            continue;
        }
        let v = if f.colour.is_some() {
            let now = f.rgb(p);
            let far = |c: &[u8; 3]| c.iter().zip(now).map(|(&a, b)| (a as i32 - b as i32).pow(2)).sum::<i32>();
            f.palette.iter().enumerate().min_by_key(|x| far(x.1)).map_or(0, |x| x.0 as u8)
        } else {
            f.get(p).clamp(f.first, f.first + f.choices - 1)
        };
        f.set(p, v);
    }
}

/// The first unlocked entry in place of one that is not; no linking word instead of one.
fn mend_card(t: Target, s: &mut Save, base: usize) {
    let n = assets::names();
    let pick = |s: &Save, m: gc::Map, names: &[String], i: usize| {
        let ok = |i: usize| warnings::card_entry(names, m, i) && gc::unlocked(s, base, m, i);
        if ok(i) { Some(i) } else { (0..m.at().2).find(|&i| ok(i)) }
    };
    match t {
        Target::Title => {
            let [a, link, c] = gc::title(s, base);
            let word = |s: &Save, i: u16| pick(s, gc::Map::Words, &n.gc_words, i as usize).map_or(i, |x| x as u16);
            let link = if link != 0 && pick(s, gc::Map::Links, &n.gc_links, link as usize) == Some(link as usize) { link } else { 0 };
            let words = [word(s, a), link, word(s, c)];
            gc::set_title(s, base, words);
        }
        Target::Scene => {
            if let Some(i) = pick(s, gc::Map::Scenes, &n.gc_scenes, gc::scene(s, base) as usize) {
                gc::set_scene(s, base, i as u8);
            }
        }
        _ => {
            if let Some(i) = pick(s, gc::Map::Poses, &n.gc_poses, gc::pose(s, base) as usize) {
                gc::set_pose(s, base, i as u8);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::tests::fake;
    use std::path::Path;

    /// The save of `fake` with a real item's ID, and the document around it.
    fn doc(name: &str) -> (Doc, u16) {
        let d = fake(name);
        let save = Save::from_bytes(std::fs::read(d.join("0/system")).unwrap()).unwrap();
        std::fs::remove_dir_all(&d).unwrap();
        let id = (1..).find(|&i| warnings::real_item(i)).unwrap();
        (Doc { orig: save.clone(), save, loc: Location::of(Path::new("system")), copies: vec![], others: vec![], de: Default::default() }, id)
    }

    #[test]
    fn a_repair_leaves_no_warning() {
        let (mut d, id) = doc("fix-repair");
        let s = &mut d.save;
        let base = s.base(0);
        s.set_bits(base + items::BOX, 0, 19, id as u32 | 120 << 12);
        // a Palico left marked as hunting buddy 1 (issue 13), its lists and target blank
        s.set_str(base + palico::offset(0), palico::NAME, "Tama");
        s.set_u32(base + palico::offset(0) + palico::FLAGS, 1);
        s.put(base + otomo::ROLES, &[otomo::NONE, 90, otomo::NONE]);
        s.set_u16(base + equipment::WORN + 2, 7);
        s.set_u16(base + monsters::HUNTS + 2, 20_000);
        let found = scan(&d);
        for (t, part) in [
            (Target::Item(Store::Box, 0), Part::Odd),
            (Target::Palico(0, Pal::InUse), Part::Broken),
            (Target::Palico(0, Pal::Moves), Part::Broken),
            (Target::Palico(0, Pal::Skills), Part::Broken),
            (Target::Palico(0, Pal::Target), Part::Odd),
            (Target::PalRole(1), Part::Broken),
            (Target::Monster(1, Mon::Hunts), Part::Odd),
        ] {
            let r = found.iter().find(|r| r.slot == 0 && r.targets == [t]).unwrap_or_else(|| panic!("{t:?} not found"));
            assert_eq!((r.part, r.options.last().map(|o| o.0)), (part, Some(Act::Mend)), "{t:?}");
            run(Act::Mend, &r.targets, &mut d.save, 0, &[]);
            assert_eq!(warnings::of(t, &d.save, 0), None, "{t:?}");
        }
        // nothing to wield: only the user can tell what
        let worn = found.iter().find(|r| r.slot == 0 && r.targets == [Target::Worn]).unwrap();
        assert!(worn.options.is_empty());
    }

    /// The title screen and the Guild Card show copies of what the game loads.
    #[test]
    fn copies_follow_the_value_the_game_loads() {
        let (mut d, _) = doc("fix-inner-copies");
        let s = &mut d.save;
        let base = s.base(0);
        ch::set_name(s, base, "Hunter");
        // the other save agrees with itself, on other values
        let mut other = s.clone();
        ch::set_name(&mut other, base, "Palico");
        ch::set_funds(&mut other, base, 50);
        ch::set_playtime(&mut other, base, 60);
        s.set_str(base + ch::HDR_NAME, ch::NAME_LEN, "Huntar");
        s.set_u16(base + ch::CARD_HR, 7);
        s.set_u32(base + ch::HDR_FUNDS, 9);
        s.set_u32(base + ch::HDR_PLAYTIME, 7200);
        d.others = vec![Rc::new(Other { name: "system_backup".into(), save: other, differs: vec![], unnamed: 0, same_moment: true })];
        for t in [Target::Name, Target::Hr, Target::Funds, Target::Playtime] {
            let now = t.read(&d.save, 0);
            let found = scan(&d);
            let r = found.iter().find(|r| r.slot == 0 && r.targets == [t]).unwrap_or_else(|| panic!("{t:?} not found"));
            assert_eq!((r.part, r.options[r.pick].0), (Part::Broken, Act::Mend), "{t:?}");
            run(Act::Mend, &r.targets, &mut d.save, 0, &[]);
            assert_eq!((warnings::of(t, &d.save, 0), t.read(&d.save, 0)), (None, now), "{t:?}");
        }
    }

    #[test]
    fn a_piece_worn_by_two_palicoes_stays_with_the_first() {
        let (mut d, _) = doc("fix-shared");
        let s = &mut d.save;
        let base = s.base(0);
        equipment::set(s, base, Owner::Palico, 4, &Entry::new(Kind::Other(22), 1));
        for (i, name) in ["Tama", "Kuro"].into_iter().enumerate() {
            s.set_str(base + palico::offset(i), palico::NAME, name);
            s.put(base + palico::offset(i) + palico::GEAR, &[4, 0, 0xFF, 0xFF, 0xFF, 0xFF]);
        }
        let found = scan(&d);
        let gear: Vec<&Row> = found.iter().filter(|r| r.slot == 0 && matches!(r.targets[0], Target::Palico(_, Pal::Gear))).collect();
        assert_eq!(gear.iter().map(|r| r.targets[0]).collect::<Vec<_>>(), [Target::Palico(1, Pal::Gear)]);
        assert!(gear[0].what.contains("Tama"), "{}", gear[0].what);
        run(Act::Mend, &gear[0].targets, &mut d.save, 0, &[]);
        let weapon = |i: usize| d.save.u16(base + palico::offset(i) + palico::GEAR);
        assert_eq!((weapon(0), weapon(1)), (4, palico::NO_GEAR));
    }

    #[test]
    fn what_one_copy_lost_is_proposed_unless_it_is_an_earlier_save() {
        let (mut d, id) = doc("fix-copies");
        let base = d.save.base(0);
        let t = Target::Item(Store::Box, 5);
        let mut save = d.save.clone();
        items::set(&mut save, base, Store::Box, 5, Stack { id, count: 3 });
        for (same_moment, pick) in [(true, Act::Take(0)), (false, Act::Keep)] {
            d.others = vec![Rc::new(Other { name: "system_backup".into(), save: save.clone(), differs: vec![(0, t)], unnamed: 0, same_moment })];
            let found = scan(&d);
            let r = found.iter().find(|r| r.part == Part::Differs).unwrap();
            assert_eq!((&r.targets[..], r.options[r.pick].0, r.counts()), (&[t][..], pick, same_moment));
        }
    }
}
