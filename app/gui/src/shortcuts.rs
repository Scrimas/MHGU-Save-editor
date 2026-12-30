//! Windows: an update renames the .exe to its new version, but a taskbar pin (a shortcut
//! Windows keeps for itself) and the player's desktop shortcuts still name the old one, and
//! start nothing. `repair` points them at the new file, twice: right after the update, for a
//! player who quits instead of restarting or who went back to a version without this, and at
//! each start, since 3.15.0 and older run their update without it.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, STGM_READ};
use windows::Win32::UI::Shell::{IShellLinkW, SHCNE_UPDATEITEM, SHCNF_FLUSH, SHCNF_PATHW, SHChangeNotify, SLGP_RAWPATH, ShellLink};
use windows::core::{HSTRING, Interface, Result};

/// How the name of every release file starts (packaging/build.sh).
const RELEASE: &str = "MHGU-Save-Editor-";

/// The pins and desktop shortcuts to a release .exe gone from `exe`'s folder start `exe`.
pub fn repair(exe: &Path) {
    // cargo's own build is no release
    if exe.file_name().is_none_or(|n| n.eq_ignore_ascii_case("mhgu-editor.exe")) {
        return;
    }
    let pinned = dirs::config_dir().map(|d| d.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned"));
    com(|| {
        if let Some(pinned) = pinned {
            repair_in(&pinned.join("TaskBar"), exe);
            // a folder per pin of a program without a shortcut of its own
            // (Chromium's docs/windows_shortcut_and_taskbar_handling.md)
            entries(&pinned.join("ImplicitAppShortcuts")).for_each(|d| repair_in(&d, exe));
        }
        if let Some(desktop) = dirs::desktop_dir() {
            repair_in(&desktop, exe);
        }
    });
}

fn repair_in(dir: &Path, exe: &Path) {
    for lnk in entries(dir).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))) {
        let Ok(link) = load(&lnk) else { continue };
        let Some(old) = target(&link) else { continue };
        if old.file_name().is_some_and(|n| n.to_string_lossy().starts_with(RELEASE))
            && folder(&old) == folder(exe)
            && !old.exists()
            && let Err(e) = retarget(&link, &lnk, &old, exe)
        {
            eprintln!("shortcut: {}: {e}", lnk.display());
        }
    }
}

/// Run `f` with COM set up, on a thread of its own: the window's has its own COM state.
fn com(f: impl FnOnce() + Send) {
    std::thread::scope(|s| {
        s.spawn(|| {
            if unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok() {
                f();
                unsafe { CoUninitialize() };
            }
        });
    });
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path())
}

/// The folder `p` is in, as the system resolves it: a path can go through 8.3 short names
/// (C:\Users\RUNNER~1) or another case. `p` itself may be gone.
fn folder(p: &Path) -> Option<PathBuf> {
    p.parent().map(|d| d.canonicalize().unwrap_or_else(|_| d.into()))
}

fn load(lnk: &Path) -> Result<IShellLinkW> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.cast::<IPersistFile>()?.Load(&HSTRING::from(lnk), STGM_READ)?;
        Ok(link)
    }
}

/// A path the shell writes into a buffer.
fn read(get: impl FnOnce(&mut [u16]) -> Result<()>) -> Option<PathBuf> {
    let mut buf = vec![0; 32768];
    get(&mut buf).ok()?;
    let n = buf.iter().position(|&c| c == 0)?;
    Some(OsString::from_wide(&buf[..n]).into())
}

/// The file `link` starts, as written in it. Never `Resolve`: it searches for a missing file.
fn target(link: &IShellLinkW) -> Option<PathBuf> {
    read(|b| unsafe { link.GetPath(b, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32) })
}

/// `link`, loaded from `lnk`, starts `exe` instead of `old`; the arguments (a save to open)
/// and an icon the player chose stay.
fn retarget(link: &IShellLinkW, lnk: &Path, old: &Path, exe: &Path) -> Result<()> {
    let (exe, lnk) = (HSTRING::from(exe), HSTRING::from(lnk));
    let mut index = 0;
    let icon = read(|b| unsafe { link.GetIconLocation(b, &mut index) });
    unsafe {
        link.SetPath(&exe)?;
        if icon.is_some_and(|i| i.file_name() == old.file_name()) {
            link.SetIconLocation(&exe, index)?;
        }
        link.cast::<IPersistFile>()?.Save(&lnk, true)?;
        // Windows 11's taskbar reads a changed pin again only when told (as Chromium's
        // base/win/shortcut.cc does)
        SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW | SHCNF_FLUSH, Some(lnk.as_ptr().cast()), None);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_left_on_a_replaced_exe_starts_the_new_one() {
        let d = std::env::temp_dir().join(format!("mhgu-shortcuts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (pins, other) = (d.join("TaskBar"), d.join("other"));
        std::fs::create_dir_all(&pins).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let release = |dir: &Path, v: &str| dir.join(format!("{RELEASE}{v}-x86_64.exe"));
        let (new, kept) = (release(&d, "10.0.0"), release(&d, "8.0.0"));
        std::fs::write(&new, "").unwrap();
        std::fs::write(&kept, "").unwrap();
        let (gone, elsewhere, game, icon) = (release(&d, "9.0.0"), release(&other, "9.0.0"), d.join("game.exe"), d.join("my.ico"));
        // (the shortcut, its .exe and icon, then the ones it has after the update)
        let cases = [
            ("replaced", [&gone, &gone], [&new, &new]),
            ("own icon", [&gone, &icon], [&new, &icon]),
            ("still there", [&kept, &kept], [&kept, &kept]),
            ("another folder", [&elsewhere, &elsewhere], [&elsewhere, &elsewhere]),
            ("another program", [&game, &game], [&game, &game]),
        ];
        let file = |name: &str| pins.join(format!("{name}.lnk"));
        com(|| {
            for (name, [exe, icon], _) in cases {
                unsafe {
                    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
                    link.SetPath(&HSTRING::from(exe.as_path())).unwrap();
                    link.SetIconLocation(&HSTRING::from(icon.as_path()), 0).unwrap();
                    link.SetArguments(&HSTRING::from("system")).unwrap();
                    link.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(file(name).as_path()), true).unwrap();
                }
            }
            repair_in(&pins, &new);
            for (name, _, want) in cases {
                let link = load(&file(name)).unwrap();
                let got = [target(&link), read(|b| unsafe { link.GetIconLocation(b, &mut 0) })].map(Option::unwrap);
                let id = |p: &Path| (folder(p), p.file_name().map(|n| n.to_owned()));
                assert_eq!(got.each_ref().map(|p| id(p)), want.map(|p| id(p)), "{name}");
                assert_eq!(read(|b| unsafe { link.GetArguments(b) }), Some("system".into()), "{name}");
            }
        });
        std::fs::remove_dir_all(&d).unwrap();
    }
}
