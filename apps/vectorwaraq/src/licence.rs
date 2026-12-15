//! The licence lock of the desktop program: every Waraq program locks like PDFWaraq. The plan of each
//! user is set on waraqapps.com; the owner plan never locks. Without a valid licence the program does
//! not start working (no read-only mode: a drawing program has no safe half-open state).

use std::cell::RefCell;

use vectorwaraq_ui_egui::i18n::{LangExt, current};
use waraq_licence::ui::{Access, AppName, Gate};
use waraq_licence::{Config, LockPolicy};

thread_local! {
    // The window runs on one thread; the gate holds a channel and is not `Sync`.
    static GATE: RefCell<Option<Gate>> = const { RefCell::new(None) };
}

/// Start the gate and its background check. Called once, from the window thread.
pub fn start() {
    let config = Config::new("vector", env!("CARGO_PKG_VERSION")).policy(LockPolicy::Refuse);
    let gate = Gate::start(config, AppName::new("VectorWaraq", "VectorWaraq"));
    GATE.with(|g| *g.borrow_mut() = Some(gate));
}

/// Draw the gate's screen when the licence does not allow the program; true when it did.
pub fn blocked(ui: &mut egui::Ui) -> bool {
    let lang = if current().code() == "ar" { waraq_licence::ui::Lang::Ar } else { waraq_licence::ui::Lang::En };
    GATE.with(|g| g.borrow_mut().as_mut().is_some_and(|gate| gate.show(ui, lang) == Access::Blocked))
}

/// Help > Licence: the account window (name, plan, end date, sign out).
pub fn open_account() {
    GATE.with(|g| {
        if let Some(gate) = g.borrow_mut().as_mut() {
            gate.open_account();
        }
    });
}
