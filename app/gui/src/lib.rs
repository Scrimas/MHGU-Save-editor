//! The editor: the desktop binary (src/main.rs) runs [`run`]; the phone's app (app/android)
//! loads this library and starts it with `android::start`.

#[cfg(feature = "phone")]
mod android;
#[cfg(feature = "desktop")]
mod arrows;
mod assets;
#[cfg(all(target_os = "linux", feature = "desktop"))]
mod desktop;
mod diff;
mod fix;
mod fmt;
#[cfg(feature = "desktop")]
mod focus;
mod goals;
mod i18n;
#[cfg(feature = "desktop")]
mod nav;
mod platform;
#[cfg(all(target_os = "macos", feature = "desktop"))]
mod quit;
#[cfg(all(target_os = "linux", feature = "desktop"))]
mod scroll;
mod settings;
#[cfg(all(windows, feature = "desktop"))]
mod shortcuts;
mod state;
mod system;
mod targets;
mod theme;
mod ui;
mod update;
mod views;
mod warnings;

use state::State;
use std::cell::RefCell;
use std::rc::Rc;
#[cfg(feature = "desktop")]
use ui::{ComponentHandle, Model, VecModel};
use ui::{ModelRc, SharedString};

#[cfg(feature = "desktop")]
slint::include_modules!();
#[cfg(feature = "phone")]
#[allow(clippy::all)]
mod api {
    use crate::ui::*;
    include!(concat!(env!("OUT_DIR"), "/api.rs"));
}
#[cfg(feature = "phone")]
use {
    api::*,
    ui::{AppWindow, Confidence},
};

pub type Shared = Rc<RefCell<State>>;

#[cfg(feature = "desktop")]
pub fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

#[cfg(feature = "phone")]
pub fn model<T>(v: Vec<T>) -> ModelRc<T> {
    v.into()
}

/// `v` written into the list model `cur` in place when the row count is the same. Every
/// callback refreshes the page: a new model would make its list drop and rebuild every
/// row, losing the keyboard focus and re-placing the scrolled view (a virtual ListView
/// re-estimates its rows). Only the rows that changed update.
#[cfg(feature = "desktop")]
pub fn keep<T: Clone + PartialEq + 'static>(cur: ModelRc<T>, v: Vec<T>) -> ModelRc<T> {
    if let Some(m) = cur.as_any().downcast_ref::<VecModel<T>>()
        && m.row_count() == v.len()
    {
        for (i, x) in v.into_iter().enumerate() {
            if m.row_data(i).as_ref() != Some(&x) {
                m.set_row_data(i, x);
            }
        }
        return cur;
    }
    model(v)
}

/// (the phone's screens compare the rows themselves)
#[cfg(feature = "phone")]
pub fn keep<T>(_: ModelRc<T>, v: Vec<T>) -> ModelRc<T> {
    model(v)
}

pub fn strings(v: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    model(v.into_iter().map(SharedString::from).collect())
}

#[cfg(feature = "desktop")]
pub fn run() -> Result<(), slint::PlatformError> {
    {
        // the interface size is read when the window is made
        settings::apply_scale();
        #[cfg(target_os = "linux")]
        desktop::install();
        #[cfg(windows)]
        if let Some(exe) = update::target() {
            shortcuts::repair(&exe);
        }
        update::cleanup();
        // Settings' "Drawing": the software renderer, unless the environment picks one
        let mut backend = slint::BackendSelector::new();
        if settings::get().renderer == "software" && std::env::var_os("SLINT_BACKEND").is_none() {
            backend = backend.renderer_name("software".into());
        }
        backend.select()?;
        // Wayland app id / X11 class, so the desktop can match the window to its icon and
        // rules: it needs the platform to exist and no window yet.
        #[cfg(all(unix, not(target_os = "macos")))]
        slint::set_xdg_app_id("mhgu-save-editor")?;
    }
    let ui = AppWindow::new()?;
    // the language set, else the system's (Slint picks the same one for the window)
    i18n::set(&ui, i18n::index(&settings::get().language));
    #[cfg(target_os = "linux")]
    scroll::install(ui.window());
    #[cfg(not(target_os = "linux"))]
    focus::install(ui.window());
    let st: Shared = Rc::new(RefCell::new(State::default()));
    let api = ui.global::<Api>();
    api.set_assets_ok(assets::available());
    views::wire(&ui, &st);
    nav::install(&ui);
    arrows::install(&ui);
    // quitting with staged changes asks first (S11)
    let asks = {
        let w = ui.as_weak();
        let st = st.clone();
        move || {
            let Some(ui) = w.upgrade() else { return false };
            let ask = !st.borrow().ops.is_empty() && !views::quitting();
            if ask {
                ui.global::<Api>().set_quit_open(true);
                // the Dock quits a minimized app too: the question must be seen
                #[cfg(target_os = "macos")]
                ui.window().set_minimized(false);
            }
            ask
        }
    };
    #[cfg(target_os = "macos")]
    quit::install(asks.clone());
    ui.window().on_close_requested(move || if asks() { slint::CloseRequestResponse::KeepWindowShown } else { slint::CloseRequestResponse::HideWindow });

    // arguments: save file ("-" for none), start page, snapshot steps (used for screenshots)
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(p) = args.first().filter(|p| *p != "-") {
        views::open(&ui, &st, std::path::Path::new(p));
    } else if args.is_empty()
        && settings::get().reopen_last
        && let Some(p) = settings::get().recent.first().filter(|p| p.is_file())
    {
        views::open(&ui, &st, p);
    }
    if let Some(page) = args.get(1) {
        api.set_page(page.as_str().into());
        views::refresh(&ui, &st.borrow());
        // the "Save opened" toast would cover the page; toasts of the steps stay
        api.set_toast("".into());
        steps(&ui, page, args.get(2).map_or("", String::as_str));
    } else if std::env::var_os("MHGU_SNAPSHOT").is_none() {
        if settings::get().check_updates {
            views::check_update(&ui, false);
        }
        views::show_changes(&ui);
    }
    // after the save's toast, which would cover its own
    views::fit_scale(&ui);
    // MHGU_SNAPSHOT=out.png: render the window to a PNG and quit (for checking the UI
    // without capturing the screen). Waits until the compositor has sized the window:
    // maximized, or the same size for a second (a sized floating window, e.g. parked
    // off-screen), at most 8 s (a slow first page delays mapping); then it settles.
    let snapshot_timer = slint::Timer::default();
    if let Some(out) = std::env::var_os("MHGU_SNAPSHOT") {
        let w = ui.as_weak();
        let start = std::time::Instant::now();
        let ready = std::cell::Cell::new(None::<std::time::Instant>);
        let size = std::cell::Cell::new((slint::PhysicalSize::default(), 0u32));
        snapshot_timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(250), move || {
            let Some(ui) = w.upgrade() else { return };
            let t = start.elapsed().as_millis();
            let now = ui.window().size();
            let (last, same) = size.get();
            size.set((now, if now == last { same + 1 } else { 0 }));
            if ready.get().is_none() && t >= 1500 && (ui.window().is_maximized() || same >= 4 || t >= 8000) {
                ready.set(Some(std::time::Instant::now()));
            }
            if !ready.get().is_some_and(|r| r.elapsed().as_millis() >= 800) {
                return;
            }
            match ui.window().take_snapshot() {
                Ok(buf) => {
                    let img = image::RgbaImage::from_raw(buf.width(), buf.height(), buf.as_bytes().to_vec()).unwrap();
                    if let Err(e) = img.save_with_format(&out, image::ImageFormat::Png) {
                        eprintln!("snapshot: {e}");
                    }
                }
                Err(e) => eprintln!("snapshot: {e}"),
            }
            let _ = slint::quit_event_loop();
        });
    }
    let r = ui.run();
    // where "Start on: the last page used" opens the next time
    let page = api.get_page();
    if std::env::var_os("MHGU_SNAPSHOT").is_none() && targets::PAGES.iter().any(|p| p.0 == page.as_str()) {
        settings::update(|s| s.last_page = page.into());
    }
    r
}

