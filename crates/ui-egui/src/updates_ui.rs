//! Software updates: the shared Waraq updater (`waraq-site-update`), drawn as a thin bar above the panels. With the
//! Waraq Hub installed the Hub downloads and installs; without it the updater asks waraqapps.com and installs only
//! a package whose release signature checks out. A nightly does neither.

use serde_json::Value;

use crate::VectorwaraqApp;

use waraq::ui::dialog::{Alert, HostedAlert};

/// The product id on the site.
#[cfg(not(target_arch = "wasm32"))]
const PRODUCT: &str = "vector";

/// Whether this build checks for and installs VectorWaraq's releases itself. A nightly does not: Waraq Hub
/// manages its updates.
#[cfg(not(target_arch = "wasm32"))]
const fn app_updates_allowed_for(identity: crate::os_window::LaunchIdentity) -> bool {
    crate::os_window::stable_services_for(identity)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Runtime {
    /// Built on first use: a manual check, or the first frame with the check at start on.
    updater: Option<waraq_site_update::ui::Updater>,
    /// Whether this build may build an updater: false in a nightly.
    allowed: bool,
    /// Whether the check at start is on: off in tests, the desktop app turns it on.
    startup: bool,
    /// Whether «Restart now» already handed the program over.
    restarting: bool,
}

#[cfg(target_arch = "wasm32")]
#[derive(Default)]
pub(crate) struct Runtime;

#[cfg(not(target_arch = "wasm32"))]
impl Runtime {
    fn for_identity(identity: crate::os_window::LaunchIdentity) -> Self {
        Runtime { updater: None, allowed: app_updates_allowed_for(identity), startup: false, restarting: false }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for Runtime {
    fn default() -> Self {
        Self::for_identity(crate::os_window::identity())
    }
}

/// The updater of this window, which starts looking in the background.
#[cfg(not(target_arch = "wasm32"))]
fn start(ctx: &egui::Context) -> waraq_site_update::ui::Updater {
    let cfg = waraq_site_update::Config::new(PRODUCT, env!("CARGO_PKG_VERSION"));
    waraq_site_update::ui::Updater::start(cfg, ctx)
}

impl VectorwaraqApp {
    /// Whether the app looks for a newer release when it starts (off until the desktop app turns it on).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_startup_update_check(&mut self, on: bool) {
        self.updates_rt.startup = on;
    }

    /// The window is closing for good: with a version staged by the Hub, make sure the Hub installs it. Call it in
    /// `on_exit` when the process ends there.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_pending_update(&mut self) {
        if self.updates_rt.restarting {
            return;
        }
        if let Some(updater) = self.updates_rt.updater.as_ref() {
            updater.closing();
        }
    }
}

/// One notice is enough: a second request while it is open shows nothing new.
fn notice(app: &VectorwaraqApp, text: String) {
    let Some(dialogs) = app.dialogs() else { return };
    dialogs.with(|h| {
        if !h.is_open::<HostedAlert>() {
            h.open(HostedAlert::new(Alert::new(tl!("VectorWaraq Updates").to_string(), text)));
        }
    });
}

/// Help › Check for Updates.
pub(crate) fn check(app: &mut VectorwaraqApp) -> Result<Value, String> {
    app.dialogs().ok_or("no window")?;
    #[cfg(not(target_arch = "wasm32"))]
    {
        if !app.updates_rt.allowed {
            notice(app, tl!("VectorWaraq Nightly's updates come from Waraq Hub.").to_string());
            return Ok(Value::Null);
        }
        let ctx = app.ui_ctx.clone().ok_or("no window")?;
        app.updates_rt.updater.get_or_insert_with(|| start(&ctx)).check_now();
    }
    #[cfg(target_arch = "wasm32")]
    notice(app, tl!("Update check is not supported in the web browser.").to_string());
    Ok(Value::Null)
}

/// Draws the update bar at the top of `ui`, when there is something to say, and carries out its restart.
pub(crate) fn show(app: &mut VectorwaraqApp, ui: &mut egui::Ui) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use crate::i18n::LangExt as _;
        use waraq_site_update::ui::{Action, Lang};

        if !app.updates_rt.allowed {
            return;
        }
        if app.updates_rt.startup && app.updates_rt.updater.is_none() {
            app.updates_rt.updater = Some(start(ui.ctx()));
        }
        let arabic = crate::i18n::current().code() == "ar";
        let lang = if arabic { Lang::Ar } else { Lang::En };
        let Some(updater) = app.updates_rt.updater.as_mut() else { return };
        if updater.show(ui, lang) != Action::Restart {
            return;
        }
        // The new version starts at once, so nothing may be left to save or finish.
        if !safe_to_close(app) {
            let text = if arabic {
                "احفظ عملك وأنهِ المهام الجارية، ثم اضغط «أعد التشغيل الآن» مرة أخرى."
            } else {
                "Save your work and let running tasks finish, then press “Restart now” again."
            };
            notice(app, text.to_string());
            return;
        }
        let Some(updater) = app.updates_rt.updater.as_mut() else { return };
        if updater.restart() {
            app.updates_rt.restarting = true;
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ui);
}

