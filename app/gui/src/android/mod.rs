//! The phone's app: Kotlin draws the screens (app/android), this library is the editor.
//!
//! `bridge/Native.kt` starts the UI thread here ([`run`]) and sends it messages: a property
//! set, a callback of `Api` called, the tab a swipe is bringing in, the answer of a picker.
//! After each one the thread sends back what it changed. `bridge/Host.kt` does what needs
//! Android: the system's pickers, the files they hand out, links, installing an update.
//!
//! Host's methods never throw: a failure comes back as `null` (then `lastError()`) or as a
//! string starting with "!".

pub mod picker;
pub mod source;

use crate::ui::{self, AppWindow, ComponentHandle, Reader, SharedString, Wire};
use crate::{Api, Shared, assets, i18n, settings, views};
use jni::objects::{JByteArray, JClass, JObject, JString};
use jni::refs::Global;
use jni::{Env, EnvUnowned, JValue, JavaVM, jni_sig, jni_str};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

/// Host.kt's object (a global reference).
static HOST: OnceLock<Global<JObject<'static>>> = OnceLock::new();

/// A line in Android's log (adb logcat -s mhgu-editor).
#[cfg(target_os = "android")]
pub fn log(text: &str) {
    use std::ffi::{CString, c_char};
    unsafe extern "C" {
        fn __android_log_write(prio: i32, tag: *const c_char, text: *const c_char) -> i32;
    }
    let (tag, text) = (c"mhgu-editor", CString::new(text.replace('\0', " ")).unwrap_or_default());
    // 4: ANDROID_LOG_INFO
    unsafe { __android_log_write(4, tag.as_ptr(), text.as_ptr()) };
}
#[cfg(not(target_os = "android"))]
pub fn log(text: &str) {
    eprintln!("{text}");
}

// --- from Kotlin ----------------------------------------------------------------------

/// Native.start(host, files): the UI thread, once per process, with the app's own folder.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_scrimas_mhgusaveeditor_bridge_Native_start<'l>(
    mut env: EnvUnowned<'l>,
    _class: JClass<'l>,
    host: JObject<'l>,
    files: JString<'l>,
) {
    let files = env
        .with_env(|env| -> jni::errors::Result<String> {
            let _ = HOST.set(env.new_global_ref(&host)?);
            files.try_to_string(env)
        })
        .resolve::<jni::errors::LogErrorAndDefault>();
    let files = std::path::PathBuf::from(files);
    // `dirs` follows these on Android as on Linux. Set here and not with Kotlin's Os.setenv:
    // where an x86 device runs this library through ARM translation (Chromebooks), the two
    // sides have separate environments.
    // SAFETY: before this library starts a thread, and nothing else reads its environment
    unsafe {
        std::env::set_var("HOME", &files);
        std::env::set_var("XDG_CONFIG_HOME", files.join("config"));
        std::env::set_var("XDG_DATA_HOME", files.join("data"));
        std::env::set_var("XDG_CACHE_HOME", files.join("cache"));
    }
    std::panic::set_hook(Box::new(|p| log(&format!("panic: {p}"))));
    if let Some(jobs) = ui::jobs() {
        // (a page's models take more stack than Rust's 2 MB default in a debug build)
        let _ = std::thread::Builder::new().name("editor".into()).stack_size(8 << 20).spawn(move || run(jobs));
    }
}

/// Native.send(message): work for the UI thread.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_scrimas_mhgusaveeditor_bridge_Native_send<'l>(mut env: EnvUnowned<'l>, _class: JClass<'l>, message: JByteArray<'l>) {
    let b = env.with_env(|env| env.convert_byte_array(&message)).resolve::<jni::errors::LogErrorAndDefault>();
    if !b.is_empty() {
        let _ = ui::later(move || ME.with_borrow(|m| m.clone()).expect("run() made it").receive(&mut Reader(&b)));
    }
}

#[derive(Clone)]
struct Me {
    ui: AppWindow,
    /// the tab a swipe is bringing in
    side: AppWindow,
    st: Shared,
}

thread_local! {
    static ME: RefCell<Option<Me>> = const { RefCell::new(None) };
}

