//! The phone's side of `ui`: the names the views know from Slint, over plain Rust types.
//!
//! The state (`crate::Api`, made by build.rs) lives on one thread, "the UI thread" to the
//! views; the Kotlin screens hand it work ([`later`]) and get back what each piece of work
//! changed (android/mod.rs).
//!
//! Bytes between the two (little endian; `bridge/Wire.kt` is the other side): int and float
//! 4 bytes, bool 1, string its UTF-8 length (int) and bytes, colour an int (argb), picture
//! its number (int), list its length (int) and items, struct its fields in order.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

// --- values ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SharedString(Arc<str>);

impl SharedString {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl Default for SharedString {
    fn default() -> Self {
        Self("".into())
    }
}
impl std::ops::Deref for SharedString {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}
impl std::fmt::Display for SharedString {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::fmt::Debug for SharedString {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", &*self.0)
    }
}
impl From<&str> for SharedString {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}
impl From<String> for SharedString {
    fn from(s: String) -> Self {
        Self(s.into())
    }
}
impl From<&String> for SharedString {
    fn from(s: &String) -> Self {
        Self(s.as_str().into())
    }
}
impl From<SharedString> for String {
    fn from(s: SharedString) -> Self {
        s.0.as_ref().into()
    }
}
impl PartialEq<str> for SharedString {
    fn eq(&self, o: &str) -> bool {
        *self.0 == *o
    }
}
impl PartialEq<&str> for SharedString {
    fn eq(&self, o: &&str) -> bool {
        *self.0 == **o
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color(u32);

impl Color {
    pub fn from_argb_u8(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self(u32::from_be_bytes([a, r, g, b]))
    }
    pub fn from_rgb_u8(r: u8, g: u8, b: u8) -> Self {
        Self::from_argb_u8(255, r, g, b)
    }
    pub fn with_alpha(self, a: f32) -> Self {
        Self(self.0 & 0xff_ffff | ((a * 255.0).round() as u32) << 24)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Confidence {
    #[default]
    Confirmed,
    Derived,
    Unresolved,
}

/// A picture, by its number: 0 none. Its pixels go to the screens once, before the first
/// state that shows it ([`take_pictures`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Image(i32);

pub struct Picture {
    pub id: i32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

thread_local! {
    static PICTURES: RefCell<(i32, Vec<Picture>)> = const { RefCell::new((0, vec![])) };
}

impl Image {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        PICTURES.with_borrow_mut(|(last, new)| {
            *last += 1;
            new.push(Picture { id: *last, width, height, rgba });
            Self(*last)
        })
    }
}

/// The pictures made since the last call.
pub fn take_pictures() -> Vec<Picture> {
    PICTURES.with_borrow_mut(|(_, new)| std::mem::take(new))
}

/// A list. Never changed in place: a page sets a new one, and only one that differs is sent.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelRc<T>(Rc<Vec<T>>);

impl<T> Default for ModelRc<T> {
    fn default() -> Self {
        Self(Rc::new(vec![]))
    }
}
impl<T> From<Vec<T>> for ModelRc<T> {
    fn from(v: Vec<T>) -> Self {
        Self(Rc::new(v))
    }
}

#[cfg_attr(not(test), allow(dead_code))]
pub trait Model {
    type Data;
    fn row_count(&self) -> usize;
    fn row_data(&self, i: usize) -> Option<Self::Data>;
    fn iter(&self) -> impl ExactSizeIterator<Item = Self::Data>;
}
impl<T: Clone> Model for ModelRc<T> {
    type Data = T;
    fn row_count(&self) -> usize {
        self.0.len()
    }
    fn row_data(&self, i: usize) -> Option<T> {
        self.0.get(i).cloned()
    }
    fn iter(&self) -> impl ExactSizeIterator<Item = T> {
        self.0.iter().cloned()
    }
}

// --- the window -----------------------------------------------------------------------

thread_local! {
    /// Every window's state, by its number. The app has two: what the screens show, and the
    /// tab a swipe is bringing in (views/peek.rs).
    static WINDOWS: RefCell<Vec<crate::Api>> = const { RefCell::new(vec![]) };
}

#[derive(Clone)]
pub struct AppWindow {
    id: usize,
    api: crate::Api,
}

impl AppWindow {
    pub fn new() -> Self {
        let api = crate::Api::default();
        let id = WINDOWS.with_borrow_mut(|w| {
            w.push(api.clone());
            w.len() - 1
        });
        Self { id, api }
    }
}

/// A global of the window: the phone's has `Api` only.
pub trait Global {
    fn of(ui: &AppWindow) -> Self;
}
impl Global for crate::Api {
    fn of(ui: &AppWindow) -> Self {
        ui.api.clone()
    }
}

pub trait ComponentHandle: Sized {
    fn as_weak(&self) -> Weak<Self>;
    fn global<G: Global>(&self) -> G;
}
impl ComponentHandle for AppWindow {
    fn as_weak(&self) -> Weak<Self> {
        Weak(self.id, PhantomData)
    }
    fn global<G: Global>(&self) -> G {
        G::of(self)
    }
}

/// The window from a callback or another thread; it opens on the UI thread only.
pub struct Weak<T>(usize, PhantomData<fn() -> T>);

impl<T> Clone for Weak<T> {
    fn clone(&self) -> Self {
        Self(self.0, PhantomData)
    }
}
impl Weak<AppWindow> {
    pub fn upgrade(&self) -> Option<AppWindow> {
        WINDOWS.with_borrow(|w| w.get(self.0).map(|api| AppWindow { id: self.0, api: api.clone() }))
    }
    pub fn upgrade_in_event_loop(&self, f: impl FnOnce(AppWindow) + Send + 'static) -> Result<(), Closed> {
        let w = self.clone();
        later(move || {
            if let Some(ui) = w.upgrade() {
                f(ui);
            }
        })
    }
}

// --- the UI thread --------------------------------------------------------------------

type Job = Box<dyn FnOnce() + Send>;
static JOBS: OnceLock<Sender<Job>> = OnceLock::new();

/// What waits for its time; the number keeps two of the same instant apart.
type Timers = BTreeMap<(Instant, u32), Box<dyn FnOnce()>>;

thread_local! {
    static TIMERS: RefCell<Timers> = const { RefCell::new(BTreeMap::new()) };
}

/// The UI thread is not running.
#[derive(Debug)]
pub struct Closed;

/// Runs `f` on the UI thread, after the work it already has.
pub fn later(f: impl FnOnce() + Send + 'static) -> Result<(), Closed> {
    JOBS.get().ok_or(Closed)?.send(Box::new(f)).map_err(|_| Closed)
}

pub struct Timer;

impl Timer {
    pub fn single_shot(after: Duration, f: impl FnOnce() + 'static) {
        TIMERS.with_borrow_mut(|t| {
            let at = Instant::now() + after;
            let n = (0..).find(|&n| !t.contains_key(&(at, n))).unwrap();
            t.insert((at, n), Box::new(f));
        });
    }
}

/// Takes [`later`]'s work from now on; None when a thread does already.
pub fn jobs() -> Option<Receiver<Job>> {
    let (tx, rx) = channel();
    JOBS.set(tx).ok().map(|()| rx)
}

/// The UI thread's loop: work and timers as they come, and `after` once each is done.
pub fn run(jobs: Receiver<Job>, after: impl Fn()) {
    loop {
        let due = TIMERS.with_borrow(|t| t.first_key_value().map(|((at, _), _)| *at));
        let job = match due {
            None => jobs.recv().map_err(|_| RecvTimeoutError::Disconnected),
            Some(at) => jobs.recv_timeout(at.saturating_duration_since(Instant::now())),
        };
        match job {
            Ok(job) => job(),
            Err(RecvTimeoutError::Timeout) => {
                if let Some((_, f)) = TIMERS.with_borrow_mut(|t| t.pop_first()) {
                    f();
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
        after();
    }
}

// --- bytes ----------------------------------------------------------------------------

/// A value as the screens read it.
pub trait Wire {
    fn put(&self, w: &mut Vec<u8>);
}

/// A message from the screens, read in order. They are the same app: one that does not hold
/// what it should is a bug, and panics.
pub struct Reader<'a>(pub &'a [u8]);

impl Reader<'_> {
    pub fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let (a, rest) = self.0.split_first_chunk().expect("a whole message");
        self.0 = rest;
        *a
    }
    pub fn take<T: Take>(&mut self) -> T {
        T::take(self)
    }
}

pub trait Take {
    fn take(r: &mut Reader) -> Self;
}

impl Wire for () {
    fn put(&self, _: &mut Vec<u8>) {}
}
impl Wire for i32 {
    fn put(&self, w: &mut Vec<u8>) {
        w.extend(self.to_le_bytes());
    }
}
impl Take for i32 {
    fn take(r: &mut Reader) -> Self {
        i32::from_le_bytes(r.bytes())
    }
}
impl Wire for f32 {
    fn put(&self, w: &mut Vec<u8>) {
        w.extend(self.to_le_bytes());
    }
}
impl Take for f32 {
    fn take(r: &mut Reader) -> Self {
        f32::from_le_bytes(r.bytes())
    }
}
impl Wire for bool {
    fn put(&self, w: &mut Vec<u8>) {
        w.push(*self as u8);
    }
}
impl Take for bool {
    fn take(r: &mut Reader) -> Self {
        r.bytes() != [0]
    }
}
impl Wire for str {
    fn put(&self, w: &mut Vec<u8>) {
        (self.len() as i32).put(w);
        w.extend(self.as_bytes());
    }
}
impl Wire for SharedString {
    fn put(&self, w: &mut Vec<u8>) {
        self.as_str().put(w);
    }
}
impl Take for SharedString {
    fn take(r: &mut Reader) -> Self {
        let n = r.take::<i32>() as usize;
        let (s, rest) = r.0.split_at(n);
        r.0 = rest;
        // (a lone surrogate typed on the keyboard is no UTF-8)
        String::from_utf8_lossy(s).as_ref().into()
    }
}
impl Wire for Color {
    fn put(&self, w: &mut Vec<u8>) {
        (self.0 as i32).put(w);
    }
}
impl Wire for Image {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w);
    }
}
impl Wire for Confidence {
    fn put(&self, w: &mut Vec<u8>) {
        (*self as i32).put(w);
    }
}
impl<T: Wire> Wire for ModelRc<T> {
    fn put(&self, w: &mut Vec<u8>) {
        (self.0.len() as i32).put(w);
        self.0.iter().for_each(|x| x.put(w));
    }
}
impl<T: Take> Take for ModelRc<T> {
    fn take(r: &mut Reader) -> Self {
        (0..r.take::<i32>()).map(|_| r.take()).collect::<Vec<T>>().into()
    }
}
