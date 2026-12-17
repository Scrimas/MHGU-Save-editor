//! The Quests page: its models and the callbacks that edit it.

use super::*;
use crate::HistoryRow;
use mhgu_save::character as ch;
use mhgu_save::guildcard as gc;

pub(super) fn lock_text(l: &Lock) -> (String, bool) {
    match l {
        Lock::Unlocked => (String::new(), false),
        Lock::Rotated => (tr("listed only in its rotation").into(), false),
        Lock::Event => (tr("event quest: listed once downloaded").into(), false),
        Lock::Locked(alts) => {
            let alts: Vec<String> = alts.iter().map(|a| a.join(tr(" and "))).collect();
            (trf("locked: needs {}", &[&alts.join(tr(", or "))]), true)
        }
    }
}

/// What keeps one of MHGU Definitive Edition's quests off the board (its module/quest.c): an
/// Apex quest (2000000 + a permit quest's ID) waits for that permit quest's clear; the others
/// are listed with their board's star level.
fn de_lock<S: std::ops::Deref<Target = mhgu_save::save::Save>>(c: &Char<S>, q: &mhgu_save::data::Quest) -> (String, bool) {
    let permit = q.id.checked_sub(2_000_000).and_then(|id| tables().quest_index(id).map(|i| (id, i)));
    match permit {
        Some((id, i)) if !c.quest(QuestBit::Cleared, i) => {
            let name = tables().quests.iter().find(|x| x.index == i).map_or_else(|| format!("#{id}"), |x| x.name.clone());
            lock_text(&Lock::Locked(vec![vec![name]]))
        }
        _ => (String::new(), false),
    }
}

/// The edits' confidence: the mod's quests are DERIVED from its code.
fn quest_conf(indices: impl IntoIterator<Item = usize>) -> Conf {
    if indices.into_iter().any(|i| assets::de_quest(i).is_some()) { Conf::Derived } else { Conf::Confirmed }
}

/// Deviant of a Special Permit quest index.
pub(super) fn deviant_of(index: usize) -> Option<usize> {
    (0..DEVIANTS.len()).find(|&d| {
        let (q0, n) = Char::deviant_levels(d);
        (q0..q0 + n).contains(&index)
    })
}

/// Group of a quest on its tab: rank, or the deviant on Special Permit (R9).
pub(super) fn quest_group(q: &mhgu_save::data::Quest) -> String {
    match deviant_of(q.index) {
        Some(d) if q.category == "Special Permit" => format!("dev:{d}"),
        _ => format!("rank:{}", q.rank),
    }
}

/// The Guild Card's history log (core `guildcard::history`), newest first.
fn history_rows(st: &State) -> Vec<HistoryRow> {
    gc::history(st.save(), st.base())
        .into_iter()
        .map(|r| {
            let what = match r.kind {
                0 => tr("HR up"),
                1 => tr("Transferred from MHGen"),
                2 => tr("Welcome"),
                3 => tr("Forged"),
                4 => tr("Upgrades"),
                5 => tr("Forged count"),
                6 => tr("Awards complete"),
                7 => tr("Completed"),
                8 => tr("Failed"),
                9 => tr("Abandoned"),
                10 => tr("Hired"),
                _ => "—",
            };
            let quest = if r.kind == 0 { trf("HR {}", &[&r.value]) } else { r.name };
            let party: Vec<String> = r
                .party
                .iter()
                .map(|(n, w)| match ch::USE_WEAPONS.get(*w as usize) {
                    _ if *w == gc::PARTY_PALICO => trf("{} (Palico)", &[n]),
                    Some(c) => format!("{n} ({})", tr(c)),
                    None => n.clone(),
                })
                .collect();
            HistoryRow {
                date: format!("{:04}-{:02}-{:02}", r.year, r.month, r.day).into(),
                what: what.into(),
                quest: quest.into(),
                party: party.join(", ").into(),
                bad: matches!(r.kind, 8 | 9),
            }
        })
        .collect()
}

