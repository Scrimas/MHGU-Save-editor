//! The Monsters page: its models and the callbacks that edit it.

use super::*;

/// Large monster that can still get a crown.
pub(super) fn misses_crown(i: usize, r: monsters::Record) -> bool {
    let c = monsters::crowns(i, r);
    monsters::meta(i).size_record && monsters::meta(i).family_of.is_none() && (!c.mini && !monsters::meta(i).fixed_size || c.large < 2)
}

/// A class of data/monster-sizes.csv in the interface language.
pub(super) fn class_name(c: &str) -> &str {
    match c {
        "Bird Wyvern" => tr("Bird Wyvern"),
        "Brute Wyvern" => tr("Brute Wyvern"),
        "Elder Dragon" => tr("Elder Dragon"),
        "Fanged Beast" => tr("Fanged Beast"),
        "Flying Wyvern" => tr("Flying Wyvern"),
        "Leviathan" => tr("Leviathan"),
        _ => c,
    }
}

pub(super) fn monsters_page(ui: &AppWindow, st: &State) {
    let api = ui.global::<Api>();
    let s = st.save();
    let base = st.base();
    let (f, large, missing) = view(|v| (v.monster_filter.to_lowercase(), v.monster_large, v.monster_missing));
    let t = tables();
    let mut n_large = 0;
    let mut listed = 0;
    let was = |i: usize, m: Mon| -> SharedString { st.was(Target::Monster(i, m)).into() };
    let rows: Vec<MonsterRow> = t
        .monsters
        .iter()
        .filter(|m| !m.name.is_empty() && !m.name.starts_with("dummy"))
        .filter(|m| !(106..=112).contains(&m.index))
        .filter_map(|m| {
            let meta = monsters::meta(m.index);
            let r = monsters::get(s, base, m.index);
            n_large += m.large as usize;
            listed += meta.crown_awards as usize;
            if (large && !m.large) || (missing && !misses_crown(m.index, r)) {
                return None;
            }
            let name = assets::monster_name(m.index).unwrap_or(&m.name);
            if !f.is_empty() && !name.to_lowercase().contains(&f) {
                return None;
            }
            let (img, has) = icon(assets::monster_icon(m.index));
            let crown = monsters::crowns(m.index, r);
            let mut sub = vec![format!("#{}", m.index)];
            if !meta.class.is_empty() {
                sub.push(class_name(&meta.class).to_string());
            } else if !m.large {
                sub.push(tr("small monster").into());
            }
            if let Some(h) = meta.family_of {
                sub.push(trf("size kept by {}", &[&assets::monster_name(h).unwrap_or(&t.monsters[h - 1].name)]));
            } else if let Some(b) = meta.base_cm.filter(|_| meta.size_record && r.max > 0 && r.min > 0) {
                sub.push(format!("{:.0}–{:.0} cm", b * r.min as f32 / 100.0, b * r.max as f32 / 100.0));
            }
            let thresholds = if meta.fixed_size {
                tr("fixed size: any record is gold").to_string()
            } else {
                trf("mini ≤ {} % · silver ≥ {} % · gold ≥ {} %", &[&meta.mini_le, &meta.silver_ge, &meta.gold_ge])
            };
            let notes = monsters::notes(s, base, m.index);
            let changed = st.changed(base + monsters::HUNTS + 2 * m.index, 2)
                || st.changed(base + monsters::CAPTURES + 2 * m.index, 2)
                || st.changed(base + monsters::SIZES + 4 * m.index, 4)
                || meta.notes_bit.is_some_and(|b| st.changed(base + monsters::NOTES + b / 8, 1));
            let w = |f: Mon| if changed { was(m.index, f) } else { SharedString::default() };
            let mut warning: Vec<String> = vec![];
            for f in [Mon::Hunts, Mon::Captures, Mon::Min, Mon::Max] {
                if let Some(x) = crate::warnings::monster(m.index, &r, f).filter(|x| !warning.contains(x)) {
                    warning.push(x);
                }
            }
            Some(MonsterRow {
                index: m.index as i32,
                name: name.into(),
                icon: img,
                has_icon: has,
                large: m.large,
                has_size: meta.size_record,
                sub: sub.join(" · ").into(),
                hunts: r.hunts as i32,
                captures: r.captures as i32,
                min: r.min as i32,
                max: r.max as i32,
                mini: crown.mini,
                crown: crown.large as i32,
                notes: notes.unwrap_or(false),
                has_notes: notes.is_some(),
                thresholds: thresholds.into(),
                was_hunts: w(Mon::Hunts),
                was_captures: w(Mon::Captures),
                was_min: w(Mon::Min),
                was_max: w(Mon::Max),
                was_notes: w(Mon::Notes),
                changed,
                warning: warning.join("; ").into(),
            })
        })
        .collect();
    let mut rows = rows;
    if assets::de_on() {
        rows.extend(de_rows(st, &f, missing));
    }
    api.set_monster_summary(
        trf("{} large monsters, {} of them on the Guild Card list · {} shown · confirmed in game except where marked", &[&n_large, &listed, &rows.len()])
            .into(),
    );
    api.set_monsters(keep(api.get_monsters(), rows));
}

/// The row index of `monsters::DE_MONSTERS[k]` (GU's monsters are 1-137).
const DE_ROW: usize = 1000;

