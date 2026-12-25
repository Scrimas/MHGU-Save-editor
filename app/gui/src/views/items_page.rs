//! The Items page: its models and the callbacks that edit it.

use super::*;

/// The Wystone picker's choices after No Wystone: the types in the order of the mod's picker
/// (module/wystone_ui.c s_order).
const WYSTONE_CHOICES: [u8; 15] = [1, 3, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// A Wystone slot's stone by its item's name ("Brace Wystone"), or No Wystone.
pub fn wystone_name(v: Option<u8>) -> String {
    match v {
        Some(t) => assets::item_name(items::wystone_item(t)),
        None => tr("No Wystone").into(),
    }
}

pub(super) fn store_of(ui: &AppWindow) -> Store {
    if ui.global::<Api>().get_item_store() == 1 { Store::Pouch } else { Store::Box }
}

pub(super) fn items_page(ui: &AppWindow, st: &State) {
    let api = ui.global::<Api>();
    let s = st.save();
    let base = st.base();
    let store = store_of(ui);
    let all = items::all(s, base, store);
    let rows = item_rows(st, store, &all);
    api.set_item_used(all.iter().filter(|x| !x.is_empty()).count() as i32);
    api.set_item_total(all.len() as i32);
    api.set_item_free(all.iter().position(|x| x.is_empty()).map_or(-1, |i| i as i32));
    api.set_item_slots(keep(api.get_item_slots(), rows));
    // runs of empty loadouts fold into one row (C8, reorder.rs)
    let slots: Vec<reorder::Slot> = (0..items::LOADOUT_N)
        .map(|k| {
            let l = items::loadout(s, base, k);
            let used: Vec<String> = l.items.iter().filter(|x| x.0 != 0).map(|x| format!("{} ×{}", assets::item_name(x.0), x.1)).collect();
            let changed = st.changed(base + items::LOADOUTS + items::LOADOUT_SZ * k, items::LOADOUT_SZ);
            reorder::Slot { name: l.name, sub: used.join(", "), used: !used.is_empty(), changed }
        })
        .collect();
    // the header counts the loadouts on their tab
    if api.get_item_store() == 2 {
        api.set_item_used(slots.iter().filter(|l| l.used).count() as i32);
        api.set_item_total(slots.len() as i32);
    }
    reorder::show(ui, reorder::List::Loadouts, slots);
    // the Definitive Edition's Wystones (the Pouch tab), on its saves only
    api.set_wystones_on(assets::de_on());
    api.set_wystones(strings(std::iter::once(None).chain(WYSTONE_CHOICES.map(Some)).map(wystone_name)));
    let choice = |k| items::wystone(s, base, k).map_or(0, |v| 1 + WYSTONE_CHOICES.iter().position(|&c| c == v).unwrap_or(0) as i32);
    api.set_wystone_sel(model((0..items::WYSTONE_SLOTS).map(choice).collect()));
    api.set_was_wystones(st.was(Target::Wystones).into());
    // the loadout being edited: its 32 pouch positions
    let sel = view(|v| v.loadout_sel);
    api.set_loadout_sel(sel);
    if (0..items::LOADOUT_N as i32).contains(&sel) {
        let k = sel as usize;
        let l = items::loadout(s, base, k);
        let lo = base + items::LOADOUTS + items::LOADOUT_SZ * k;
        api.set_loadout_name(l.name.clone().into());
        api.set_loadout_was(st.was(Target::Loadout(k)).into());
        let slots: Vec<ItemSlot> = l
            .items
            .iter()
            .enumerate()
            .map(|(j, &(id, n))| {
                let (img, has) = if id == 0 { (Image::default(), false) } else { icon(assets::item_icon(id)) };
                let o = lo + items::LOADOUT_NAME + 4 * j;
                let changed = st.changed(o, 4);
                let was = if changed {
                    let (oid, on) = items::loadout(st.orig(), base, k).items[j];
                    if oid == 0 { tr("Empty").to_string() } else { format!("{} ×{on}", assets::item_name(oid)) }
                } else {
                    String::new()
                };
                ItemSlot {
                    slot: j as i32,
                    id: id as i32,
                    name: if id == 0 { "".into() } else { assets::item_name(id).into() },
                    count: n as i32,
                    max: if id == 0 { 0 } else { assets::item_max(id, Store::Pouch) as i32 },
                    icon: img,
                    has_icon: has,
                    changed,
                    was: was.into(),
                    warning: crate::warnings::item(id, n, Store::Pouch).unwrap_or_default().into(),
                }
            })
            .collect();
        api.set_loadout_slots(keep(api.get_loadout_slots(), slots));
    }
    picker(ui);
}

/// The slots of the item box or the pouch (`all`, as items::all reads them) under the
/// page's search, which the two share.
fn item_rows(st: &State, store: Store, all: &[Stack]) -> Vec<ItemSlot> {
    let base = st.base();
    let f = view(|v| v.item_filter.to_lowercase());
    let off = if store == Store::Box { items::BOX } else { items::POUCH };
    all.iter()
        .enumerate()
        .filter(|(_, x)| f.is_empty() || (!x.is_empty() && assets::item_name(x.id).to_lowercase().contains(&f)))
        .map(|(i, x)| {
            let (img, has) = if x.is_empty() { (Image::default(), false) } else { icon(assets::item_icon(x.id)) };
            // past GU's last slot: Definitive Edition's room
            let (at, len) = if store == Store::Box && i >= items::BOX_N { (items::de_slot(st.save(), base, i), 4) } else { (base + off + 19 * i / 8, 3) };
            let changed = st.changed(at, len) && !st.was(Target::Item(store, i)).is_empty();
            ItemSlot {
                slot: i as i32,
                id: x.id as i32,
                name: if x.is_empty() { "".into() } else { assets::item_name(x.id).into() },
                count: x.count as i32,
                max: if x.is_empty() { 0 } else { assets::item_max(x.id, store) as i32 },
                icon: img,
                has_icon: has,
                changed,
                was: if changed { st.was(Target::Item(store, i)) } else { String::new() }.into(),
                warning: crate::warnings::item(x.id, x.count as u16, store).unwrap_or_default().into(),
            }
        })
        .collect()
}

pub(super) fn picker(ui: &AppWindow) {
    let f = view(|v| v.picker_filter.to_lowercase());
    let n = assets::names();
    // loadouts fill the pouch: its carry limits apply
    let store = if ui.global::<Api>().get_item_store() == 2 { Store::Pouch } else { store_of(ui) };
    let mut v: Vec<PickItem> = vec![];
    let count = if n.items.is_empty() { 1900 } else { n.items.len() };
    for id in 1..count.min(items::MAX_ID as usize + 1) {
        let name = assets::item_name(id as u16);
        if n.items.get(id).is_some_and(|x| x.is_empty() || x == "(None)" || x.starts_with('-')) || !assets::item_offered(id as u16) {
            continue;
        }
        if !f.is_empty() && !name.to_lowercase().contains(&f) && id.to_string() != f {
            continue;
        }
        let (img, has) = icon(assets::item_icon(id as u16));
        let max = assets::item_max(id as u16, store) as i32;
        v.push(PickItem { id: id as i32, name: name.into(), icon: img, has_icon: has, sub: SharedString::default(), max });
        if v.len() >= 400 {
            break;
        }
    }
    ui.global::<Api>().set_pick_items(model(v));
}

pub(super) fn wire_items(ui: &AppWindow, st: &Shared) {
    let api = ui.global::<Api>();
    // items
    on!(ui, st, on_filter_items, |ui, s, t: SharedString| {
        view(|v| v.item_filter = t.to_string());
        let _ = (&ui, &s);
    });
    {
        let w = ui.as_weak();
        api.on_search_picker(move |t| {
            view(|v| v.picker_filter = t.to_string());
            if let Some(ui) = w.upgrade() {
                picker(&ui);
            }
        });
    }
    on!(ui, st, on_set_item, |ui, s, slot: i32, id: i32, count: i32| {
        let store = store_of(&ui);
        let t = Target::Item(store, slot as usize);
        let title = t.label(s.save(), s.slot);
        // above the item's limit is written too, with a warning (warnings::item)
        s.edit(Edit::one(t, title, Conf::Confirmed), |sv, base| {
            items::set(sv, base, store, slot as usize, Stack { id: id as u16, count: count.clamp(0, items::MAX_COUNT as i32) as u8 });
            vec![]
        });
    });
    on!(ui, st, on_select_loadout, |ui, s, k: i32| {
        view(|v| v.loadout_sel = k);
        let _ = (&ui, &s);
    });
    // a loadout is one value: its edits merge, its name follows the game's "Set NN"
    on!(ui, st, on_set_loadout_item, |ui, s, j: i32, id: i32, count: i32| {
        let k = view(|v| v.loadout_sel);
        if !(0..items::LOADOUT_N as i32).contains(&k) || !(0..items::LOADOUT_ITEMS as i32).contains(&j) {
            return;
        }
        let (k, j) = (k as usize, j as usize);
        let t = Target::Loadout(k);
        let title = t.label(s.save(), s.slot);
        s.edit(Edit::one(t, title, Conf::Confirmed), |sv, base| {
            let mut l = items::loadout(sv, base, k);
            l.items[j] = if id <= 0 || count <= 0 { (0, 0) } else { (id as u16, count.clamp(1, items::MAX_COUNT as i32) as u16) };
            if l.name.is_empty() && l.items.iter().any(|x| x.0 != 0) {
                l.name = format!("Set {:02}", k + 1);
            }
            items::set_loadout(sv, base, k, &l);
            vec![]
        });
        let _ = &ui;
    });
    on!(ui, st, on_set_loadout_name, |ui, s, name: SharedString| {
        let k = view(|v| v.loadout_sel);
        if !(0..items::LOADOUT_N as i32).contains(&k) {
            return;
        }
        let k = k as usize;
        let t = Target::Loadout(k);
        let title = t.label(s.save(), s.slot);
        s.edit(Edit::one(t, title, Conf::Confirmed), |sv, base| {
            let mut l = items::loadout(sv, base, k);
            l.name = name.trim().to_string();
            items::set_loadout(sv, base, k, &l);
            vec![]
        });
        let _ = &ui;
    });
    // choice i of the Wystone picker (0 No Wystone) in slot k (2, 3: the Prowler's)
    on!(ui, st, on_set_wystone, |ui, s, k: i32, i: i32| {
        if !(0..items::WYSTONE_SLOTS as i32).contains(&k) || !(0..=WYSTONE_CHOICES.len() as i32).contains(&i) {
            return;
        }
        let (k, v) = (k as usize, (i > 0).then(|| WYSTONE_CHOICES[i as usize - 1]));
        if let Some(t) = v
            && !items::wystone_allowed(s.save(), s.base(), k, t)
        {
            toast(&ui, trf("Not changed: the other slot has {}", &[&wystone_name(items::wystone(s.save(), s.base(), k ^ 1))]), true);
            return;
        }
        let title = Target::Wystones.label(s.save(), s.slot);
        s.edit(Edit::one(Target::Wystones, title, Conf::Confirmed), |sv, base| {
            items::set_wystone(sv, base, k, v);
            vec![]
        });
    });
    on!(ui, st, on_item_bulk, |ui, s, what: SharedString| {
        let id = bulk_id(&ui, &format!("items:{what}"));
        apply_plan(&ui, &mut s, &id);
    });
}

/// The phone interface's pager: the models of the tab a swipe is bringing in (peek.rs).
#[cfg(feature = "phone")]
pub(super) fn peek_items(ui: &AppWindow, st: &State, tab: usize) {
    // (the loadouts' models are built whatever the tab)
    let store = match tab {
        0 => Store::Box,
        1 => Store::Pouch,
        _ => return,
    };
    let all = items::all(st.save(), st.base(), store);
    let p = ui.global::<Api>();
    p.set_item_free(all.iter().position(|x| x.is_empty()).map_or(-1, |i| i as i32));
    p.set_item_slots(model(item_rows(st, store, &all)));
}
