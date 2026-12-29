//! macOS: the menu's Quit, Cmd+Q, the Dock's Quit and a logout end the app with
//! `terminate:`, which closes no window, so the question about staged changes would not be
//! asked (rust-windowing/winit#4925). AppKit first asks the application's delegate; that is
//! winit's, which has no answer, so the method is added to it.

use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{class, ffi, msg_send, sel};
use std::cell::RefCell;

type ShouldTerminate = extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject) -> usize;

const TERMINATE_CANCEL: usize = 0;
const TERMINATE_NOW: usize = 1;

thread_local! {
    static ASKS: RefCell<Option<Box<dyn Fn() -> bool>>> = const { RefCell::new(None) };
}

extern "C-unwind" fn should_terminate(_: &AnyObject, _: Sel, _: *mut AnyObject) -> usize {
    if ASKS.with_borrow(|a| a.as_ref().is_some_and(|asks| asks())) { TERMINATE_CANCEL } else { TERMINATE_NOW }
}

fn add_answer(class: &AnyClass) {
    // SAFETY: the function has the signature the type string gives: an NSUInteger from
    // (self, _cmd, sender)
    unsafe {
        let imp = std::mem::transmute::<ShouldTerminate, Imp>(should_terminate);
        ffi::class_addMethod((class as *const AnyClass).cast_mut(), sel!(applicationShouldTerminate:), imp, c"Q@:@".as_ptr());
    }
}

/// Every way to quit calls `asks` first: true keeps the app open (the question is shown).
/// Call it on the main thread, once the backend is selected.
pub fn install(asks: impl Fn() -> bool + 'static) {
    ASKS.set(Some(Box::new(asks)));
    // SAFETY: the main thread; winit's event loop keeps its delegate alive
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let delegate: *mut AnyObject = msg_send![app, delegate];
        add_answer((*delegate).class());
        // set again, in case AppKit looked up the delegate's methods when it was set
        let _: () = msg_send![app, setDelegate: std::ptr::null_mut::<AnyObject>()];
        let _: () = msg_send![app, setDelegate: delegate];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2::rc::Retained;
    use objc2::runtime::ClassBuilder;

    #[test]
    fn quit_waits_for_the_question() {
        let class = ClassBuilder::new(c"MhguQuitTest", class!(NSObject)).unwrap().register();
        add_answer(class);
        let delegate: Retained<AnyObject> = unsafe { msg_send![class, new] };
        let answer = |open: bool| -> usize {
            ASKS.set(Some(Box::new(move || open)));
            unsafe { msg_send![&*delegate, applicationShouldTerminate: std::ptr::null_mut::<AnyObject>()] }
        };
        assert_eq!(answer(true), TERMINATE_CANCEL);
        assert_eq!(answer(false), TERMINATE_NOW);
    }
}