pub(super) fn quests_page(ui: &AppWindow, st: &State) {
    let api = ui.global::<Api>();
    let c = Char::new(st.save(), st.slot);
    let tabs = quest_tabs();
    // the categories, then the Arena records and the history log
    let tab = view(|v| v.quest_tab).min(tabs.len() + 1);
    let mut labels = tabs.clone();
    labels.push(tr("Arena records").into());
    labels.push(tr("History").into());
    api.set_quest_tabs(strings(labels));
    api.set_quest_tab(tab as i32);
    api.set_quest_arena(tab == tabs.len());
    api.set_quest_history(tab == tabs.len() + 1);
    if tab == tabs.len() + 1 {
        api.set_quest_log(model(history_rows(st)));
        api.set_quest_summary(tr("Your Guild Card's last ten records").into());
        api.set_quests(model(vec![]));
        return;
    }
    if tab == tabs.len() {
        api.set_arena(keep(api.get_arena(), arena_rows(st)));
        api.set_quest_summary(tr("Best times and sets of the Arena quests").into());
        api.set_quests(model(vec![]));
        return;
    }
    api.set_quest_selected(view(|v| v.quest_sel.len()) as i32);
    let cat = tabs.get(tab).cloned().unwrap_or_default();
    let qs = category_quests(&cat);
    let base = st.base();
    let total = qs.len();
    let done = qs.iter().filter(|q| c.quest(QuestBit::Cleared, q.index)).count();
    let rows = quest_rows(st, &cat, &qs);
    // the Guild Card's counts for this category, kept in step with the cleared quests
    let mut kinds: Vec<usize> = qs.iter().filter_map(|q| character::card_kind(q)).collect();
    kinds.sort_unstable();
    kinds.dedup();
    let mut summary = trf("{}: {} / {} cleared · confirmed in game except where marked", &[&cat, &num(done as i64), &num(total as i64)]);
    if !kinds.is_empty() {
        let counts: Vec<String> =
            kinds.iter().map(|&k| format!("{} {}", tr(character::QUEST_KINDS[k]), num(character::card_quests(st.save(), base, k)))).collect();
        summary.push_str(" · ");
        summary.push_str(&trf("Guild Card completions: {}", &[&counts.join(", ")]));
    }
    api.set_quest_summary(summary.into());
    api.set_quests(keep(api.get_quests(), rows));
}

/// A category's quests in the order of its tab: by deviant, rank, then number.
fn category_quests(cat: &str) -> Vec<&'static mhgu_save::data::Quest> {
    let mut qs: Vec<_> = assets::quests().into_iter().filter(|q| q.category == cat).collect();
    // G ranks by their name, the mod's Apex EX after them
    qs.sort_by_key(|q| (deviant_of(q.index).unwrap_or(0), q.rank.parse::<u32>().unwrap_or(99), q.rank == "EX", q.rank.clone(), q.id));
    qs
}

