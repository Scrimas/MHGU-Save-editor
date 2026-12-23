//! The interface types the views work with: text, lists, pictures, the window and its `Api`
//! (ui/common.slint). On the desktop they are Slint's. The phone's app has no Slint: its
//! screens are Kotlin (app/android), and phone.rs has the few types it takes to keep their
//! state here and send them what changed.

#[cfg(feature = "desktop")]
pub use slint::{Color, ComponentHandle, Image, Model, ModelRc, SharedString, Timer, VecModel, Weak};

#[cfg(feature = "phone")]
mod phone;
#[cfg(feature = "phone")]
pub use phone::*;