fn run(jobs: std::sync::mpsc::Receiver<Box<dyn FnOnce() + Send>>) {
    let me = Me { ui: AppWindow::new(), side: AppWindow::new(), st: Rc::new(RefCell::new(Default::default())) };
    ME.set(Some(me.clone()));
    let Me { ui, st, .. } = &me;
    let api = ui.global::<Api>();
    i18n::set(ui, i18n::index(&settings::get().language));
    api.set_assets_ok(assets::available());
    views::wire(ui, st);
    source::wire(ui, st);
    if settings::get().reopen_last {
        source::reopen(ui, st);
    }
    if settings::get().check_updates {
        views::check_update(ui, false);
    }
    views::show_changes(ui);
    api.all_changed();
    let page = RefCell::new(api.get_page());
    let done = || {
        // the page's models are built once it is the one shown (the desktop's window does
        // this with a change handler)
        let now = me.ui.global::<Api>().get_page();
        if *page.borrow() != now {
            page.replace(now);
            me.ui.global::<Api>().invoke_page_shown();
        }
        me.send_changes();
    };
    done();
    ui::run(jobs, done);
}

impl Me {
    fn receive(&self, r: &mut Reader) {
        let api = self.ui.global::<Api>();
        match r.bytes::<1>()[0] {
            0 => {
                let prop = u16::from_le_bytes(r.bytes());
                api.set_from(prop, r);
            }
            1 => {
                let (call, id) = (u16::from_le_bytes(r.bytes()), r.take::<i32>());
                let answer = api.call(call, r);
                if id != 0 {
                    self.send_changes();
                    to_host(|env, host| {
                        let a = env.byte_array_from_slice(&answer)?;
                        env.call_method(host, jni_str!("answered"), jni_sig!("(I[B)V"), &[JValue::Int(id), JValue::Object(a.as_ref())])?;
                        Ok(())
                    });
                }
            }
            2 => views::peek(&self.ui, &self.side, &self.st.borrow(), &r.take::<SharedString>(), r.take()),
            3 => picker::answered(r.take(), r.take::<SharedString>().into()),
            4 => views::installed(r.take(), r.take::<SharedString>().into()),
            n => panic!("no message {n}"),
        }
    }

    /// What the last piece of work changed, new pictures first.
    fn send_changes(&self) {
        for p in ui::take_pictures() {
            to_host(|env, host| {
                let a = env.byte_array_from_slice(&p.rgba)?;
                let args = [JValue::Int(p.id), JValue::Int(p.width as i32), JValue::Int(p.height as i32), JValue::Object(a.as_ref())];
                env.call_method(host, jni_str!("picture"), jni_sig!("(III[B)V"), &args)?;
                Ok(())
            });
        }
        for (ui, side) in [(&self.ui, false), (&self.side, true)] {
            let mut w = vec![];
            ui.global::<Api>().take_changes(&mut w);
            if !w.is_empty() {
                to_host(|env, host| {
                    let a = env.byte_array_from_slice(&w)?;
                    env.call_method(host, jni_str!("changed"), jni_sig!("([BZ)V"), &[JValue::Object(a.as_ref()), JValue::Bool(side)])?;
                    Ok(())
                });
            }
        }
    }
}

// --- to Kotlin ------------------------------------------------------------------------

/// The language's catalog for the screens' tr() (i18n.rs): its code, the thousands
/// separator, the strings, the plurals (each with its forms).
pub fn send_strings(code: &str, thousands: &str, one: &[(&str, &str)], many: &[(&str, &[String])]) {
    let mut w = vec![];
    code.put(&mut w);
    thousands.put(&mut w);
    (one.len() as i32).put(&mut w);
    for (k, v) in one {
        k.put(&mut w);
        v.put(&mut w);
    }
    (many.len() as i32).put(&mut w);
    for (k, v) in many {
        k.put(&mut w);
        (v.len() as i32).put(&mut w);
        v.iter().for_each(|f| f.as_str().put(&mut w));
    }
    to_host(|env, host| {
        let a = env.byte_array_from_slice(&w)?;
        env.call_method(host, jni_str!("strings"), jni_sig!("([B)V"), &[JValue::Object(a.as_ref())])?;
        Ok(())
    });
}

/// Runs `f` with Host on this thread's JNI environment.
fn with_host<T>(f: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<T>) -> Result<T, String> {
    let host = HOST.get().ok_or("no Host")?;
    let vm = JavaVM::singleton().map_err(|e| e.to_string())?;
    vm.attach_current_thread(|env| {
        let r = f(env, host.as_ref());
        if env.exception_check() {
            env.exception_describe();
            env.exception_clear();
        }
        r
    })
    .map_err(|e: jni::errors::Error| e.to_string())
}

/// [`with_host`] for a call without an answer; a failure goes to the log.
fn to_host(f: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<()>) {
    if let Err(e) = with_host(f) {
        log(&format!("Host: {e}"));
    }
}