/// MHGU Definitive Edition's monsters, after GU's on its saves: a fixed slot's numbers in
/// GU's arrays, a leased one's in the mod's store (read-only when another tool's data is
/// there). DERIVED.
fn de_rows(st: &State, f: &str, missing: bool) -> Vec<MonsterRow> {
    let (s, o, base) = (st.save(), st.orig(), st.base());
    monsters::DE_MONSTERS
        .iter()
        .enumerate()
        .filter_map(|(k, m)| {
            let r = monsters::de_get(s, base, m)?;
            let crown = monsters::de_crowns(m, r);
            let crowned = matches!(m.size, Some((_, Some(_))));
            if missing && !(crowned && (!crown.mini || crown.large < 2)) {
                return None;
            }
            let name = assets::de_monster_name(m);
            if !f.is_empty() && !name.to_lowercase().contains(f) {
                return None;
            }
            let mut sub = vec![tr("Definitive Edition").to_string()];
            if let Some(b) = m.size.map(|x| x.0).filter(|_| r.max > 0 && r.min > 0) {
                sub.push(format!("{:.0}–{:.0} cm", b * r.min as f32 / 100.0, b * r.max as f32 / 100.0));
            }
            let at = |x: f32| ((x + 0.005) * 100.0) as u16;
            let thresholds = match m.size {
                Some((_, Some([mi, si, go]))) => trf("mini ≤ {} % · silver ≥ {} % · gold ≥ {} %", &[&at(mi), &at(si), &at(go)]),
                _ => tr("no crowns").into(),
            };
            let notes = monsters::de_notes(s, base, m);
            let changed = monsters::de_get(o, base, m) != Some(r) || notes != monsters::de_notes(o, base, m);
            let w = |x: Mon| if changed { st.was(Target::DeMonster(k, x)).into() } else { SharedString::default() };
            Some(MonsterRow {
                index: (DE_ROW + k) as i32,
                name: name.into(),
                icon: Image::default(),
                has_icon: false,
                large: true,
                has_size: m.size.is_some(),
                sub: sub.join(" · ").into(),
                hunts: r.hunts as i32,
                captures: r.captures as i32,
                min: r.min as i32,
                max: r.max as i32,
                mini: crown.mini,
                crown: crown.large as i32,
                notes: notes.unwrap_or(false),
                has_notes: notes.is_some(),
                thresholds: thresholds.into(),
                was_hunts: w(Mon::Hunts),
                was_captures: w(Mon::Captures),
                was_min: w(Mon::Min),
                was_max: w(Mon::Max),
                was_notes: w(Mon::Notes),
                changed,
                warning: SharedString::default(),
            })
        })
        .collect()
}

pub(super) fn wire_monsters(ui: &AppWindow, st: &Shared) {
    // monsters
    on!(ui, st, on_filter_monsters, |ui, s| {
        let api = ui.global::<Api>();
        view(|v| {
            v.monster_filter = api.get_monster_filter().to_string();
            v.monster_large = api.get_monster_large_only();
            v.monster_missing = api.get_monster_missing();
        });
        let _ = &s;
    });
    on!(ui, st, on_set_monster, |ui, s, i: i32, field: SharedString, v: i32| {
        let i = i as usize;
        let f = field.as_str();
        let m = match f {
            "hunts" => Mon::Hunts,
            "captures" => Mon::Captures,
            "min" => Mon::Min,
            "max" => Mon::Max,
            _ => Mon::Notes,
        };
        if let Some(k) = i.checked_sub(DE_ROW) {
            // the counts were read in game, the sizes and the Notes bits not
            let conf = if matches!(m, Mon::Hunts | Mon::Captures) { Conf::Confirmed } else { Conf::Derived };
            if refused(&ui, conf) {
                return;
            }
            let t = Target::DeMonster(k, m);
            let title = t.label(s.save(), s.slot);
            let d = &monsters::DE_MONSTERS[k];
            let mut kept = true;
            s.edit(Edit::one(t, title, conf), |sv, base| {
                if m == Mon::Notes {
                    monsters::de_set_notes(sv, base, d, v != 0);
                    return vec![];
                }
                let Some(r) = monsters::de_get(sv, base, d) else { return vec![] };
                let (r, more) = with_field(r, m, v.clamp(0, 9999) as u16);
                kept = monsters::de_set(sv, base, d, r);
                more.into_iter().map(|x| Target::DeMonster(k, x)).collect()
            });
            if !kept {
                toast(&ui, tr("Not changed: the mod's store is full or holds another tool's data"), true);
            }
            return;
        }
        let t = Target::Monster(i, m);
        let title = t.label(s.save(), s.slot);
        s.edit(Edit::one(t, title, Conf::Confirmed).note(tr("Also rebuilds the Guild Card monster log")), |sv, base| {
            if m == Mon::Notes {
                monsters::set_notes(sv, base, i, v != 0);
                return vec![];
            }
            let (r, more) = with_field(monsters::get(sv, base, i), m, v.clamp(0, 9999) as u16);
            monsters::set(sv, base, i, r);
            more.into_iter().map(|x| Target::Monster(i, x)).collect()
        });
        let _ = &ui;
    });
}

/// Record `r` with field `m` set to `v`, and the other size field it moves along.
fn with_field(mut r: monsters::Record, m: Mon, v: u16) -> (monsters::Record, Vec<Mon>) {
    let mut more = vec![];
    match m {
        Mon::Hunts => r.hunts = v,
        Mon::Captures => r.captures = v,
        Mon::Min => {
            r.min = v;
            if r.max < v {
                r.max = v;
                more.push(Mon::Max);
            }
        }
        _ => {
            r.max = v;
            if r.min == 0 || r.min > v {
                r.min = v.min(r.min.max(1));
                more.push(Mon::Min);
            }
        }
    }
    (r, more)
}
