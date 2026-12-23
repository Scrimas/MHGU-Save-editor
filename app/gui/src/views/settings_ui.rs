//! The Settings dialog.

use super::*;
use crate::i18n;
use crate::theme;
use std::cell::RefCell;

/// An interface size too large for the screen puts the sidebar's Settings… past its edge,
/// with no way back from inside: the largest size that fits is kept instead, and the
/// editor starts again, as the size applies only when the window is made.
#[cfg(feature = "desktop")]
pub fn fit_scale(ui: &AppWindow) {
    use crate::ui::winit_030::WinitWindowAccessor;
    if let Some(from) = settings::scale_too_large() {
        let to = match settings::get().scale {
            0 => tr("System").to_string(),
            n => format!("{n} %"),
        };
        toast(ui, trf("Interface size {} % is too large for this screen: set to {}", &[&from, &to]), false);
        return;
    }
    let Some(now) = settings::scale_started().filter(|&s| s > 0) else { return };
    let w = ui.as_weak();
    let _ = slint::spawn_local(async move {
        let Some(ui) = w.upgrade() else { return };
        let Ok(win) = ui.window().winit_window().await else { return };
        // Wayland does not always say
        let Some(m) = win.current_monitor() else { return };
        // app.slint's min-width and min-height, below the title bar and the taskbar (about
        // 100 px at the system's own size)
        let (sw, sh) = (m.size().width as f64, m.size().height as f64 - 100.0 * m.scale_factor());
        let fits = |p: u32| 760.0 * p as f64 / 100.0 <= sw && 520.0 * p as f64 / 100.0 <= sh;
        if fits(now) {
            return;
        }
        let to = settings::SCALES.iter().copied().filter(|&p| p > 0 && fits(p)).max().unwrap_or(0);
        settings::update(|s| s.scale = to);
        let Some(exe) = update::target().or_else(|| std::env::current_exe().ok()) else { return };
        let started = std::process::Command::new(exe)
            .args(std::env::args_os().skip(1))
            .env_remove("SLINT_SCALE_FACTOR")
            .env(settings::TOO_LARGE_VAR, now.to_string())
            .spawn();
        if started.is_ok() {
            let _ = slint::quit_event_loop();
        }
    });
}

/// The Settings dialog's values.
pub(super) fn settings_ui(ui: &AppWindow) {
    let s = settings::get();
    let pos = |v: &[u32], x: u32| v.iter().position(|&y| y == x).unwrap_or(0) as i32;
    let scale_now = match settings::scale_started() {
        None => tr("Set by SLINT_SCALE_FACTOR in the environment").to_string(),
        Some(n) if n != s.scale => tr("Applies the next time the editor starts").to_string(),
        Some(_) => String::new(),
    };
    let dir = system::snapshot_root();
    // the renderer this run started with: a new choice waits for a restart
    static RENDERER: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let started = RENDERER.get_or_init(|| s.renderer.clone());
    let renderer_now = if std::env::var_os("SLINT_BACKEND").is_some() {
        tr("Set by SLINT_BACKEND in the environment").to_string()
    } else if *started != s.renderer {
        tr("Applies the next time the editor starts").to_string()
    } else {
        String::new()
    };
    let api = ui.global::<Api>();
    api.set_build_info(
        trf(
            "Version {} · EU/western build (0100770008DD8000) · {}",
            &[&env!("CARGO_PKG_VERSION"), &if assets::available() { tr("game assets included") } else { tr("built without game assets") }],
        )
        .into(),
    );
    let system = trf("System ({})", &[&i18n::LANGS[i18n::system()].1]);
    api.set_settings(SettingsInfo {
        language: i18n::LANGS.iter().position(|l| l.0 == s.language).map_or(0, |i| i + 1) as i32,
        languages: strings(std::iter::once(system).chain(i18n::LANGS.iter().map(|l| l.1.to_string()))),
        theme: settings::THEMES.iter().position(|t| *t == s.theme).unwrap_or(0) as i32,
        scale: pos(&settings::SCALES, s.scale),
        scale_now: scale_now.into(),
        snapshot_dir: fmt::elide_path(&dir.display().to_string(), 56).into(),
        snapshot_custom: s.snapshot_dir.is_some(),
        keep: pos(&settings::KEEPS, s.keep_snapshots),
        snapshot_first: s.snapshot_first,
        folders: strings(s.save_folders.iter().map(|p| p.display().to_string())),
        emulators: strings(s.emulators.clone()),
        builtin: system::EMULATORS.join(", ").into(),
        reopen: s.reopen_last,
        recent: s.recent.len() as i32,
        confirmed_only: s.confirmed_only,
        check_updates: s.check_updates,
        matugen_offered: cfg!(all(target_os = "linux", feature = "desktop")),
        matugen: s.matugen,
        matugen_hint: MATUGEN.with(|m| m.borrow().hint.clone()).into(),
        matugen_template: theme::template_path().is_some_and(|p| p.exists()),
        matugen_snippet: theme::snippet().into(),
        animations: s.animations,
        start_page: settings::START_PAGES.iter().position(|p| *p == s.start_page).unwrap_or(0) as i32,
        snapshot_on_open: s.snapshot_on_open,
        show_changes: s.show_changes,
        renderer: settings::RENDERERS.iter().position(|r| *r == s.renderer).unwrap_or(0) as i32,
        renderer_now: renderer_now.into(),
        settings_file: settings::path().map_or(String::new(), |p| theme::tilde(&p)).into(),
        system_info: system_info(&s).into(),
    });
    api.set_animate(s.animations);
}

