//! The Fix save dialog (fix.slint): what `fix::scan` finds, by kind, each with the repair
//! proposed; the ones picked go to Review.

use super::*;
use crate::fix::{self, Act, Part, Row};
use std::rc::Rc;

/// What is wrong in the save as it stands; looked for again only once it changed.
fn rows(st: &State) -> Rc<Vec<Row>> {
    let Some(doc) = st.doc.as_ref() else { return Rc::default() };
    match view(|v| v.fix.clone()) {
        Some((k, r)) if k == st.version => r,
        _ => {
            let r = Rc::new(fix::scan(doc));
            view(|v| v.fix = Some((st.version, r.clone())));
            r
        }
    }
}

/// Whether `r` is ticked and its option: as picked in the dialog, else as proposed.
fn choice(r: &Row) -> (bool, usize) {
    view(|v| v.fix_picks.get(&r.key()).copied()).unwrap_or((r.part != Part::Odd, r.pick))
}

/// What Send to Review would do to `r`.
fn picked(r: &Row) -> Option<Act> {
    let (on, k) = choice(r);
    r.options.get(k).map(|o| o.0).filter(|&a| on && a != Act::Keep)
}

/// The sidebar's count and, when it is open, the dialog.
pub(super) fn fix_refresh(ui: &AppWindow, st: &State) {
    // the phone interface has no such dialog
    if cfg!(any(target_os = "android", feature = "mobile")) {
        return;
    }
    let api = ui.global::<Api>();
    let rows = rows(st);
    api.set_fix_count(rows.iter().filter(|r| r.counts()).count() as i32);
    let Some(doc) = st.doc.as_ref().filter(|_| api.get_fix_open()) else { return };
    let several = (0..3).filter(|&k| doc.save.slot_used(k)).count() > 1;
    let mut out: Vec<FixRow> = vec![];
    let mut part = None;
    for r in rows.iter() {
        if part.replace(r.part) != Some(r.part) {
            let head = match r.part {
                Part::Broken => tr("Broken"),
                Part::Odd => tr("Values the game never makes (yours to keep if you made them)"),
                Part::Differs => tr("The save's copies differ"),
            };
            out.push(FixRow { head: head.into(), ..Default::default() });
        }
        let (on, k) = choice(r);
        let name = character::get(&doc.save, doc.save.base(r.slot)).name;
        out.push(FixRow {
            key: r.key().into(),
            label: if several && doc.save.slot_used(r.slot) { format!("{name} · {}", r.label) } else { r.label.clone() }.into(),
            sub: r.what.clone().into(),
            options: strings(r.options.iter().map(|o| o.1.clone())),
            pick: k as i32,
            tick: r.part != Part::Differs,
            on: on && !r.options.is_empty(),
            ..Default::default()
        });
    }
    let n = |p: Part| rows.iter().filter(|r| r.part == p).count() as i64;
    let mut sub = vec![];
    if n(Part::Broken) > 0 {
        sub.push(trn("{n} broken value", "{n} broken values", n(Part::Broken), &[]));
    }
    if n(Part::Odd) > 0 {
        sub.push(trn("{n} value the game cannot produce", "{n} values the game cannot produce", n(Part::Odd), &[]));
    }
    if n(Part::Differs) > 0 {
        sub.push(trn("{n} difference", "{n} differences", n(Part::Differs), &[]));
    }
    let mut note = vec![];
    for o in &doc.others {
        if !o.same_moment {
            note.push(trf("{} is from another moment of play: what you take from it mixes the two.", &[&o.name]));
        }
        if o.unnamed > 0 {
            let text = trn(
                "{} also differs in {n} field no page shows; the opened file's is kept.",
                "{} also differs in {n} fields no page shows; the opened file's are kept.",
                o.unnamed as i64,
                &[&o.name],
            );
            note.push(text);
        }
    }
    let ready = rows.iter().filter(|r| picked(r).is_some()).count();
    api.set_fix_rows(keep(api.get_fix_rows(), out));
    api.set_fix_sub(sub.join(" · ").into());
    api.set_fix_note(note.join("\n").into());
    api.set_fix_ready(ready as i32);
    api.set_fix_derived(rows.iter().any(|r| picked(r).is_some() && conf(r) == Conf::Derived));
    api.set_fix_action(trn("Send {n} fix to Review", "Send {n} fixes to Review", ready as i64, &[]).into());
}

