//! VectorWaraq's Arabic checks: Arabic text objects on the canvas, their SVG export and reopening,
//! and the Arabic interface. With `WARAQ_RENDER_DIR` set the tests write the pictures there, for a
//! person to look at (CI uploads the folder).

use std::path::PathBuf;

use serde_json::{Value, json};
use vectorcraft_engine::Session;

use crate::VectorcraftApp;

/// Joined letters, lam-alef (all four forms), harakat, and Arabic mixed with digits and Latin.
const LINES: [&str; 4] = [
    "السلام عليكم ورحمة الله وبركاته",
    "لا لأ لإ لآ - الإعلانات للأطفال",
    "بِسْمِ ٱللَّهِ ٱلرَّحْمَـٰنِ ٱلرَّحِيمِ",
    "الإصدار 0.25 من VectorWaraq في 2026 (١٢٣)",
];

fn out_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("WARAQ_RENDER_DIR")?);
    std::fs::create_dir_all(&dir).unwrap();
    Some(dir)
}

fn save(name: &str, bytes: &[u8]) {
    if let Some(dir) = out_dir() {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
}

/// The bytes of a `document.export` reply.
fn payload(reply: &Value) -> Vec<u8> {
    if let Some(b64) = reply["dataBase64"].as_str() {
        return vectorcraft_format::base64_decode(b64).unwrap();
    }
    reply["text"].as_str().or_else(|| reply["data"].as_str()).expect("an export payload").as_bytes().to_vec()
}

/// The PNG on a white page, saved as `name`; returns how many of its pixels are inked.
fn on_white(name: &str, png: &[u8]) -> usize {
    let mut img = image::load_from_memory(png).unwrap().to_rgba8();
    let mut inked = 0;
    for p in img.pixels_mut() {
        let a = u32::from(p.0[3]);
        for c in 0..3 {
            p.0[c] = ((u32::from(p.0[c]) * a + 255 * (255 - a)) / 255) as u8;
        }
        p.0[3] = 255;
        if p.0[0] < 128 {
            inked += 1;
        }
    }
    if let Some(dir) = out_dir() {
        img.save(dir.join(name)).unwrap();
    }
    inked
}

fn text_document(app: &mut VectorcraftApp, font: Option<&str>) {
    app.run("file.new", json!({"width": 640, "height": 360})).unwrap();
    for (i, line) in LINES.iter().enumerate() {
        // Right-to-left point text grows leftwards from its anchor.
        let mut p = json!({"x": 600, "y": 70 + 80 * i, "text": line, "size": 34});
        if let Some(font) = font {
            p["font"] = json!(font);
            p["style"] = json!("Regular");
        }
        app.run("text.create", p).unwrap();
    }
}

fn arabic_embedded() -> bool {
    vectorcraft_text::CRAFT_FONTS.iter().any(|f| f.family == "IBM Plex Sans Arabic")
}

#[test]
fn arabic_text_objects_render_and_survive_svg() {
    if !arabic_embedded() {
        eprintln!("skipped: built without IBM Plex Sans Arabic in CRAFT_FONTS_DIR");
        return;
    }
    for (name, font) in [("default", None), ("plex", Some("IBM Plex Sans Arabic"))] {
        let mut app = VectorcraftApp::new(Session::new(), Default::default());
        text_document(&mut app, font);

        let png = payload(&app.run("document.export", json!({"format": "png"})).unwrap());
        assert!(on_white(&format!("canvas-{name}.png"), &png) > 3000, "{name}: the Arabic text drew");

        let svg = payload(&app.run("document.export", json!({"format": "svg"})).unwrap());
        save(&format!("export-{name}.svg"), &svg);
        assert!(!svg.is_empty());

        let b64 = vectorcraft_format::base64_encode(&svg);
        app.run("document.open", json!({"name": "arabic.svg", "dataBase64": b64})).unwrap();
        let png = payload(&app.run("document.export", json!({"format": "png"})).unwrap());
        assert!(on_white(&format!("svg-reopened-{name}.png"), &png) > 3000, "{name}: the reopened SVG drew");
    }
}

#[test]
fn arabic_ui_prefers_ibm_plex() {
    if !arabic_embedded() {
        eprintln!("skipped: built without IBM Plex Sans Arabic in CRAFT_FONTS_DIR");
        return;
    }
    let mut app = VectorcraftApp::new(Session::new(), Default::default());
    let ctx = crate::testing::ui_context();
    app.session.prefs.interface_language = "ar".into();
    crate::configure_ui_fonts(&ctx, app.ui_language(), None).install(&ctx);
    crate::testing::part_frame(&mut app, &ctx, egui::RawInput::default(), |_, ui| {
        ui.ctx().fonts(|fonts| {
            let chain = &fonts.definitions().families[&egui::FontFamily::Proportional];
            let plex = chain.iter().position(|face| face.starts_with("IBM Plex Sans Arabic"));
            let noto = chain.iter().position(|face| face.starts_with("Noto Sans Arabic"));
            assert!(plex.is_some(), "no IBM Plex Sans Arabic in {chain:?}");
            assert!(noto.is_none_or(|n| plex.is_some_and(|p| p < n)), "IBM Plex Sans Arabic comes first: {chain:?}");
        });
    });
}

/// One frame as the hosts run the window's, which gives the framework the interface language.
fn step(h: &mut egui_kittest::Harness<'static, VectorcraftApp>) {
    let ctx = h.ctx.clone();
    let app = h.state_mut();
    app.adopt_context(&ctx);
    craft::ui::shell::embed::before_input(&ctx, |out| app.frame_input(out));
    h.step();
    crate::testing::run_fired(h.state_mut(), &ctx);
}

#[test]
fn arabic_interface_screens() {
    let Some(dir) = out_dir() else {
        eprintln!("skipped: set WARAQ_RENDER_DIR to write the pictures");
        return;
    };
    let size = egui::vec2(1280.0, 820.0);
    for screen in ["home", "editor", "preferences", "about"] {
        let mut app = VectorcraftApp::new(Session::new(), Default::default());
        app.session.prefs.interface_language = "ar".into();
        if screen != "home" {
            text_document(&mut app, Some("IBM Plex Sans Arabic"));
        }
        let mut ready = false;
        let mut h = egui_kittest::Harness::builder().with_size(size).wgpu().build_ui_state(
            move |ui, app: &mut VectorcraftApp| {
                if !std::mem::replace(&mut ready, true) {
                    crate::testing::install(ui.ctx());
                    egui_extras::install_image_loaders(ui.ctx());
                    crate::configure_ui_fonts(ui.ctx(), app.ui_language(), None).install(ui.ctx());
                    return;
                }
                app.tick(ui.ctx());
                app.ui(ui);
            },
            app,
        );
        let root = h.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default();
        root.inner_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
        root.focused = Some(true);
        for _ in 0..3 {
            step(&mut h);
        }
        match screen {
            "preferences" => {
                h.state_mut().run("edit.preferences", json!({})).unwrap();
            }
            "about" => {
                h.state_mut().run("help.about", json!({})).unwrap();
            }
            _ => {}
        }
        // The canvas draws on a worker; give it a few frames.
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            step(&mut h);
        }
        h.render().unwrap().save(dir.join(format!("ui-{screen}.png"))).unwrap();
    }
}
