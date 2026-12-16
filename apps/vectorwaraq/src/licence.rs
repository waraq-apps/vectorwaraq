//! The licence lock of the desktop program: every Waraq program locks like PDFWaraq. The plan of each
//! user is set on waraqapps.com; the owner plan never locks. Without a valid licence the program does
//! not start working (no read-only mode: a drawing program has no safe half-open state).

use std::cell::RefCell;

/// The product id this program is sold under on waraqapps.com.
const PRODUCT: &str = "vector";
/// The approved Arabic name of the program (Aaref, 16 Dec 2026).
pub const ARABIC_NAME: &str = "متجهات ورق";

use vectorwaraq_ui_egui::i18n::{LangExt, current};
use waraq_licence::ui::{Access, AppName, Gate};
use waraq_licence::{Config, LockPolicy};

thread_local! {
    // The window runs on one thread; the gate holds a channel and is not `Sync`.
    static GATE: RefCell<Option<Gate>> = const { RefCell::new(None) };
}

/// Start the gate and its background check. Called once, from the window thread.
pub fn start() {
    let config = Config::new(PRODUCT, env!("CARGO_PKG_VERSION")).policy(LockPolicy::Refuse);
    let gate = Gate::start(config, AppName::new("VectorWaraq", ARABIC_NAME));
    GATE.with(|g| *g.borrow_mut() = Some(gate));
}

/// Put the Arabic name in the OS window title (taskbar, Alt-Tab) while the interface is Arabic; the title
/// is sent once per change.
pub fn sync_title(ctx: &egui::Context) {
    thread_local! { static LAST: RefCell<Option<bool>> = const { RefCell::new(None) }; }
    let arabic = current().code() == "ar";
    LAST.with(|l| {
        if *l.borrow() != Some(arabic) {
            let name = vectorwaraq_ui_egui::os_window::name();
            let title = if arabic { name.replace("VectorWaraq", ARABIC_NAME) } else { name.to_string() };
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
            *l.borrow_mut() = Some(arabic);
        }
    });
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use base64::{Engine, engine::general_purpose::STANDARD};
    use p256::ecdsa::{Signature, SigningKey, signature::Signer};
    use serde_json::{Value, json};
    use waraq_licence::token::{b64url, format_day};
    use waraq_licence::ui::{AppName, Gate};
    use waraq_licence::{Config, Licence, Mode};

    use super::PRODUCT;

    const DAY: i64 = 86_400;
    /// 2026-12-15, noon UTC.
    const NOW: i64 = 1_797_336_000;

    fn key() -> SigningKey {
        SigningKey::from_slice(&[7u8; 32]).unwrap()
    }

    fn sign(payload: &Value) -> String {
        let body = b64url(payload.to_string().as_bytes());
        let sig: Signature = key().sign(body.as_bytes());
        format!("{body}.{}", b64url(&sig.to_bytes()))
    }

    /// A licence for this program's product id with its own data folder, a throw-away key and a clock.
    fn licence(clock: &'static AtomicU64) -> Licence {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!("vectorwaraq-licence-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let point = key().verifying_key().to_encoded_point(false);
        let mut cfg = Config::new(PRODUCT, "0.0.0");
        cfg.data_dir = dir;
        cfg.api_base = "https://waraqapps.com".into();
        cfg.public_key = STANDARD.encode(&point.as_bytes()[1..]);
        cfg.test_key = None;
        cfg.bypass = false;
        cfg.clock = Arc::new(move || clock.load(Ordering::SeqCst) as i64);
        Licence::new(cfg)
    }

    fn token(l: &Licence, plan: Value, owner: bool) -> String {
        sign(&json!({
            "v": 1, "sub": "owner@example.com", "name": "Owner", "deviceId": l.device_id(),
            "products": { PRODUCT: plan }, "iat": NOW,
            "checkBy": if owner { Value::Null } else { json!(NOW + 30 * DAY) },
        }))
    }

    #[test]
    fn owner_never_locked() {
        static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
        let l = licence(&CLOCK);
        let t = token(&l, json!({"plan": "owner", "start": format_day(NOW / DAY), "end": null}), true);
        assert!(l.accept(&t), "the owner token is accepted");
        for years in [0, 1, 5, 20] {
            CLOCK.store((NOW + years * 365 * DAY) as u64, Ordering::SeqCst);
            let s = l.evaluate();
            assert_eq!(s.mode, Mode::Full, "{years} years on");
            assert!(s.owner);
        }
        let gate = Gate::with_licence(Arc::new(l), AppName::new("VectorWaraq", "VectorWaraq"));
        assert!(gate.can_edit(), "the gate gives the owner full access");
    }

    #[test]
    fn an_ended_plan_locks_a_normal_account() {
        static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
        let l = licence(&CLOCK);
        let t = token(&l, json!({"plan": "trial", "start": format_day(NOW / DAY - 40), "end": format_day(NOW / DAY - 10)}), false);
        assert!(l.accept(&t));
        let gate = Gate::with_licence(Arc::new(l), AppName::new("VectorWaraq", "VectorWaraq"));
        assert!(!gate.can_edit(), "an ended trial is locked");
    }
}