/// Put the UI in a given state for a screenshot: comma-separated steps run in order.
///   slot:N  tab:N  sel:N  store:N  loadout:N  owner:N  filter:F  large  missing  search:S  add:<category>:<id>
///   goal:<id>  char:<field>:<value>  monster:<index>:<field>:<value>  item:<slot>:<id>:<count>
///   set:N  arts:<where>:<field>:<slot>:<value>  pigment:<where>:<part>:<hex>
///   unlock:<map * 1024 + bit>:<0|1>  pet:<k>:<name|costume|adopted>:<value>  moofah:<k>:<v>
///   moofah-gifts:<v>  deviant:<d>:<permits|points|waiting|levels>:<v>
///   remove-card:<slot>  option:<id>:<v>  chat-show:<g>  phrase:<auto|phrase>:<i>:<text>
///   goto:<key>  undo-all  review  write  dowrite  toastact  snapshots  quit  popup:<name>
///   fill:<expanded|compact>:<tab>
///   theme:light|dark  update (asks GitHub, as Settings' Check now)
///   section:<n> (the Settings section shown, with popup:settings)  install:<n> (with
///   section:5, the install dialog for version n of the list once GitHub listed it)
#[cfg(feature = "desktop")]
fn steps(ui: &AppWindow, page: &str, list: &str) {
    let api = ui.global::<Api>();
    for step in list.split(',').filter(|s| !s.is_empty()) {
        let num = |s: &str| s.parse::<i32>().unwrap_or(-1);
        let parts: Vec<&str> = step.split(':').collect();
        match (page, &parts[..]) {
            (_, &["slot", n]) => api.invoke_select_slot(num(n)),
            (_, &["characters"]) => api.set_characters_open(true),
            (_, &["copy", a, b]) => api.invoke_slot_copy(num(a), num(b)),
            ("quests", &["tab", n]) => api.invoke_select_quest_tab(num(n)),
            ("cards", &["tab", n]) => api.invoke_select_card_tab(num(n)),
            ("options", &["tab", n]) => api.invoke_select_option_tab(num(n)),
            ("palicoes", &["tab", n]) => api.invoke_select_palico_tab(num(n)),
            (_, &["remove-card", n]) => api.invoke_remove_card(num(n)),
            (_, &["option", id, v]) => api.invoke_set_option(id.into(), num(v)),
            (_, &["chat-show", g]) => api.invoke_show_chat_group(num(g)),
            (_, &["phrase", auto, i, text]) => api.invoke_set_phrase(auto == "auto", num(i), text.into()),
            (_, &["tab", n]) => api.invoke_select_collection(num(n)),
            ("palicoes", &["sel", n]) => api.invoke_select_palico(num(n)),
            ("advanced", &["sel", n]) => api.invoke_select_field(num(n)),
            ("database", &["sel", n]) => api.invoke_select_db(num(n)),
            ("unlocks", &["sel", n]) => api.invoke_select_unlock(num(n)),
            (_, &["unlock", key, on]) => api.invoke_set_unlock(num(key), on == "1"),
            (_, &["pet", k, field, v]) => api.invoke_set_pet(num(k), field.into(), v.into()),
            (_, &["moofah", k, v]) => api.invoke_set_moofah(num(k), num(v)),
            (_, &["moofah-gifts", v]) => api.invoke_set_moofah_gifts(num(v)),
            (_, &["deviant", d, what, v]) => api.invoke_set_deviant(num(d), what.into(), num(v)),
            ("unlocks", &["missing"]) => {
                api.set_unlock_missing(true);
                api.invoke_filter_unlocks();
            }
            (_, &["db", kind, n]) => api.invoke_open_db(kind.into(), num(n)),
            ("database", &["edit", kind, n]) => api.invoke_show_in_editor(kind.into(), num(n)),
            (_, &["sel", n]) => api.invoke_select_equip(num(n)),
            (_, &["store", n]) => {
                api.set_item_store(num(n));
                api.invoke_filter_items("".into());
            }
            (_, &["loadout", n]) => api.invoke_select_loadout(num(n)),
            (_, &["owner", n]) => {
                api.set_equip_owner(num(n));
                api.invoke_filter_equip(api.get_equip_filter());
            }
            ("requests", &["filter", f]) => {
                api.set_request_filter(f.into());
                api.invoke_filter_requests();
            }
            ("advanced", &["filter", f]) => api.invoke_filter_fields(f.into()),
            ("monsters", &["filter", f]) => {
                api.set_monster_filter(f.into());
                api.invoke_filter_monsters();
            }
            (_, &["filter", f]) => {
                api.set_equip_filter(f.into());
                api.invoke_filter_equip(f.into());
            }
            (_, &["large"]) => {
                api.set_monster_large_only(true);
                api.invoke_filter_monsters();
            }
            ("quests", &["missing"]) => {
                api.set_quest_missing(true);
                api.invoke_filter_quests();
            }
            ("collections", &["missing"]) => {
                api.set_check_missing(true);
                api.invoke_filter_checks();
            }
            ("monsters", &["missing"]) => {
                api.set_monster_missing(true);
                api.invoke_filter_monsters();
            }
            ("quests", &["search", q]) => {
                api.set_quest_search(q.into());
                api.invoke_filter_quests();
            }
            ("database", &["search", q]) => {
                api.set_db_search(q.into());
                api.invoke_filter_db();
            }
            ("equipment", &["search", q]) => {
                api.set_equip_search(q.into());
                api.invoke_search_equip_list(q.into());
            }
            (_, &["add", cat, id]) => {
                if let Some(c) = api.get_equip_categories().iter().position(|c| c == cat) {
                    api.set_equip_category(c as i32);
                    api.invoke_put_equip(-1, num(id));
                }
            }
            (_, &["goal", ..]) => api.invoke_apply_preview(parts[1..].join(":").into()),
            // the field may hold colons ("char:use:0:3:12", "char:quests:6:12")
            (_, &["char", ref field @ .., v]) if !field.is_empty() => api.invoke_set_character(field.join(":").into(), num(v)),
            (_, &["monster", i, field, v]) => api.invoke_set_monster(num(i), field.into(), num(v)),
            (_, &["arena", q, set, t]) => api.invoke_set_arena(num(q), num(set), num(t)),
            ("palicoes", &["entry", kind, slot, id, on]) => api.invoke_set_palico_entry(kind.into(), num(slot), num(id), on == "1"),
            ("palicoes", &["look", key, v]) => api.invoke_set_palico_look(key.into(), num(v)),
            ("character", &["look", key, v]) => api.invoke_set_look(key.into(), num(v)),
            ("equipment", &["set", n]) => api.invoke_select_set(num(n)),
            (_, &["arts", at, field, slot, v]) => api.invoke_set_arts(num(at), field.into(), num(slot), num(v)),
            (_, &["pigment", at, part, hex]) => api.invoke_set_pigment(num(at), num(part), hex.into()),
            ("character", &["colour", key, hex]) => api.invoke_set_look_colour(key.into(), hex.into()),
            (_, &["item", slot, id, n]) => api.invoke_set_item(num(slot), num(id), num(n)),
            (_, &["goto", ..]) => api.invoke_goto(parts[1..].join(":").into()),
            (_, &["undo-all"]) => api.invoke_undo_all(),
            (_, &["review"]) => api.set_review_open(true),
            // the Fill box dialog in its expanded or compact view, on a tab
            (_, &["fill", view, tab]) => {
                api.invoke_fill_show();
                api.invoke_fill_set_compact(view == "compact");
                api.invoke_fill_select_tab(num(tab).max(0));
            }
            (_, &["fix"]) => api.invoke_fix_show(),
            (_, &["fix-apply"]) => api.invoke_fix_apply(),
            (_, &["write"]) => {
                api.invoke_check_emulator();
                api.set_write_open(true);
            }
            // the Write dialog's blocked state without starting the emulator
            (_, &["running"]) => {
                api.set_emulator_running(true);
                api.set_emulator_name("Ryujinx".into());
            }
            (_, &["snapshots"]) => {
                api.invoke_list_snapshots();
                api.set_snapshots_open(true);
            }
            (_, &["quit"]) => api.set_quit_open(true),
            (_, &["install", n]) => views::install_when_listed(ui, num(n)),
            (_, &["section", n]) => {
                api.set_settings_section(num(n));
                views::settings_section(ui);
            }
            (_, &["update"]) => views::check_update(ui, true),
            // write with a snapshot (point XDG_DATA_HOME elsewhere for tests), then press
            // the toast's button
            (_, &["dowrite"]) => {
                api.invoke_write(true);
            }
            (_, &["toastact"]) => api.invoke_toast_act(),
            (_, &["theme", s]) => api.set_force_scheme(s.into()),
            // after the page exists and has its size
            (_, &["popup", name]) => {
                let (w, name) = (ui.as_weak(), SharedString::from(name));
                slint::Timer::single_shot(std::time::Duration::from_millis(400), move || {
                    if let Some(ui) = w.upgrade() {
                        ui.global::<Api>().set_snapshot_popup(name.clone());
                    }
                });
            }
            _ => eprintln!("unknown step {step:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    //! Drive the real UI callbacks headless. Needs MHGU_TEST_SAVE (a copy of `0/system`)
    //! and `cargo test -- --ignored`; writes only to a temporary copy of its folder.
    use super::*;
    use ui::{ComponentHandle, Model};

    fn window() -> AppWindow {
        #[cfg(feature = "desktop")]
        {
            i_slint_backend_testing::init_no_event_loop();
            let ui = AppWindow::new().unwrap();
            // the tests look for the English labels, whatever the system's language
            i18n::set(&ui, 0);
            ui
        }
        #[cfg(feature = "phone")]
        AppWindow::new()
    }

    /// The test save's folder copied to a temporary one (`tag` names it) and opened in a
    /// headless window.
    fn opened(tag: &str) -> (AppWindow, Shared, std::path::PathBuf) {
        let p = std::env::var_os("MHGU_TEST_SAVE").expect("set MHGU_TEST_SAVE to a copy of 0/system");
        let src = std::path::Path::new(&p).parent().unwrap().parent().unwrap();
        let dir = std::env::temp_dir().join(format!("mhgu-ui-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for c in ["0", "1"] {
            std::fs::create_dir_all(dir.join(c)).unwrap();
            for f in ["system", "system_backup"] {
                std::fs::copy(src.join(c).join(f), dir.join(c).join(f)).unwrap();
            }
        }
        let ui = window();
        let st: Shared = Rc::new(RefCell::new(State::default()));
        views::wire(&ui, &st);
        views::open(&ui, &st, &dir.join("0/system"));
        (ui, st, dir)
    }

    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn characters_and_palicoes_move() {
        let (ui, st, dir) = opened("chars");
        let api = ui.global::<Api>();
        let used = |k: usize| st.borrow().save().slot_used(k);
        let pals = |k: usize| {
            let s = st.borrow();
            (0..mhgu_save::palico::LIST_N).filter(|&i| !mhgu_save::palico::is_empty(s.save(), s.save().base(k), i)).count()
        };
        let name = api.get_slots().row_data(0).unwrap().name;
        // slot 1 copied over slot 3: one edit, listed as the slot, old → new
        api.invoke_slot_copy(0, 2);
        assert_eq!(api.get_change_count(), 1);
        assert!(used(2));
        assert_eq!(api.get_slots().row_data(2).unwrap().name, name);
        let c = api.get_changes().row_data(0).unwrap();
        assert!(c.single && c.title == "Character slot 3" && c.new.starts_with(name.as_str()), "{c:?}");
        // a Palico of slot 1 into the copy, its equipment with it
        api.set_page("palicoes".into());
        views::refresh(&ui, &st.borrow());
        let n = pals(2);
        api.invoke_palico_copy(2);
        assert_eq!(api.get_change_count(), 2);
        assert_eq!(pals(2), n + 1);
        // Undo all: the file as read
        api.invoke_undo_all();
        assert!(!st.borrow().save().is_dirty());
        // a swap keeps the character shown: it moves to the other slot
        api.invoke_slot_swap(0, 2);
        assert_eq!(st.borrow().slot, 2);
        assert_eq!(api.get_slots().row_data(2).unwrap().name, name);
        api.invoke_undo_all();
        // delete: the slot is empty; Undo on the field puts it back
        api.invoke_select_slot(0);
        api.invoke_slot_delete(0);
        assert!(!used(0));
        api.invoke_undo_value("slot:0".into());
        assert!(used(0) && !st.borrow().save().is_dirty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// My Sets, Palico sets and what the hunter has on: each edit stages one value, the
    /// models follow, and Undo on the field puts the file's bytes back.
    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn sets_and_arts() {
        use mhgu_save::sets;
        let (ui, st, dir) = opened("sets");
        let api = ui.global::<Api>();
        let base = st.borrow().base();
        // an unused My Set takes what the hunter has on
        api.set_page("equipment".into());
        api.set_equip_owner(2);
        let free = (0..sets::MY_SETS_N).find(|&k| !sets::my_set(st.borrow().save(), base, k).used()).unwrap();
        api.invoke_select_set(free as i32);
        assert!(!api.get_set_detail().used);
        api.invoke_set_from_current();
        assert!(api.get_set_detail().used);
        assert_eq!(sets::my_set(st.borrow().save(), base, free).arts, sets::arts(st.borrow().save(), base));
        // its style, then its name; then no weapon: no class to check the arts against
        api.invoke_set_arts(0, "style".into(), 0, 1);
        assert_eq!(api.get_set_detail().arts.slots, 3);
        api.invoke_set_set_name("Test".into());
        assert_eq!(api.get_set_detail().name, "Test");
        api.invoke_set_set_piece(0, 0);
        assert_eq!(sets::my_set(st.borrow().save(), base, free).gear[0], sets::NO_BOX);
        api.invoke_undo_all();
        assert!(!st.borrow().save().is_dirty());
        // a Palico set's piece names it; Undo on the field
        api.set_equip_owner(3);
        api.invoke_select_set(0);
        if api.get_set_detail().pieces.row_data(0).unwrap().choices.row_count() > 1 {
            api.invoke_set_set_piece(0, 1);
            assert_eq!(api.get_set_detail().name, "Set 01");
            api.invoke_undo_value("palset:0".into());
            assert!(!st.borrow().save().is_dirty());
        }
        // what the hunter has on: a custom colour, a style with fewer slots
        api.set_page("character".into());
        views::refresh(&ui, &st.borrow());
        api.invoke_set_pigment(-1, 0, "#2060C0".into());
        assert_eq!(api.get_char_pigment().row_data(0).unwrap().hex, "#2060C0");
        assert!(!api.get_was_pigment().is_empty());
        api.invoke_set_arts(-1, "style".into(), 0, 3);
        assert_eq!(api.get_char_arts().slots, 1);
        api.invoke_undo_value("pigment".into());
        api.invoke_undo_value("arts".into());
        assert!(!st.borrow().save().is_dirty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The Unlocks page: an entry stages its map, a Lab upgrade takes its supply set
    /// along, the pets and Moofahs; each Undo puts the file's bytes back, and every
    /// unlock goal runs to nothing left.
    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn unlocks_page() {
        use mhgu_save::unlocks;
        let (ui, st, dir) = opened("unlocks");
        let api = ui.global::<Api>();
        let base = st.borrow().base();
        api.set_page("unlocks".into());
        views::refresh(&ui, &st.borrow());
        assert!(api.get_unlock_rows().row_count() > 15);
        // Lab upgrade 10 (Heal Supplies: Pro Kit) off: its supply set 9 follows
        let lab = unlocks::find("lab").unwrap();
        let installed = unlocks::on(st.borrow().save(), base, lab, 10);
        api.invoke_set_unlock((lab * 1024 + 10) as i32, !installed);
        assert_eq!(unlocks::on(st.borrow().save(), base, lab, 10), !installed);
        if installed {
            assert!(!st.borrow().save().bit(base + unlocks::SUPPLY, 9));
        }
        // a pet adopted, a Moofah petted to 6
        api.invoke_select_unlock(4);
        assert!(api.get_unlock_pets() && api.get_pets().row_count() == 4);
        let adopted = unlocks::adopted(st.borrow().save(), base, 1);
        api.invoke_set_pet(1, "adopted".into(), if adopted { "0" } else { "1" }.into());
        api.invoke_set_pet(2, "name".into(), "Bacon".into());
        assert_eq!(api.get_pets().row_data(2).unwrap().name, "Bacon");
        api.invoke_set_moofah(0, 6);
        assert_eq!(api.get_moofahs().row_data(0), Some(6));
        for key in ["unlock:lab", "pet:1", "pet:2", "moofahs"] {
            api.invoke_undo_value(key.into());
        }
        assert!(!st.borrow().save().is_dirty(), "{:?}", &st.borrow().save().diff()[..st.borrow().save().diff().len().min(6)]);
        // the unlock goals and a page-wide Unlock all
        let (mut s, slot) = (st.borrow().save().clone(), st.borrow().slot);
        for g in ["lab", "costumes", "songs", "combos", "gallery", "unlocks:all:14"] {
            goals::apply(g, &mut s, slot);
            assert!(goals::plan(g, &s, slot).targets.is_empty(), "{g} twice");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The counters: the quest counter takes the Courier's copy along, the caps hold,
    /// Moofah gifts at 10 grant their award, a locked place or Housekeeper is refused;
    /// each Undo puts the file's bytes back.
    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn counters() {
        use mhgu_save::progress::{self as pg, Char};
        use mhgu_save::unlocks;
        let (ui, st, dir) = opened("counters");
        let api = ui.global::<Api>();
        let (base, slot) = (st.borrow().base(), st.borrow().slot);
        api.set_page("character".into());
        views::refresh(&ui, &st.borrow());
        let n = api.get_character().quest_counter;
        api.invoke_set_character("quest-counter".into(), n + 5);
        api.invoke_set_character("courier-points".into(), 20000);
        {
            let b = st.borrow();
            let c = Char::new(b.save(), slot);
            assert_eq!(c.quest_counter(), n as u32 + 5);
            assert_eq!(b.save().u32(base + pg::COURIER_TALK), n as u32 + 5);
            assert_eq!(c.courier_points(), pg::MAX_COURIER_POINTS);
        }
        // Bherna is always open; the Soaratorium only once flag 1068 is set
        let start = unlocks::start_village(st.borrow().save(), base);
        api.invoke_set_character("start-village".into(), 4);
        let open = unlocks::place_open(st.borrow().save(), slot, 6);
        assert_eq!(unlocks::start_village(st.borrow().save(), base), if open { 6 } else { start });
        api.invoke_set_character("housekeeper".into(), 6);
        if !unlocks::housekeeper_available(st.borrow().save(), base, 6) {
            assert_ne!(unlocks::housekeeper(st.borrow().save(), base), 6);
        }
        api.invoke_set_deviant(0, "points".into(), 12345);
        api.invoke_set_deviant(0, "waiting".into(), 50);
        api.invoke_set_moofah_gifts(10);
        {
            let b = st.borrow();
            let c = Char::new(b.save(), slot);
            assert_eq!((c.permit_points(0, false), c.permit_points(0, true)), (pg::MAX_PERMIT_POINTS, 50));
            assert!(c.award(unlocks::MOOFAH_AWARD));
        }
        for key in ["quest-counter", "courier-points", "start-village", "housekeeper", "permit-points:0", "permit-wait:0", "moofah-gifts"] {
            api.invoke_undo_value(key.into());
        }
        assert!(!st.borrow().save().is_dirty(), "{:?}", &st.borrow().save().diff()[..st.borrow().save().diff().len().min(6)]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn cards_and_options() {
        use mhgu_save::{cards, options};
        let (ui, st, dir) = opened("cards");
        let api = ui.global::<Api>();
        let base = st.borrow().base();
        api.set_page("cards".into());
        api.invoke_select_card_tab(0);
        let rows = api.get_card_rows().row_count();
        assert!(rows >= 1);
        let second = cards::names(st.borrow().save(), base, cards::List::Stored).get(1).cloned();
        api.invoke_remove_card(0);
        let left = cards::names(st.borrow().save(), base, cards::List::Stored);
        assert_eq!(left.len(), rows - 1);
        assert_eq!(left.first(), second.as_ref());
        assert_eq!(api.get_page_counts().row_data(targets::page_index("cards")), Some(1));
        assert!(!api.get_was_cards().is_empty());

        api.set_page("options".into());
        api.invoke_set_option("opt:camera-angle".into(), 0);
        api.invoke_set_option("opt:camera-angle".into(), 9);
        api.invoke_set_option("brightness".into(), 99);
        api.invoke_set_option("language".into(), 4);
        api.invoke_show_chat_group(1);
        api.invoke_set_phrase(false, 3, "Over here!".into());
        api.invoke_set_auto_on(7, true);
        api.invoke_set_chat_group(0);
        {
            let b = st.borrow();
            let s = b.save();
            let cam = options::OPTIONS.iter().position(|o| o.id == "camera-angle").unwrap();
            assert_eq!(options::option(s, base, cam), 0, "a choice the option lacks is not written");
            assert_eq!(s.u8(options::BRIGHTNESS), options::MAX_BRIGHTNESS);
            assert_eq!(s.u8(options::LANGUAGE), 4);
            assert_eq!(options::phrase(s, base, false, 1, 3), "Over here!");
            assert!(options::auto_on(s, base, 1, 7));
            assert_eq!(options::chat_group(s, base), 0);
        }
        for key in ["cards:stored", "opt:camera-angle", "brightness", "language", "chat:phrase:1:3", "auto-on", "chat-group"] {
            api.invoke_undo_value(key.into());
        }
        assert!(!st.borrow().save().is_dirty(), "{:?}", &st.borrow().save().diff()[..st.borrow().save().diff().len().min(6)]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn palico_tabs() {
        use mhgu_save::{otomo, palico};
        let (ui, st, dir) = opened("palicoes");
        let api = ui.global::<Api>();
        let base = st.borrow().base();
        api.set_page("palicoes".into());
        // for hire: the same editor, Derived
        api.invoke_select_palico_tab(1);
        let first = api.get_palicoes().row_data(0).unwrap().index as usize;
        assert!(palico::for_hire(first));
        api.invoke_set_palico("level".into(), 12);
        assert_eq!(palico::get(st.borrow().save(), base, first).level, 12);
        // roles: the Palico picked first becomes the Prowler and leaves its other role
        api.invoke_select_palico_tab(2);
        assert_eq!(api.get_palico_fields().row_count(), otomo::ROLE_N + 2);
        let buddy = otomo::role(st.borrow().save(), base, 1);
        api.invoke_set_palico_field("pal-role:0".into(), 1);
        api.invoke_set_palico_field("palicoes-hired".into(), 250);
        api.invoke_select_palico_tab(4);
        api.invoke_set_palico_field("scouting:mode".into(), 2);
        {
            let b = st.borrow();
            let s = b.save();
            assert_eq!(otomo::role(s, base, 0), Some(0));
            if buddy == Some(0) {
                assert_eq!(otomo::role(s, base, 1), None);
            }
            assert_eq!(otomo::hired(s, base), otomo::HIRED_MAX);
            assert_eq!(otomo::request(s, base, 0), 2);
        }
        for key in [format!("palico:{first}:level"), "pal-role:0".into(), "pal-role:1".into(), "palicoes-hired".into(), "scouting:mode".into()] {
            api.invoke_undo_value(key.into());
        }
        assert!(!st.borrow().save().is_dirty(), "{:?}", &st.borrow().save().diff()[..st.borrow().save().diff().len().min(6)]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn edit_review_undo_write() {
        let (ui, st, dir) = opened("edit");
        let api = ui.global::<Api>();
        assert!(api.get_loaded());
        // (the phone's are the picked documents, android/source.rs)
        assert_eq!(api.get_write_targets().row_count(), if cfg!(feature = "desktop") { 4 } else { 0 });
        // the unlock goals find work on a played save, and after them nothing is left
        if assets::available() {
            let (mut s, slot) = (st.borrow().save().clone(), st.borrow().slot);
            for g in ["obtained", "smithy", "card"] {
                assert!(!goals::plan(g, &s, slot).targets.is_empty(), "{g}");
                goals::apply(g, &mut s, slot);
                assert!(goals::plan(g, &s, slot).targets.is_empty(), "{g} twice");
            }
        }

        api.set_page("monsters".into());
        views::refresh(&ui, &st.borrow());
        let row = |i: i32| api.get_monsters().iter().find(|m| m.index == i).unwrap();
        let old = row(48).hunts;
        // three spin-box steps on one field merge into one edit
        for v in [old + 1, old + 2, 777] {
            api.invoke_set_monster(48, "hunts".into(), v);
        }
        assert_eq!(api.get_change_count(), 1);
        assert_eq!(row(48).hunts, 777);
        assert!(row(48).changed);
        // the page shows the file's value; Review lists old → new; the nav counts it
        assert_eq!(row(48).was_hunts.as_str(), fmt::num(old));
        let c = api.get_changes().row_data(0).unwrap();
        assert!(c.single && c.old.as_str() == fmt::num(old) && c.new == "777" && c.title.ends_with("· Hunted"));
        assert_eq!(api.get_page_counts().row_data(targets::page_index("monsters")), Some(1));
        assert_eq!(api.get_value_count(), 1);
        api.invoke_set_monster(4, "captures".into(), 5);
        assert_eq!(api.get_change_count(), 2);
        // undo the first edit only: Arzuros back, Rathalos kept
        let first = api.get_changes().iter().last().unwrap().id;
        api.invoke_undo(first);
        assert_eq!(api.get_change_count(), 1);
        assert_eq!(row(48).hunts, old);
        assert_eq!(row(4).captures, 5);
        // an edit back to the original value disappears
        let orig4 = st.borrow().save().original().to_vec();
        api.invoke_set_monster(4, "captures".into(), {
            let s = mhgu_save::Save::from_bytes(orig4).unwrap();
            mhgu_save::monsters::get(&s, s.base(0), 4).captures as i32
        });
        assert_eq!(api.get_change_count(), 0);

        // equipment: add to the first free slot, replace it (one merged edit), remove it
        // again (no edit left); a worn slot is refused
        api.set_page("equipment".into());
        views::refresh(&ui, &st.borrow());
        let free = api.get_equip_free();
        assert!(free >= 0);
        let head = api.get_equip_categories().iter().position(|c| c == "Head").unwrap();
        api.set_equip_category(head as i32);
        api.invoke_search_equip("".into());
        let picks: Vec<i32> = api.get_pick_equip().iter().map(|p| p.id).collect();
        assert!(picks.len() > 100 && !picks.contains(&0));
        api.invoke_put_equip(-1, picks[0]);
        assert_eq!(api.get_change_count(), 1);
        assert_eq!((api.get_equip_detail().slot, api.get_equip_detail().kind.as_str()), (free, "Head"));
        api.invoke_put_equip(free, picks[1]);
        assert_eq!(api.get_change_count(), 1);
        assert_eq!(api.get_equip_detail().id, picks[1]);
        api.invoke_put_equip(free, 0);
        assert_eq!(api.get_change_count(), 0);
        let worn = {
            let s = st.borrow();
            s.save().u16(s.base() + mhgu_save::equipment::WORN) as i32
        };
        api.invoke_put_equip(worn, 0);
        assert_eq!(api.get_change_count(), 0);
        // a decoration that does not fit the free slots goes in with a warning, and out again
        if !assets::names().decos.is_empty() {
            let (s, base) = (st.borrow().save().clone(), st.borrow().base());
            let free_of = |i: usize| {
                let e = mhgu_save::equipment::get(&s, base, mhgu_save::equipment::Owner::Hunter, i);
                views::deco_slots(mhgu_save::equipment::Owner::Hunter, &e).unwrap_or(0).saturating_sub(views::deco_used(&e))
            };
            if let Some(i) = (0..mhgu_save::equipment::BOX_N).find(|&i| free_of(i) == 1) {
                api.invoke_select_equip(i as i32);
                api.invoke_set_equip("deco-add".into(), 2647); // Earplug Jwl 3: 3 slots
                assert_eq!(api.get_change_count(), 1);
                assert!(!api.get_equip_detail().warning.is_empty());
                assert!(!api.get_changes().row_data(0).unwrap().warning.is_empty(), "Review shows it too");
                api.invoke_set_equip("deco-remove".into(), api.get_equip_detail().decos.row_data(0).unwrap().index);
                assert_eq!(api.get_change_count(), 0);
                api.invoke_set_equip("deco-add".into(), 2638); // Antidote Jwl 1
                assert_eq!(api.get_change_count(), 1);
                assert_eq!(api.get_equip_detail().deco_used, api.get_equip_detail().deco_slots);
                api.invoke_set_equip("deco-remove".into(), api.get_equip_detail().decos.row_data(0).unwrap().index);
                assert_eq!(api.get_change_count(), 0);
            }
            // the Palico box takes gear like the hunter's
            api.set_equip_owner(1);
            views::refresh(&ui, &st.borrow());
            api.set_equip_category(0);
            api.invoke_search_equip("".into());
            let id = api.get_pick_equip().row_data(0).unwrap().id;
            api.invoke_put_equip(-1, id);
            assert_eq!(api.get_change_count(), 1);
            api.invoke_put_equip(api.get_equip_detail().slot, 0);
            assert_eq!(api.get_change_count(), 0);
            api.set_equip_owner(0);
        }

        // a goal is one edit of several values; one of them goes back on its own
        let money = goals::plan("money", st.borrow().save(), st.borrow().slot);
        api.invoke_apply_preview("money".into());
        assert_eq!(api.get_change_count(), if money.lines.is_empty() { 0 } else { 1 });
        let wyc = |s: &State| mhgu_save::character::get(s.save(), s.base()).wycademy;
        let wyc0 = {
            let s = st.borrow();
            mhgu_save::character::get(s.orig(), s.base()).wycademy
        };
        if money.lines.len() > 1 && wyc0 != mhgu_save::character::MAX_POINTS {
            api.invoke_undo_value("wycademy".into());
            assert_eq!(api.get_change_count(), 1);
            assert_eq!(wyc(&st.borrow()), wyc0);
            assert_eq!(st.borrow().ops[0].values.len(), money.lines.len() - 1);
        }
        // Undo all, then Redo brings the edits back
        let n = api.get_change_count();
        api.invoke_undo_all();
        assert_eq!(api.get_change_count(), 0);
        assert_eq!(st.borrow_mut().redo_all(), n as usize);
        views::refresh(&ui, &st.borrow());
        assert_eq!(api.get_change_count(), n);
        if system::running_emulators().is_empty() {
            assert!(api.invoke_write(false));
            assert_eq!(api.get_change_count(), 0);
            let s = mhgu_save::Save::from_bytes(std::fs::read(dir.join("1/system_backup")).unwrap()).unwrap();
            assert_eq!(mhgu_save::character::get(&s, s.base(0)).funds, 9_999_999);
            // after the write the file's values are the new "was" values: nothing staged
            assert_eq!(api.get_value_count(), 0);
        }

        // Confirmed only refuses a Derived edit, not a Confirmed one; off again, a Derived
        // one goes through
        settings::update(|s| s.confirmed_only = true);
        assert!(views::refused(&ui, state::Conf::Derived));
        assert!(!views::refused(&ui, state::Conf::Confirmed));
        settings::update(|s| s.confirmed_only = false);
        assert!(!views::refused(&ui, state::Conf::Derived));
        // requests are Confirmed: one goes through with Confirmed only on
        api.set_page("requests".into());
        api.set_request_filter("all".into());
        api.invoke_filter_requests();
        let r = api.get_requests().iter().find(|r| r.has_flags).unwrap();
        let before = api.get_change_count();
        settings::update(|s| s.confirmed_only = true);
        api.invoke_set_request(r.index, "accepted".into(), !r.accepted);
        settings::update(|s| s.confirmed_only = false);
        assert_eq!(api.get_change_count(), before + 1);

        // a Review entry of another character opens that character
        if st.borrow().save().slot_used(1) {
            api.invoke_select_slot(1);
            api.invoke_set_monster(48, "hunts".into(), 4321);
            api.invoke_select_slot(0);
            let key = api.get_changes().iter().map(|c| c.key).find(|k| k.starts_with("1|")).unwrap();
            api.invoke_goto(key);
            assert_eq!(st.borrow().slot, 1);
        }
        // Ctrl+Z takes back the latest change
        #[cfg(feature = "desktop")]
        {
            use slint::platform::{Key, WindowEvent};
            let n = api.get_change_count();
            ui.show().unwrap();
            let w = ui.window();
            w.dispatch_event(WindowEvent::KeyPressed { text: Key::Control.into() });
            w.dispatch_event(WindowEvent::KeyPressed { text: "z".into() });
            w.dispatch_event(WindowEvent::KeyReleased { text: "z".into() });
            w.dispatch_event(WindowEvent::KeyReleased { text: Key::Control.into() });
            assert_eq!(api.get_change_count(), n - 1);
        }
        // opening a save with staged changes asks first
        let n = api.get_change_count();
        views::open(&ui, &st, &dir.join("0/system"));
        assert_eq!(api.get_open_ask().as_str(), dir.join("0/system").display().to_string());
        assert_eq!(api.get_change_count(), n);
        api.invoke_open_confirmed();
        assert_eq!(api.get_change_count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The sidebar as a list: a click gives it the keyboard, plain arrows open the pages.
    #[cfg(feature = "desktop")]
    #[test]
    fn sidebar_arrows() {
        let ui = window();
        let api = ui.global::<Api>();
        api.set_loaded(true);
        api.set_slots(model(vec![SlotInfo { used: true, ..Default::default() }; 3]));
        sidebar_keys(&ui);
    }

    /// The Items page's More… menu (issue #5): a click on each entry reaches its action.
    #[cfg(feature = "desktop")]
    #[test]
    fn items_more_menu_clicks() {
        use i_slint_core::window::WindowInner;
        use slint::platform::{PointerEventButton, WindowEvent};
        let ui = window();
        nav::install(&ui);
        ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
        ui.show().unwrap();
        let api = ui.global::<Api>();
        let hits = Rc::new(RefCell::new(Vec::<String>::new()));
        let h = hits.clone();
        api.on_item_export(move || h.borrow_mut().push("export".into()));
        let h = hits.clone();
        api.on_item_import(move || h.borrow_mut().push("import".into()));
        let h = hits.clone();
        api.on_open_preview(move |id| {
            h.borrow_mut().push(id.to_string());
            false
        });
        api.set_loaded(true);
        api.set_slots(model(vec![SlotInfo { used: true, ..Default::default() }; 3]));
        api.set_page("items".into());
        let tick = || slint::platform::update_timers_and_animations();
        let click = |x: f32, y: f32| {
            let position = slint::LogicalPosition::new(x, y);
            ui.window().dispatch_event(WindowEvent::PointerMoved { position });
            focus::press(ui.window(), i_slint_core::lengths::LogicalPoint::new(x, y));
            ui.window().dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
            ui.window().dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
            tick();
        };
        click(5.0, 5.0);
        for _ in 0..30 {
            i_slint_backend_testing::testing_backend::mock_elapsed_time(20);
        }
        let r = arrows::rect_of(&ui, "More…").expect("a More… button on the Items page");
        for i in 0..5 {
            click(r.center().x, r.center().y);
            // the menu: 220 px wide, right-aligned, 4 px below, 4 px padding, 34 px rows
            click(r.max_x() - 110.0, r.min_y() + 32.0 + 8.0 + 34.0 * i as f32 + 17.0);
            // closed first, the action on the next turn of the event loop
            assert!(WindowInner::from_pub(ui.window()).active_popups().is_empty(), "entry {i} closes the menu");
            i_slint_backend_testing::testing_backend::mock_elapsed_time(5);
            assert_eq!(hits.borrow().len(), i + 1, "entry {i} acts");
        }
        assert_eq!(*hits.borrow(), ["items:sort", "items:max", "export", "import", "items:empty"]);
    }

    /// The Fill box dialog (issue #5): a category picked whole, less one item, fills that
    /// many empty slots as one Derived edit; the items are then in the box and obtained.
    /// The compact view opens the category shown.
    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn fill_box_dialog() {
        use mhgu_save::items::{self, Store};
        let (ui, st, dir) = opened("fill");
        let api = ui.global::<Api>();
        api.set_page("items".into());
        api.invoke_fill_show();
        assert!(api.get_fill_open());
        let used = api.get_fill_used();
        let free = items::BOX_N as i32 - used;
        let c = api.get_fill_cats().iter().find(|c| c.enabled && !c.done).expect("a category that fits");
        api.invoke_fill_select_cat(c.key.clone());
        api.invoke_fill_toggle_cat(c.key.clone());
        let n = api.get_fill_picked();
        assert!(n > 0 && n <= free, "{n} picked, {free} free");
        let shown = api.get_fill_cats().iter().find(|x| x.key == c.key).unwrap();
        assert!(shown.checked && !shown.partial);
        // one item left out: the category is partly picked
        let one = api.get_fill_items().iter().find(|i| i.on).expect("a picked item");
        api.invoke_fill_toggle_item(one.id);
        assert_eq!(api.get_fill_picked(), n - 1);
        assert!(api.get_fill_cats().iter().find(|x| x.key == c.key).unwrap().partial);
        // compact: the category shown opens with its items
        api.invoke_fill_set_compact(true);
        assert!(api.get_fill_cats().iter().any(|x| x.open && x.items.row_count() > 0));
        api.invoke_fill_set_compact(false);
        api.invoke_fill_set_count(10);
        api.invoke_fill_apply();
        assert!(!api.get_fill_open());
        let s = st.borrow();
        let v = items::all(s.save(), s.base(), Store::Box);
        assert_eq!(v.iter().filter(|x| !x.is_empty()).count() as i32, used + n - 1);
        assert!(!v.iter().any(|x| x.id == one.id as u16), "the item left out stays out");
        let added: Vec<_> = v.iter().filter(|x| x.count == 10).map(|x| x.id).collect();
        assert!(added.iter().all(|&id| items::obtained(s.save(), s.base(), id)));
        assert_eq!(api.get_change_count(), 1);
        drop(s);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A real broken save (2026-12-06) made again: 148 item box slots overwritten in `system`
    /// and whole in `system_backup`, a weapon only in the first, a loadout only in the second.
    /// Skipped without the asset pack: every item ID passes then, so no slot is garbage.
    #[cfg(feature = "desktop")]
    #[test]
    fn fix_save_dialog() {
        if !assets::available() {
            return;
        }
        use mhgu_save::equipment::{self, Entry, Kind, Owner};
        use mhgu_save::items::{self, Loadout, Stack, Store};
        let dir = state::tests::fake("fix-ui");
        let mut clean = mhgu_save::Save::from_bytes(std::fs::read(dir.join("0/system")).unwrap()).unwrap();
        let base = clean.base(0);
        let id = (1..).find(|&i| warnings::real_item(i)).unwrap();
        let (sword, kit) = (Entry::new(Kind::Weapon(0), 1), Loadout { name: "Kit 01".into(), items: vec![(id, 5)] });
        // both characters have a weapon to wear, in the box slot the blank save points at
        for k in 0..2 {
            let b = clean.base(k);
            equipment::set(&mut clean, b, Owner::Hunter, 0, &sword);
        }
        for i in 1216..1364 {
            items::set(&mut clean, base, Store::Box, i, Stack { id, count: 5 });
        }
        let (mut system, mut backup) = (clean.clone(), clean.clone());
        for i in 1216..1364 {
            system.set_bits(base + items::BOX, 19 * i, 19, 0x7_FFFF);
        }
        equipment::set(&mut system, base, Owner::Hunter, 674, &sword);
        items::set_loadout(&mut backup, base, 0, &kit);
        for c in ["0", "1"] {
            std::fs::write(dir.join(c).join("system"), &system.all()[..mhgu_save::save::FILE_SIZE]).unwrap();
            std::fs::write(dir.join(c).join("system_backup"), &backup.all()[..mhgu_save::save::FILE_SIZE]).unwrap();
        }
        let ui = window();
        let st: Shared = Rc::new(RefCell::new(State::default()));
        views::wire(&ui, &st);
        views::open(&ui, &st, &dir.join("0/system"));
        let api = ui.global::<Api>();
        api.invoke_fix_show();
        let found = api.get_fix_count();
        let row = |key: &str| api.get_fix_rows().iter().find(|r| r.key == key).unwrap_or_else(|| panic!("no row {key}"));
        let chosen = |r: FixRow| r.options.row_data(r.pick as usize).unwrap();
        let garbage = row("0|item:box:1216");
        assert!(garbage.on && garbage.label.contains("1217–1364"), "{}", garbage.label);
        assert!(chosen(garbage).contains("system_backup"));
        // past the folder, whose separator is the system's
        assert!(chosen(row("0|equip:hunter:674"))[2..].starts_with("system:"));
        assert!(chosen(row("0|loadout:0"))[2..].starts_with("system_backup:"));
        api.invoke_fix_apply();
        assert!(!api.get_fix_open());
        {
            let s = st.borrow();
            // the open save may have Definitive Edition's room after these
            assert_eq!(items::all(s.save(), base, Store::Box)[..items::BOX_N], items::all(&clean, base, Store::Box));
            assert_eq!(equipment::get(s.save(), base, Owner::Hunter, 674), sword);
            assert_eq!(items::loadout(s.save(), base, 0).name, kit.name);
        }
        assert_eq!(api.get_fix_count(), 0, "nothing broken is left");
        api.invoke_undo_all();
        assert_eq!(api.get_fix_count(), found);
        assert!(!st.borrow().save().is_dirty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The Fill box dialog's size button switches the view on the first click, focused or
    /// not (its focus catcher sat above the click area and took the first click).
    #[cfg(feature = "desktop")]
    #[test]
    fn fill_view_button_one_click() {
        use slint::platform::{PointerEventButton, WindowEvent};
        let ui = window();
        let st: Shared = Rc::new(RefCell::new(State::default()));
        views::wire(&ui, &st);
        ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
        ui.show().unwrap();
        let api = ui.global::<Api>();
        api.set_animate(false);
        api.set_fill_compact(false);
        api.set_fill_open(true);
        let click = |label: &str| {
            // an event builds what changed (the dialog, the other view)
            ui.window().dispatch_event(WindowEvent::PointerMoved { position: slint::LogicalPosition::new(1.0, 1.0) });
            slint::platform::update_timers_and_animations();
            let r = arrows::rect_of(&ui, label).unwrap_or_else(|| panic!("{label} button"));
            let position = slint::LogicalPosition::new(r.center().x, r.center().y);
            ui.window().dispatch_event(WindowEvent::PointerMoved { position });
            focus::press(ui.window(), i_slint_core::lengths::LogicalPoint::new(r.center().x, r.center().y));
            ui.window().dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
            ui.window().dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
            slint::platform::update_timers_and_animations();
        };
        click("Compact view");
        assert!(api.get_fill_compact(), "one click to the compact view");
        click("Expanded view");
        assert!(!api.get_fill_compact(), "one click back");
    }

    /// A file dragged from another app, as a backend delivers it to the DropArea: taken as
    /// a copy and opened on release (a missing file shows the open error), refused while a
    /// dialog is open.
    #[cfg(feature = "desktop")]
    #[test]
    fn dropped_file_opens() {
        use i_slint_core::input::BackendDragEvent;
        use i_slint_core::items::{AllowedDragActions, DragAction, DropEvent};
        use i_slint_core::window::WindowInner;
        let ui = window();
        let st: Shared = Rc::new(RefCell::new(State::default()));
        views::wire(&ui, &st);
        nav::install(&ui);
        ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
        ui.show().unwrap();
        let api = ui.global::<Api>();
        let p = std::env::temp_dir().join("mhgu-no-such-save").join("system");
        let drag = |drop: bool| {
            let mut event = DropEvent::default();
            event.data.set_file_paths([&p]);
            event.position = slint::LogicalPosition::new(700.0, 450.0);
            let allowed = AllowedDragActions { copy: true, move_: true, link: false };
            let e = if drop { BackendDragEvent::Drop { event, allowed } } else { BackendDragEvent::Move { event, allowed } };
            WindowInner::from_pub(ui.window()).process_drag_event(e).unwrap_or(DragAction::None)
        };
        api.set_settings_open(true);
        assert_eq!(drag(false), DragAction::None);
        api.set_settings_open(false);
        assert_eq!(drag(false), DragAction::Copy, "copy, never move");
        assert!(api.get_warning().is_empty());
        assert_eq!(drag(true), DragAction::Copy);
        assert!(api.get_warning().contains("mhgu-no-such-save"), "{}", api.get_warning());
    }

    /// The same with a save open: every page switch rebuilds the page's models.
    #[cfg(feature = "desktop")]
    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn sidebar_arrows_with_save() {
        use slint::platform::Key;
        let (ui, _st, dir) = opened("sidebar");
        nav::install(&ui);
        arrows::install(&ui);
        ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
        ui.show().unwrap();
        let api = ui.global::<Api>();
        // Ctrl+arrows: the pages and the tabs
        api.set_page("character".into());
        press(&ui, Key::DownArrow, true);
        assert_eq!(api.get_page(), "items");
        assert_eq!(api.get_item_store(), 0);
        press(&ui, Key::RightArrow, true);
        assert_eq!(api.get_item_store(), 1);
        press(&ui, Key::LeftArrow, true);
        press(&ui, Key::LeftArrow, true);
        assert_eq!(api.get_item_store(), 0);
        sidebar_keys(&ui);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The mouse's Back/Forward walk the tabs shown as well as the pages.
    #[cfg(feature = "desktop")]
    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn back_forward_tabs() {
        let (ui, _st, dir) = opened("history");
        nav::install(&ui);
        ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
        ui.show().unwrap();
        let (api, tabs) = (ui.global::<Api>(), ui.global::<Tabs>());
        // an event builds the page shown (its TabBar reports its tab), as input does
        let tick = || {
            ui.window().dispatch_event(slint::platform::WindowEvent::PointerMoved { position: slint::LogicalPosition::new(5.0, 5.0) });
            slint::platform::update_timers_and_animations();
        };
        api.set_page("items".into());
        tick();
        assert_eq!(api.get_item_store(), 0);
        tabs.invoke_select("items".into(), 2);
        tick();
        api.set_page("database".into());
        tick();
        let place = || (api.get_page().to_string(), api.get_item_store());
        nav::step(false);
        tick();
        assert_eq!(place(), ("items".into(), 2));
        nav::step(false);
        tick();
        assert_eq!(place(), ("items".into(), 0));
        nav::step(true);
        tick();
        assert_eq!(place(), ("items".into(), 2));
        nav::step(true);
        tick();
        assert_eq!(api.get_page(), "database");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Plain arrows walk a page's list: the row that gets the keyboard is picked, so its
    /// detail follows; Up comes back.
    #[cfg(feature = "desktop")]
    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn arrows_walk_lists() {
        use slint::platform::Key;
        let (ui, _st, dir) = opened("arrows");
        arrows::install(&ui);
        ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
        ui.show().unwrap();
        let api = ui.global::<Api>();
        let key = |k: Key| press(&ui, k, false);
        let lists: [(&str, &dyn Fn() -> i32); 2] = [("advanced", &|| api.get_field_sel()), ("palicoes", &|| api.get_palico().index)];
        for (page, sel) in lists {
            api.set_page(page.into());
            slint::platform::update_timers_and_animations();
            let before = sel();
            // from the window: through the fields above the list to its rows
            let mut n = 0;
            while sel() == before && n < 12 {
                key(Key::DownArrow);
                n += 1;
            }
            let first = sel();
            assert_ne!(first, before, "{page}: the arrows reach the list");
            key(Key::DownArrow);
            let second = sel();
            assert_ne!(second, first, "{page}: Down picks the next row");
            key(Key::UpArrow);
            assert_eq!(sel(), first, "{page}: Up comes back");
            // nothing focused for the next page
            let inner = i_slint_core::window::WindowInner::from_pub(ui.window());
            let focused = inner.focus_item.borrow().upgrade();
            if let Some(f) = focused {
                inner.set_focus_item(&f, false, i_slint_core::input::FocusReason::Programmatic);
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Walking a long list: the view glides ahead of the picked row, keeping at least a
    /// whole row in sight beyond it, and never jumps back the other way.
    #[cfg(feature = "desktop")]
    #[test]
    #[ignore = "needs MHGU_TEST_SAVE"]
    fn arrows_scroll_margin() {
        use slint::platform::Key;
        let (ui, _st, dir) = opened("margin");
        arrows::install(&ui);
        ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
        ui.show().unwrap();
        let api = ui.global::<Api>();
        let settle = || {
            for _ in 0..12 {
                i_slint_backend_testing::testing_backend::mock_elapsed_time(20);
            }
        };
        for page in ["advanced", "database"] {
            api.set_page(page.into());
            slint::platform::update_timers_and_animations();
            let mut last = 0.0;
            let mut moved = false;
            for (k, n) in [(Key::DownArrow, 40), (Key::UpArrow, 25)] {
                let down = k == Key::DownArrow;
                for i in 0..n {
                    press(&ui, k, false);
                    // half way through the glide, then settled
                    i_slint_backend_testing::testing_backend::mock_elapsed_time(60);
                    let Some((mid, _, _)) = arrows::probe(&ui) else { continue };
                    settle();
                    let (y, row, list) = arrows::probe(&ui).unwrap();
                    let line = format!(
                        "{page} {:?} {i}: view {last:.0} → {mid:.0} → {y:.0}, row {:.0}..{:.0} in {:.0}..{:.0}",
                        k,
                        row.min_y(),
                        row.max_y(),
                        list.min_y(),
                        list.max_y()
                    );
                    if down {
                        assert!(last <= mid + 0.5 && mid <= y + 0.5, "{line}: moved back");
                        if y > 0.5 {
                            assert!(row.max_y() + row.height() <= list.max_y() + 0.5, "{line}: no row in sight below");
                        }
                    } else {
                        assert!(last + 0.5 >= mid && mid + 0.5 >= y, "{line}: moved back");
                        if y > 0.5 {
                            assert!(row.min_y() - row.height() >= list.min_y() - 0.5, "{line}: no row in sight above");
                        }
                    }
                    moved |= y > 0.5;
                    last = y;
                }
            }
            assert!(moved, "{page}: the list scrolled");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A key press as winit hands it over: the focus hook first, Ctrl around it if asked.
    #[cfg(feature = "desktop")]
    fn press(ui: &AppWindow, k: slint::platform::Key, ctrl: bool) {
        use slint::platform::{Key, WindowEvent};
        let send = |k: Key, down: bool| {
            let text = SharedString::from(k);
            ui.window().dispatch_event(if down { WindowEvent::KeyPressed { text } } else { WindowEvent::KeyReleased { text } });
        };
        arrows::refocus(ui.window());
        if ctrl {
            send(Key::Control, true);
        }
        send(k, true);
        send(k, false);
        if ctrl {
            send(Key::Control, false);
        }
        slint::platform::update_timers_and_animations();
    }

    /// Clicks a page of the sidebar as winit does (the focus hook first), then walks the
    /// pages with plain arrows.
    #[cfg(feature = "desktop")]
    fn sidebar_keys(ui: &AppWindow) {
        use slint::platform::{Key, PointerEventButton, WindowEvent};
        ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
        ui.show().unwrap();
        let api = ui.global::<Api>();
        let tick = || slint::platform::update_timers_and_animations();
        let key = |k: Key| press(ui, k, false);
        let at = |i: &str| targets::PAGES.iter().position(|p| p.0 == i);
        tick();
        // a click in the middle of the sidebar's pages (a 2 px gap between two misses)
        for y in [240.0, 244.0] {
            let position = slint::LogicalPosition::new(60.0, y);
            ui.window().dispatch_event(WindowEvent::PointerMoved { position });
            focus::press(ui.window(), i_slint_core::lengths::LogicalPoint::new(60.0, y));
            ui.window().dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
            ui.window().dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
            tick();
        }
        let i = at(&api.get_page()).expect("the click opens a page of the sidebar");
        assert!((1..targets::PAGES.len() - 3).contains(&i), "clicked page {i}");
        key(Key::DownArrow);
        assert_eq!(at(&api.get_page()), Some(i + 1));
        key(Key::DownArrow);
        assert_eq!(at(&api.get_page()), Some(i + 2));
        key(Key::UpArrow);
        key(Key::UpArrow);
        key(Key::UpArrow);
        assert_eq!(at(&api.get_page()), Some(i - 1));
        key(Key::End);
        assert_eq!(api.get_page(), "advanced");
        key(Key::DownArrow);
        assert_eq!(api.get_page(), "advanced");
        key(Key::Home);
        assert_eq!(api.get_page(), "overview");
    }
}