/// For a bug report: what the editor runs on, in English.
fn system_info(s: &settings::Settings) -> String {
    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut os = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    #[cfg(target_os = "linux")]
    {
        let pretty = std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|t| t.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string())));
        let var = |k: &str| std::env::var(k).unwrap_or_default();
        os = format!("{} ({os}), {} {}", pretty.unwrap_or_default(), var("XDG_CURRENT_DESKTOP"), var("XDG_SESSION_TYPE"));
    }
    let drawing = match std::env::var("SLINT_BACKEND") {
        Ok(b) => format!("SLINT_BACKEND={b}"),
        Err(_) if s.renderer == "software" => "software".into(),
        Err(_) => "automatic".into(),
    };
    let scale = match settings::scale_started() {
        None => format!("SLINT_SCALE_FACTOR={}", std::env::var("SLINT_SCALE_FACTOR").unwrap_or_default()),
        Some(0) => "system".into(),
        Some(n) => format!("{n} %"),
    };
    let packaged = if update::target().is_some() { if cfg!(windows) { ".exe" } else { "AppImage" } } else { "other" };
    format!(
        "MHGU Save Editor {}\nSystem: {os}\nRun as: {packaged}\nDrawing: {drawing}\nInterface size: {scale}\nLanguage: {}\nGame assets: {}",
        VERSION,
        i18n::LANGS[i18n::index(&s.language)].0,
        if assets::available() { "included" } else { "not included" },
    )
}

/// What the matugen colours were last read from.
#[derive(Default)]
#[cfg_attr(feature = "phone", allow(dead_code))]
struct Matugen {
    /// matugen.json's modification time when last read; None to read it again
    seen: Option<std::time::SystemTime>,
    applied: bool,
    hint: String,
}

thread_local! {
    static MATUGEN: RefCell<Matugen> = RefCell::new(Matugen::default());
}
#[cfg(feature = "desktop")]
thread_local! {
    static MATUGEN_WATCH: slint::Timer = slint::Timer::default();
}