/// The rows of a category's tab (`qs` from category_quests): a header per rank or deviant
/// and its quests, under the page's search, Missing only and selection.
fn quest_rows(st: &State, cat: &str, qs: &[&'static mhgu_save::data::Quest]) -> Vec<QuestRow> {
    let c = Char::new(st.save(), st.slot);
    let (search, missing, sel) = view(|v| (v.quest_search.to_lowercase(), v.quest_missing, v.quest_sel.clone()));
    let base = st.base();
    let mut rows = vec![];
    let mut group = String::from("\0");
    for q in qs {
        let cl = c.quest(QuestBit::Cleared, q.index);
        if (missing && cl) || (!search.is_empty() && !q.name.to_lowercase().contains(&search) && !q.id.to_string().contains(&search)) {
            continue;
        }
        let g = quest_group(q);
        if g != group {
            group = g.clone();
            let members: Vec<_> = qs.iter().filter(|x| quest_group(x) == g).collect();
            let open = members.iter().any(|x| !c.quest(QuestBit::Cleared, x.index));
            let (label, action) = match deviant_of(q.index) {
                Some(d) if cat == "Special Permit" => (DEVIANTS[d].to_string(), tr("Mark all cleared").to_string()),
                _ if q.rank.is_empty() => (cat.to_string(), tr("Mark all cleared").to_string()),
                _ => (format!("{cat} {}★", q.rank), trf("Mark {}★ cleared", &[&q.rank])),
            };
            let cleared = members.iter().filter(|x| c.quest(QuestBit::Cleared, x.index)).count();
            rows.push(QuestRow {
                header: true,
                name: format!("{label} · {} / {}", cleared, members.len()).into(),
                group: g.into(),
                action: if open { action } else { String::new() }.into(),
                ..Default::default()
            });
        }
        let (lock, locked) = if cl {
            (String::new(), false)
        } else if assets::de_quest(q.index).is_some() {
            de_lock(&c, q)
        } else {
            lock_text(&c.lock(q.id))
        };
        // its own bits: a byte holds eight quests' flags
        let changed = [mhgu_save::progress::CLEARED, mhgu_save::progress::SEEN, mhgu_save::progress::FAILED]
            .iter()
            .any(|&o| st.save().bit(base + o, q.index) != st.orig().bit(base + o, q.index));
        rows.push(QuestRow {
            index: q.index as i32,
            id: q.id as i32,
            name: q.name.clone().into(),
            sub: format!("#{}{}", q.id, if lock.is_empty() { String::new() } else { format!(" · {lock}") }).into(),
            cleared: cl,
            seen: c.quest(QuestBit::Seen, q.index),
            failed: c.quest(QuestBit::Failed, q.index),
            locked,
            prowler: q.prowler,
            changed,
            was: if changed { st.was(Target::Quest(q.index)) } else { String::new() }.into(),
            header: false,
            group: SharedString::default(),
            action: SharedString::default(),
            selected: sel.contains(&q.index),
        });
    }
    rows
}

pub(super) fn wire_quests(ui: &AppWindow, st: &Shared) {
    // quests
    on!(ui, st, on_select_quest_tab, |ui, s, i: i32| {
        view(|v| {
            v.quest_tab = i as usize;
            v.quest_sel.clear();
        });
        ui.global::<Api>().set_quest_selecting(false);
        let _ = &s;
    });
    // the phone's selection mode
    on!(ui, st, on_quest_select, |ui, s, index: i32, on: bool| {
        view(|v| {
            if on {
                v.quest_sel.insert(index as usize);
            } else {
                v.quest_sel.remove(&(index as usize));
            }
        });
        let _ = (&ui, &s);
    });
    on!(ui, st, on_quest_select_group, |ui, s, group: SharedString| {
        let cat = quest_tabs().get(view(|v| v.quest_tab)).cloned().unwrap_or_default();
        let members: Vec<usize> = assets::quests().into_iter().filter(|q| q.category == cat && quest_group(q) == group.as_str()).map(|q| q.index).collect();
        view(|v| v.quest_sel.extend(members));
        let _ = (&ui, &s);
    });
    on!(ui, st, on_quest_select_none, |ui, s| {
        view(|v| v.quest_sel.clear());
        ui.global::<Api>().set_quest_selecting(false);
        let _ = &s;
    });
    on!(ui, st, on_quest_mark_selected, |ui, s, cleared: bool| {
        let picked: Vec<usize> = view(|v| std::mem::take(&mut v.quest_sel)).into_iter().collect();
        ui.global::<Api>().set_quest_selecting(false);
        if picked.is_empty() || refused(&ui, quest_conf(picked.iter().copied())) {
            return;
        }
        let slot = s.slot;
        let n = picked.len() as i64;
        let e = Edit {
            key: String::new(),
            title: if cleared {
                trn("{} quest marked cleared", "{} quests marked cleared", n, &[&num(n)])
            } else {
                trn("{} quest marked not cleared", "{} quests marked not cleared", n, &[&num(n)])
            },
            detail: tr("Quests").into(),
            note: if cleared { tr("Completed quest sets are recorded too, as the game does").into() } else { String::new() },
            conf: quest_conf(picked.iter().copied()),
            targets: vec![],
        };
        s.edit(e, |sv, _| {
            let mut c = Char::new(sv, slot);
            let todo: Vec<usize> = picked.iter().copied().filter(|&i| c.quest(QuestBit::Cleared, i) != cleared).collect();
            if cleared {
                c.clear_quests(&todo);
            } else {
                for &i in &todo {
                    c.set_quest(QuestBit::Cleared, i, false);
                }
            }
            todo.into_iter().map(Target::Quest).collect()
        });
    });
    on!(ui, st, on_filter_quests, |ui, s| {
        let api = ui.global::<Api>();
        view(|v| {
            v.quest_search = api.get_quest_search().to_string();
            v.quest_missing = api.get_quest_missing();
        });
        let _ = &s;
    });
    on!(ui, st, on_set_quest, |ui, s, index: i32, bit: SharedString, on: bool| {
        let which = match bit.as_str() {
            "seen" => QuestBit::Seen,
            "failed" => QuestBit::Failed,
            _ => QuestBit::Cleared,
        };
        if refused(&ui, quest_conf([index as usize])) {
            return;
        }
        let slot = s.slot;
        let t = Target::Quest(index as usize);
        let title = t.label(s.save(), slot);
        let mut sets = vec![];
        let mut e = Edit::one(t, title, quest_conf([index as usize]));
        e.key = format!("{}:{bit}", t.key());
        s.edit(e, |sv, _| {
            let mut c = Char::new(sv, slot);
            if which == QuestBit::Cleared && on {
                sets = c.clear_quests(&[index as usize]);
            } else {
                c.set_quest(which, index as usize, on);
            }
            vec![]
        });
        if !sets.is_empty()
            && let Some(o) = s.ops.last_mut()
        {
            o.note = tr("Also completes its quest set, as the game does").into();
        }
        let _ = &ui;
    });
    on!(ui, st, on_quest_bulk, |ui, s, group: SharedString| {
        let tabs = quest_tabs();
        let cat = tabs.get(view(|v| v.quest_tab)).cloned().unwrap_or_default();
        let slot = s.slot;
        let members: Vec<usize> = assets::quests().into_iter().filter(|q| q.category == cat && quest_group(q) == group.as_str()).map(|q| q.index).collect();
        if refused(&ui, quest_conf(members.iter().copied())) {
            return;
        }
        let label = match group.split_once(':') {
            Some(("dev", d)) => {
                trf("{} quests marked cleared", &[&d.parse::<usize>().ok().and_then(|d| DEVIANTS.get(d)).map(|&d| tr(d)).unwrap_or(tr("Deviant"))])
            }
            Some((_, r)) if !r.is_empty() => trf("{} {}★ quests marked cleared", &[&cat, &r]),
            _ => trf("{} quests marked cleared", &[&cat]),
        };
        let e = Edit {
            key: String::new(),
            title: label,
            detail: tr("Quests").into(),
            note: tr("Completed quest sets are recorded too, as the game does").into(),
            conf: quest_conf(members.iter().copied()),
            targets: vec![],
        };
        s.edit(e, |sv, _| {
            let mut c = Char::new(sv, slot);
            let todo: Vec<usize> = members.iter().copied().filter(|&i| !c.quest(QuestBit::Cleared, i)).collect();
            c.clear_quests(&todo);
            todo.into_iter().map(Target::Quest).collect()
        });
        let _ = &ui;
    });
}

/// The phone interface's pager: the models of the tab a swipe is bringing in (peek.rs), the
/// categories first, then the Arena records and the history log, as quests_page builds them.
#[cfg(any(target_os = "android", feature = "mobile"))]
pub(super) fn peek_quests(ui: &AppWindow, st: &State, tab: usize) {
    let peek = ui.global::<crate::QuestsPeek>();
    let tabs = quest_tabs();
    if tab == tabs.len() + 1 {
        peek.set_log(model(history_rows(st)));
    } else if tab == tabs.len() {
        peek.set_arena(model(arena_rows(st)));
    } else if let Some(cat) = tabs.get(tab) {
        peek.set_quests(model(quest_rows(st, cat, &category_quests(cat))));
    }
}