/// Confirmed for the kinds of repair checked in game (2026-12-22).
fn conf(r: &Row) -> Conf {
    use targets::{Pal, SetPart};
    let checked = |t: &Target| {
        matches!(
            t,
            Target::Name
                | Target::Hr
                | Target::Funds
                | Target::Item(Store::Box, _)
                | Target::MySet(_, SetPart::Gear)
                | Target::Palico(_, Pal::Moves | Pal::Gear | Pal::InUse)
        )
    };
    if r.part == Part::Broken && r.targets.iter().all(checked) { Conf::Confirmed } else { Conf::Derived }
}

/// Do `act` to `targets` as one edit; only the values that change are listed.
fn stage(s: &mut State, slot: usize, title: String, note: String, conf: Conf, act: Act, targets: &[Target]) {
    let Some(others) = s.doc.as_ref().map(|d| d.others.clone()) else { return };
    let e = Edit { key: String::new(), title, detail: tr("Fix save").into(), note, conf, targets: vec![] };
    // a character taken from the other copy goes into an empty slot
    s.edit_at(slot, false, e, |sv, _| {
        let pre = sv.clone();
        let mut v = fix::run(act, targets, sv, slot, &others);
        // by the bytes: a Palico's list can change with the same entries equipped
        v.retain(|t| t.bytes(sv, slot).iter().any(|&a| pre.u8(a) != sv.u8(a)));
        v
    });
}

pub(super) fn wire_fix(ui: &AppWindow, st: &Shared) {
    on!(ui, st, on_fix_show, |ui, s| {
        if s.doc.is_none() {
            return;
        }
        view(|v| v.fix_picks.clear());
        ui.global::<Api>().set_fix_open(true);
    });
    on!(ui, st, on_fix_toggle, |ui, s, key: SharedString| {
        let _ = &ui;
        if let Some(r) = rows(&s).iter().find(|r| r.key() == key.as_str()) {
            let (on, k) = choice(r);
            view(|v| v.fix_picks.insert(r.key(), (!on, k)));
        }
    });
    // choosing a repair ticks it
    on!(ui, st, on_fix_choose, |ui, s, key: SharedString, k: i32| {
        let _ = (&ui, &s);
        view(|v| v.fix_picks.insert(key.to_string(), (true, k.max(0) as usize)));
    });
    on!(ui, st, on_fix_apply, |ui, s| {
        let rows = rows(&s);
        let picks: Vec<(&Row, Act)> = rows.iter().filter_map(|r| Some((r, picked(r)?))).collect();
        if picks.iter().any(|(r, _)| conf(r) == Conf::Derived) && refused(&ui, Conf::Derived) {
            return;
        }
        let (merges, repairs): (Vec<_>, Vec<_>) = picks.iter().partition(|(r, _)| r.part == Part::Differs);
        for (r, act) in &repairs {
            // what is done, where the value does not show it; else what was wrong
            let done = r.targets.len() > 1 || matches!(r.targets[0], Target::Palico(_, targets::Pal::Moves | targets::Pal::Skills));
            let text = r.options.iter().find(|o| done && o.0 == *act).map_or(&r.what, |o| &o.1);
            stage(&mut s, r.slot, r.label.clone(), text.clone(), conf(r), *act, &r.targets);
        }
        // a copy's values are one edit per character
        let mut from: Vec<(usize, Act)> = vec![];
        for (r, act) in &merges {
            if !from.contains(&(r.slot, *act)) {
                from.push((r.slot, *act));
            }
        }
        for (slot, act) in from {
            let Act::Take(j) = act else { continue };
            let title = trf("Values taken from {}", &[&s.doc.as_ref().unwrap().others[j].name]);
            let targets: Vec<Target> = merges.iter().filter(|(r, a)| (r.slot, *a) == (slot, act)).flat_map(|(r, _)| r.targets.clone()).collect();
            stage(&mut s, slot, title, String::new(), Conf::Derived, act, &targets);
        }
        if !picks.is_empty() {
            toast_full(&ui, tr("Added to Review"), &trn("{n} fix", "{n} fixes", picks.len() as i64, &[]), "", ToastAct::None, false);
        }
        view(|v| v.fix_picks.clear());
        ui.global::<Api>().set_fix_open(false);
    });
    let w = ui.as_weak();
    let st = st.clone();
    ui.global::<Api>().on_fix_goto(move |key| {
        let Some(ui) = w.upgrade() else { return };
        let Some((slot, t)) = rows(&st.borrow()).iter().find(|r| r.key() == key.as_str()).map(|r| (r.slot, r.targets[0])) else { return };
        ui.global::<Api>().set_fix_open(false);
        if st.borrow().slot != slot {
            ui.global::<Api>().invoke_select_slot(slot as i32);
        }
        goto_target(&ui, &st.borrow(), t, &t.key());
    });
}