/// Shows matugen's colours, or the built-in ones when off or unreadable. Reads matugen.json
/// only when it changed since the last look, or with `force` (the setting changed).
#[cfg(feature = "desktop")]
fn matugen(ui: &AppWindow, force: bool) {
    let on = cfg!(target_os = "linux") && settings::get().matugen;
    let path = theme::path();
    let mtime = path.as_ref().and_then(|p| std::fs::metadata(p).ok()?.modified().ok());
    if !force && MATUGEN.with(|m| m.borrow().seen == mtime && mtime.is_some()) {
        return;
    }
    let api = ui.global::<Api>();
    let (loaded, hint) = match (on, &path, mtime) {
        (false, ..) => (None, String::new()),
        (true, Some(p), Some(_)) => match theme::load(p) {
            Ok(t) => (Some(t), trf("Following {}, read again each time matugen writes it.", &[&theme::tilde(p)])),
            Err(e) => (None, trf("{} could not be read ({}); the built-in colours are shown.", &[&theme::tilde(p), &e])),
        },
        _ => (
            None,
            tr("No colours from matugen yet. Save the template, add these lines to matugen's config.toml and run matugen (or change the wallpaper):").into(),
        ),
    };
    let ok = loaded.is_some();
    let was = MATUGEN.with(|m| m.borrow().applied);
    match loaded {
        Some(t) => {
            api.set_colors_dark(t.dark);
            api.set_colors_light(t.light);
            theme::set_accent(ui.window(), Some(t.accent));
        }
        None if was => theme::set_accent(ui.window(), None),
        None => {}
    }
    api.set_colors_on(ok);
    let hint_changed = MATUGEN.with(|m| {
        let mut m = m.borrow_mut();
        // an unreadable file (matugen halfway through writing it) is read again next time
        m.seen = if ok { mtime } else { None };
        m.applied = ok;
        let changed = m.hint != hint;
        m.hint = hint;
        changed
    });
    if hint_changed {
        settings_ui(ui);
    }
}

/// (the phone's colours are Android's)
#[cfg(feature = "phone")]
fn matugen(_: &AppWindow, _: bool) {}

/// After the language (or every setting) changed: the text made here is made again; the
/// .slint text follows on its own.
fn relabel(ui: &AppWindow, st: &Shared) {
    i18n::set(ui, i18n::index(&settings::get().language));
    view(|v| {
        v.goal_plans = None;
        v.fix = None;
    });
    matugen(ui, true);
    detected(ui);
    if ui.global::<Api>().get_update().state == "available" {
        update_available(ui);
    }
    refresh(ui, &st.borrow());
}