/// A String the method returned, None for null.
fn string_of(env: &mut Env, v: JObject) -> jni::errors::Result<Option<String>> {
    if v.is_null() {
        return Ok(None);
    }
    let s = env.cast_local::<JString>(v)?;
    Ok(Some(s.try_to_string(env)?))
}

/// Starts the system's picker for request `request` (picker.rs), of `kind`: 0 a folder,
/// 1 a file, 2 one or more files, 3 a new file named `name`; `mime` filters or names it.
pub fn pick(request: i32, kind: i32, mime: &str, name: &str) -> Result<(), String> {
    with_host(|env, host| {
        let (mime, name) = (env.new_string(mime)?, env.new_string(name)?);
        env.call_method(
            host,
            jni_str!("pick"),
            jni_sig!("(IILjava/lang/String;Ljava/lang/String;)V"),
            &[JValue::Int(request), JValue::Int(kind), JValue::Object(mime.as_ref()), JValue::Object(name.as_ref())],
        )?;
        Ok(())
    })
}

/// A String-to-String method of Host; "!why" answers become errors.
fn call_string(method: &'static jni::strings::JNIStr, arg: &str) -> Result<String, String> {
    let r = with_host(|env, host| {
        let a = env.new_string(arg)?;
        let v = env.call_method(host, method, jni_sig!("(Ljava/lang/String;)Ljava/lang/String;"), &[JValue::Object(a.as_ref())])?.l()?;
        string_of(env, v)
    })?;
    match r {
        Some(s) if s.starts_with('!') => Err(s[1..].to_string()),
        Some(s) => Ok(s),
        None => Err(String::new()),
    }
}

/// The bytes of a document.
pub fn read(uri: &str) -> Result<Vec<u8>, String> {
    with_host(|env, host| {
        let u = env.new_string(uri)?;
        let v = env.call_method(host, jni_str!("read"), jni_sig!("(Ljava/lang/String;)[B"), &[JValue::Object(u.as_ref())])?.l()?;
        if v.is_null() {
            let e = env.call_method(host, jni_str!("lastError"), jni_sig!("()Ljava/lang/String;"), &[])?.l()?;
            return Ok(Err(string_of(env, e)?.unwrap_or_default()));
        }
        let a = env.cast_local::<JByteArray>(v)?;
        Ok(Ok(env.convert_byte_array(&a)?))
    })?
}

/// Replaces a document's bytes with `data`.
pub fn write(uri: &str, data: &[u8]) -> Result<(), String> {
    with_host(|env, host| {
        let (u, b) = (env.new_string(uri)?, env.byte_array_from_slice(data)?);
        let v = env
            .call_method(
                host,
                jni_str!("write"),
                jni_sig!("(Ljava/lang/String;[B)Ljava/lang/String;"),
                &[JValue::Object(u.as_ref()), JValue::Object(b.as_ref())],
            )?
            .l()?;
        string_of(env, v)
    })?
    .map_or(Ok(()), Err)
}

/// Hands a downloaded APK to Android's installer: Ok(true) when it took it (its confirmation
/// follows), Ok(false) when the app may not install apps yet and Android's page for that
/// opened instead.
pub fn install_apk(path: &std::path::Path) -> Result<bool, String> {
    Ok(call_string(jni_str!("installApk"), &path.to_string_lossy())? != "?")
}

/// Whether the app may install apps (an update); when not, Android's page to allow it opens.
pub fn may_install() -> bool {
    call_string(jni_str!("mayInstall"), "").is_ok_and(|s| s == "1")
}

/// The name the system shows for a document ("system", "MHGU").
pub fn display_name(uri: &str) -> String {
    call_string(jni_str!("displayName"), uri).unwrap_or_default()
}

/// The save in a picked folder: its place ("Download/MHGU/save_0"), the document of
/// `system`, and those of `system_backup` and of MHGU Definitive Edition's files
/// (`modfiles::names`, "" each when absent). Looks in the folder, its save_0, and
/// save/save_0.
pub fn find_save(tree: &str) -> Result<(String, String, Vec<String>), String> {
    let s = call_string(jni_str!("findSave"), tree)?;
    let mut it = s.split('\n').map(str::to_string);
    match (it.next(), it.next()) {
        (Some(label), Some(sys)) => Ok((label, sys, it.collect())),
        _ => Err(s),
    }
}

/// Whether the app still holds the permission for a folder or file picked earlier.
pub fn can_access(uri: &str) -> bool {
    call_string(jni_str!("canAccess"), uri).is_ok_and(|s| s == "1")
}

/// Opens a web page in the browser.
pub fn open_url(url: &str) {
    if let Err(e) = call_string(jni_str!("openUrl"), url) {
        log(&format!("openUrl: {e}"));
    }
}
