//! What the Tool Options dialogs share: their title, setting a tool's options, the reference point row and reading a
//! length a dialog holds.

// PLAN: ui-egui reaches the framework through `waraq::..`; the crate's Cargo.toml needs the `waraq` dependency
// (hub-w1 owns the manifest).
use waraq::behavior::Anchor9;
use waraq::i18n::Word;
use waraq::ui::contract::{Bind, Show as _};
use waraq::ui::patterns::form_dialogs::{DialogFields, Param};
use waraq::ui::pickers::{ReferencePoint, ReferencePointLook};
use waraq::ui::runtime::env::{Label, WordRows, WordsOverride, with_env};
use serde_json::{Map, Value, json};
use vectorwaraq_doc::Unit;

use crate::VectorwaraqApp;

/// The title of `tool`'s options dialog: "{tool} Options".
pub(crate) fn title(tool: &str) -> String {
    let label = vectorwaraq_tools::tool_info(tool).map_or("", |t| t.label);
    crate::i18n::fmt(tl!("{tool} Options"), &[("tool", tl!(label))])
}

/// Sets `tool`'s options to `values` (`tool.setOption`), the options its next drag and click use.
pub(crate) fn set_options(app: &mut VectorwaraqApp, tool: &str, values: Map<String, Value>) -> Result<(), String> {
    app.run("tool.setOption", json!({"tool": tool, "values": values})).map(|_| ())
}

/// The reference point `key` holds as an index 0-8 into [`Anchor9::ALL`] (top left first, row by row); an
/// index past 8 is 8 and a missing or negative one is 0.
pub(crate) fn reference_index(fields: &DialogFields, key: &str) -> usize {
    fields.int(key).map_or(0, |n| n.clamp(0, 8) as usize)
}

/// The dialog reference picker's corner labels use the app catalog's existing title-case keys.
fn localized_reference_corners() -> WordRows {
    [
        (Word::keyed("referencePoint.topLeft", "Top left"), "Top Left"),
        (Word::keyed("referencePoint.topRight", "Top right"), "Top Right"),
        (Word::keyed("referencePoint.bottomLeft", "Bottom left"), "Bottom Left"),
        (Word::keyed("referencePoint.bottomRight", "Bottom right"), "Bottom Right"),
    ]
    .into_iter()
    .fold(WordRows::new(), |rows, (word, source)| {
        let translated = tl!(source);
        if translated == source { rows } else { rows.row(word, translated) }
    })
}

/// A row of the nine-point reference picker over the index `key` holds ([`reference_index`]).
pub(crate) fn reference_param(key: &str, label: impl Into<Label>) -> Param {
    let name = key.to_owned();
    Param::custom(key, label, move |ui, fields, _| {
        let shown = reference_index(fields, &name);
        let mut anchor = Some(Anchor9::ALL.get(shown).copied().unwrap_or(Anchor9::TopLeft));
        let picker = ReferencePoint::new(tl!("Reference Point"), Bind::bound(&mut anchor)).look(ReferencePointLook::Squares);
        let show = |ui: &mut egui::Ui| picker.show(ui);
        let words = localized_reference_corners();
        let edit = if words.iter().next().is_some() {
            with_env(ui, |overrides| overrides.words = Some(WordsOverride::Overlay(words)), show)
        } else {
            show(ui)
        };
        if let Some(picked) = Anchor9::ALL.iter().position(|point| Some(*point) == anchor).filter(|at| *at != shown) {
            fields.set(name.clone(), picked as i64);
        }
        edit.response
    })
    .opens_with(0_i64)
}

/// The length `key` holds in points: a number as it is, a text as a length with or without a unit
/// ("25.4 mm"), so automation that types a unit still reads. `default` when the key is missing or does not read.
pub(crate) fn length_of(fields: &DialogFields, key: &str, default: f64) -> f64 {
    fields.number(key).or_else(|| fields.text(key).and_then(|text| Unit::Points.parse(text))).unwrap_or(default)
}