pub(super) fn wire_settings(ui: &AppWindow, st: &Shared) {
    let api = ui.global::<Api>();
    matugen(ui, true);
    settings_ui(ui);
    let theme = settings::get().theme;
    if theme != "system" {
        api.set_force_scheme(theme.into());
    }
    #[cfg(all(target_os = "linux", feature = "desktop"))]
    {
        let w = ui.as_weak();
        MATUGEN_WATCH.with(|t| {
            t.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(2), move || {
                if let Some(ui) = w.upgrade()
                    && settings::get().matugen
                {
                    matugen(&ui, false);
                }
            })
        });
    }
    let w = ui.as_weak();
    api.on_save_matugen_template(move || {
        let Some(ui) = w.upgrade() else { return };
        let Some(p) = theme::template_path() else { return };
        let r = std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&p, theme::TEMPLATE));
        match r {
            Ok(()) => toast(&ui, trf("Template saved to {}", &[&theme::tilde(&p)]), false),
            Err(e) => toast(&ui, trf("Could not save {}: {}", &[&p.display(), &e]), true),
        }
        settings_ui(&ui);
    });
    let w = ui.as_weak();
    let shared = st.clone();
    api.on_set_setting(move |key, v| {
        let Some(ui) = w.upgrade() else { return };
        let on = v != 0;
        let at = |list: &[u32]| list.get(v as usize).copied().unwrap_or(0);
        settings::update(|s| match key.as_str() {
            "language" => s.language = (v as usize).checked_sub(1).and_then(|i| i18n::LANGS.get(i)).map_or("", |l| l.0).into(),
            "theme" => s.theme = settings::THEMES.get(v as usize).unwrap_or(&"system").to_string(),
            "matugen" => s.matugen = on,
            "scale" => s.scale = at(&settings::SCALES),
            "keep" => s.keep_snapshots = at(&settings::KEEPS),
            "snapshot-default-dir" => s.snapshot_dir = None,
            "snapshot-first" => s.snapshot_first = on,
            "reopen" => s.reopen_last = on,
            "confirmed-only" => s.confirmed_only = on,
            "check-updates" => s.check_updates = on,
            "animations" => s.animations = on,
            "start-page" => s.start_page = settings::START_PAGES.get(v as usize).unwrap_or(&"overview").to_string(),
            "snapshot-on-open" => s.snapshot_on_open = on,
            "show-changes" => s.show_changes = on,
            "renderer" => s.renderer = settings::RENDERERS.get(v as usize).unwrap_or(&"").to_string(),
            _ => eprintln!("unknown setting {key:?}"),
        });
        if key == "theme" {
            ui.global::<Api>().set_force_scheme(settings::get().theme.into());
        }
        if key == "matugen" {
            matugen(&ui, true);
        }
        if key == "language" {
            relabel(&ui, &shared);
        }
        settings_ui(&ui);
    });
    let w = ui.as_weak();
    let st = st.clone();
    api.on_reset_settings(move || {
        let Some(ui) = w.upgrade() else { return };
        settings::reset();
        let s = settings::get();
        ui.global::<Api>().set_force_scheme(s.theme.into());
        relabel(&ui, &st);
        settings_ui(&ui);
        toast(&ui, tr("Settings are back to their defaults"), false);
    });
    api.on_open_settings_folder(|| {
        if let Some(d) = settings::path().as_ref().and_then(|p| p.parent()) {
            system::open_folder(d);
        }
    });
    // folder pickers: the desktop's Settings (Android keeps snapshots in the app's folder)
    #[cfg(feature = "desktop")]
    let w = ui.as_weak();
    #[cfg(feature = "desktop")]
    api.on_pick_snapshot_dir(move || {
        let Some(ui) = w.upgrade() else { return };
        if let Some(p) = rfd::FileDialog::new().set_title(tr("Snapshot folder")).set_directory(system::snapshot_root()).pick_folder() {
            settings::update(|s| s.snapshot_dir = Some(p));
            settings_ui(&ui);
            toast(&ui, tr("New snapshots go to the new folder; earlier ones stay where they are"), false);
        }
    });
    #[cfg(feature = "desktop")]
    let w = ui.as_weak();
    #[cfg(feature = "desktop")]
    api.on_add_save_folder(move || {
        let Some(ui) = w.upgrade() else { return };
        let Some(p) = rfd::FileDialog::new().set_title(tr("Folder with MHGU saves")).pick_folder() else { return };
        settings::update(|s| {
            if !s.save_folders.contains(&p) {
                s.save_folders.push(p.clone());
            }
        });
        let before = ui.global::<Api>().get_detected().row_count();
        detected(&ui);
        settings_ui(&ui);
        let n = ui.global::<Api>().get_detected().row_count().saturating_sub(before);
        toast(
            &ui,
            if n == 0 { tr("No new save found in that folder").to_string() } else { trn("Found {n} new save", "Found {n} new saves", n as i64, &[]) },
            false,
        );
    });
    let w = ui.as_weak();
    api.on_remove_save_folder(move |i| {
        let Some(ui) = w.upgrade() else { return };
        settings::update(|s| {
            if (i as usize) < s.save_folders.len() {
                system::forget_folder(&s.save_folders.remove(i as usize));
            }
        });
        detected(&ui);
        settings_ui(&ui);
    });
    let w = ui.as_weak();
    api.on_add_emulator(move |name| {
        let Some(ui) = w.upgrade() else { return };
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        settings::update(|s| {
            if !s.emulators.iter().any(|e| e.eq_ignore_ascii_case(&name)) {
                s.emulators.push(name);
            }
        });
        settings_ui(&ui);
    });
    let w = ui.as_weak();
    api.on_remove_emulator(move |i| {
        let Some(ui) = w.upgrade() else { return };
        settings::update(|s| {
            if (i as usize) < s.emulators.len() {
                s.emulators.remove(i as usize);
            }
        });
        settings_ui(&ui);
    });
    let w = ui.as_weak();
    api.on_clear_recent(move || {
        let Some(ui) = w.upgrade() else { return };
        settings::update(|s| s.recent.clear());
        detected(&ui);
        settings_ui(&ui);
    });
}
