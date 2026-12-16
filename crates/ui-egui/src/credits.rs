//! The About dialog's credits: every contributor (GitHub login always; display and real names only
//! with recorded consent) and the AI models that helped. The tables are baked into the binary by
//! build.rs from contributors/contributors.json; nothing is read at run time.

use waraq::ui::patterns::form_dialogs::{AboutInfo, AboutLink, Credits, HostedAbout};
use waraq::ui::runtime::env::WordRows;

use crate::VectorwaraqApp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contributor {
    pub login: &'static str,
    pub display_name: Option<&'static str>,
    pub real_name: Option<&'static str>,
    pub prs: u64,
    pub commits: u64,
    pub lines_added: u64,
    pub lines_deleted: u64,
    pub binary_added: u64,
    pub binary_deleted: u64,
    /// ISO 8601 UTC; empty for someone credited only through a merged PR.
    pub first_commit: &'static str,
    pub last_commit: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    pub company: &'static str,
    pub model: &'static str,
    pub version: &'static str,
    pub commits: u64,
    pub lines_added: u64,
    pub lines_deleted: u64,
}

#[allow(dead_code)]
mod baked {
    use super::{Contributor, Model};
    include!(concat!(env!("OUT_DIR"), "/credits.rs"));
}
#[cfg(test)]
use baked::CONTRIBUTORS;

/// The About dialog's credits: VectorWaraq lists none; the licences are in the files beside the program.
pub fn credits() -> Credits {
    Credits::new(Vec::new(), Vec::new(), 0)
}

/// The About tab's contents.
pub fn about_info(app: &mut VectorwaraqApp) -> AboutInfo {
    let links = crate::community::link_urls(app).map(|(label, url)| AboutLink::new(tl!(label), url));
    let mut built_with =
        tl!("MIT OR Apache-2.0. Fonts: Source Sans 3, Inter, IBM Plex Sans Arabic, JetBrains Mono (OFL). Icons: Lucide (ISC).").to_string();
    // The GPU the window renders with, for bug reports (Preferences › Performance picks it).
    if let Some(adapter) = &app.graphics_adapter {
        built_with.push('\n');
        built_with.push_str(&crate::i18n::fmt(tl!("Graphics: {adapter}"), &[("adapter", adapter.as_str())]));
    }
    let info = AboutInfo::new(about_name(),tl!("Open-source vector illustration in pure Rust."), crate::os_window::version())
        .links(links)
        .built_with(built_with)
        .icon(crate::brand::image());
    info
}

/// The app's name as About shows it: in the interface language, or the launch identity's own name.
fn about_name() -> &'static str {
    if crate::os_window::stable_services_allowed() { tl!("VectorWaraq") } else { crate::os_window::name() }
}

/// The words that title About in the interface language while it is open, for the window's shell to show it under:
/// the framework's "About {app}" title has no translation of its own.
pub(crate) fn title_words(app: &VectorwaraqApp) -> Option<WordRows> {
    let open = app.dialogs()?.with(|host| host.is_open::<HostedAbout>());
    let title = waraq::i18n::Word::keyed("aboutDialog.title", "About {app}");
    // The framework falls back to English unless the text keeps `{app}`.
    open.then(|| {
        let mut text = tl!("About VectorWaraq").replace(tl!("VectorWaraq"), "{app}");
        // The title is laid out left to right: a closing right-to-left mark keeps a Hebrew or Arabic title in its own
        // order around the app name, which the framework inserts as an isolate.
        if text.chars().any(|c| ('\u{0590}'..='\u{08FF}').contains(&c)) {
            text.push('\u{200F}');
        }
        WordRows::new().row(title, text)
    })
}

/// Help › About: opens the dialog on the window's host unless it is open. Before the window's first
/// frame there is no host and nothing opens.
pub fn open(app: &mut VectorwaraqApp) {
    let (Some(host), Some(ctx)) = (app.dialogs(), app.ui_ctx.clone()) else { return };
    let dialog = HostedAbout::new(about_info(app), credits());
    // An open About stays as it is: a second request has nothing to add.
    let _ = host.with(|h| h.open_unless_open_in(&ctx, dialog).ok());
}

/// Opens the link the user activated in the About dialog, once. Only browsable URLs open.
pub fn open_taken_link(app: &mut VectorwaraqApp) {
    let Some(host) = app.dialogs() else { return };
    let link = host.with(|h| h.get_mut::<HostedAbout>().and_then(HostedAbout::take_link));
    if let Some(url) = link
        && crate::services::browsable_url(&url).is_ok()
    {
        app.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// build.rs bakes a display or real name only for a login whose people.toml entry is verified;
    /// this keeps that rule from silently loosening.
    #[test]
    fn every_baked_name_has_its_owners_consent() {
        let json: serde_json::Value = serde_json::from_str(include_str!("../../../contributors/contributors.json")).unwrap();
        let people = include_str!("../../../contributors/people.toml");
        let rows = json["contributors"].as_array().cloned().unwrap_or_default();
        for c in CONTRIBUTORS.iter().filter(|c| c.display_name.is_some() || c.real_name.is_some()) {
            let verified = rows.iter().any(|r| r["login"] == c.login && r["people_entry"] == true);
            assert!(verified, "{} has a baked name without a verified entry", c.login);
            let header = people.contains(&format!("[people.{}]", c.login)) || people.contains(&format!("[people.\"{}\"]", c.login));
            assert!(header, "{} has no [people.{}] entry", c.login, c.login);
        }
    }
}