/// Whether an update may install and close the app: no document holds unsaved work, no save,
/// export, file opening, plug-in filter or Image Trace is running, no action is playing, no
/// dialog or file dialog is open, and no tool is in the middle of a drag or an edit it computes
/// on another thread.
#[cfg(not(target_arch = "wasm32"))]
fn safe_to_close(app: &VectorwaraqApp) -> bool {
    let session = &app.session;
    let dialog_open = app.dialogs().is_some_and(|d| d.with(|h| !h.open_dialogs().is_empty()));
    !crate::unsaved::any_dirty(app)
        && app.background.jobs.is_empty()
        && !crate::opening::long_operation_busy(app)
        && app.ui.action_playing.is_none()
        && !dialog_open
        && !app.file_dialog_open()
        && !session.in_interaction()
        && !session.tool_busy()
        && !session.tool_editing()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use serde_json::json;
    use vectorwaraq_engine::Session;
    use vectorwaraq_tools::{PointerEvent, PointerKind};

    /// With the check at start off, a window builds no updater, and the exit hook does nothing.
    #[test]
    fn no_updater_is_built_until_it_is_used() {
        let mut app = VectorwaraqApp::new(Session::new(), crate::Services::default());
        app.updates_rt = Runtime::for_identity(crate::os_window::LaunchIdentity::Stable);
        let ctx = crate::testing::ui_context();
        for _ in 0..4 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| show(&mut app, ui));
            out.textures_delta.clear();
        }
        app.start_pending_update();
        assert!(app.updates_rt.updater.is_none());
    }

    /// A nightly never builds an updater: its check names Waraq Hub.
    #[test]
    fn a_nightly_never_checks_downloads_or_installs_an_update() {
        use crate::os_window::LaunchIdentity;
        assert!(app_updates_allowed_for(LaunchIdentity::Stable));
        assert!(!app_updates_allowed_for(LaunchIdentity::NightlyV1));

        let mut app = app_with_saved_object();
        app.updates_rt = Runtime::for_identity(LaunchIdentity::NightlyV1);
        app.set_startup_update_check(true);
        let ctx = crate::unsaved::ready_for_test(&mut app);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| show(&mut app, ui));
        out.textures_delta.clear();
        check(&mut app).unwrap();
        assert!(app.updates_rt.updater.is_none());
        assert!(app.dialogs().unwrap().with(|h| h.is_open::<HostedAlert>()), "the check names Waraq Hub");
    }

    /// An app with one saved document holding a selected rectangle.
    #[cfg(not(target_arch = "wasm32"))]
    fn app_with_saved_object() -> VectorwaraqApp {
        let services = crate::Services { write: Some(Box::new(|_: &str, _: &[u8]| Ok(()))), ..Default::default() };
        let mut app = VectorwaraqApp::new(Session::new(), services);
        app.run("file.new", json!({"width": 200, "height": 200})).unwrap();
        app.run("shape.rectangle", json!({"x": 10, "y": 10, "width": 50, "height": 50})).unwrap();
        app.run("file.save", json!({"path": "/docs/saved.vectorwaraq"})).unwrap();
        assert!(!crate::unsaved::any_dirty(&app));
        app
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn unsaved_changes_dialogs_and_running_work_hold_an_update_back() {
        use waraq::ui::dialog::{Alert, HostedAlert};

        let mut app = app_with_saved_object();
        let ctx = crate::unsaved::ready_for_test(&mut app);
        assert!(safe_to_close(&app));

        app.run("shape.rectangle", json!({"x": 70, "y": 10, "width": 50, "height": 50})).unwrap();
        assert!(!safe_to_close(&app), "unsaved changes");
        app.run("file.save", json!({"path": "/docs/saved.vectorwaraq"})).unwrap();
        assert!(safe_to_close(&app));

        app.dialogs().unwrap().with(|h| {
            h.open(HostedAlert::new(Alert::new("About", "A dialog")));
        });
        assert!(!safe_to_close(&app), "a dialog");
        app.dialogs().unwrap().with(|h| h.cancel::<HostedAlert>(&ctx));
        assert!(safe_to_close(&app));

        let picker = crate::tests_picks::scripted(&mut app);
        // The command goes on with the answer: until then the dialog is open.
        app.run("file.open", json!({})).unwrap();
        assert!(app.file_dialog_open());
        assert!(!safe_to_close(&app), "a file dialog");
        picker.cancel();
        crate::tests_picks::poll(&mut app, &ctx);
        assert!(!app.file_dialog_open());
        assert!(safe_to_close(&app));

        app.services.write_shared = Some(std::sync::Arc::new(|_: &str, _: &[u8]| Ok(())));
        let (release, held) = std::sync::mpsc::channel::<()>();
        let work = move |_: crate::background::Writer| {
            let _ = held.recv();
            Ok(Value::Null)
        };
        // No label: a job the status bar does not list holds the close back too.
        crate::background::run(&mut app, true, String::new(), None, work, |_, r| r).unwrap();
        assert!(!safe_to_close(&app), "a background save");
        let _ = release.send(());
        crate::background::wait_all(&mut app);
        assert!(safe_to_close(&app));

        crate::opening::start(&mut app, "/art/Wait.vectorwaraq", vectorwaraq_format::save(&vectorwaraq_doc::Document::new(10.0, 10.0), false));
        assert!(!safe_to_close(&app), "a file opening");
        app.opening.pending.clear();
        assert!(safe_to_close(&app));

        use crate::panels::actions::tests_support::{action, push_set};
        use crate::panels::actions::{PlaybackSpeed, play};
        let step = ("object.move", json!({"dx": 1, "dy": 0}));
        app.ui.actions = waraq::automation::actions::ActionList::new();
        push_set(&mut app, "Test", vec![action("Move", &[step.clone(), step])]);
        app.ui.action_playback.speed = PlaybackSpeed::Step;
        assert_eq!(play(&mut app, 0, 0).unwrap()["pending"], json!(1));
        app.run("file.save", json!({"path": "/docs/saved.vectorwaraq"})).unwrap();
        crate::background::wait_all(&mut app);
        assert!(!safe_to_close(&app), "an action playing");
        app.ui.action_playing = None;
        assert!(safe_to_close(&app));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_gesture_or_a_tools_edit_holds_an_update_back() {
        let mut app = app_with_saved_object();
        let view = app.view_info();
        app.session.begin_interaction("Move").unwrap();
        assert!(!safe_to_close(&app), "an interaction");
        app.session.cancel_interaction().unwrap();
        assert!(safe_to_close(&app));

        app.select_tool("selection");
        app.session.pointer(&PointerEvent::new(PointerKind::Down, 150.0, 150.0), view).unwrap();
        app.session.pointer(&PointerEvent::new(PointerKind::Drag, 180.0, 180.0), view).unwrap();
        assert!(app.session.tool_busy() && !app.session.in_interaction());
        assert!(!safe_to_close(&app), "a drag with a tool");
        app.session.pointer(&PointerEvent::new(PointerKind::Up, 180.0, 180.0), view).unwrap();
        assert!(!app.session.tool_busy());
        assert!(safe_to_close(&app));

        // Enough segments for the merge to run on another thread.
        for k in 0..40 {
            app.run("shape.rectangle", json!({"x": 10 * k, "y": 100, "width": 20, "height": 20})).unwrap();
        }
        app.run("file.save", json!({"path": "/docs/saved.vectorwaraq"})).unwrap();
        app.run("select.all", json!({})).unwrap();
        app.select_tool("shapeBuilder");
        app.session.pointer(&PointerEvent::new(PointerKind::Move, 15.0, 110.0), view).unwrap();
        app.session.tool_poll(view, true).unwrap();
        app.session.pointer(&PointerEvent::new(PointerKind::Down, 15.0, 110.0), view).unwrap();
        app.session.pointer(&PointerEvent::new(PointerKind::Up, 15.0, 110.0), view).unwrap();
        assert!(app.session.tool_editing() && !crate::unsaved::any_dirty(&app), "the click starts a merge on another thread");
        assert!(!safe_to_close(&app), "a tool's edit");
        crate::unsaved::finish_pending(&mut app);
    }
}
