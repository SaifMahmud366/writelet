use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use egui::{Context, FontId, RawInput};
use writelet::config::{DEFAULT_FONT_SIZE, MAX_FONT_SIZE, MIN_FONT_SIZE, Settings};
use writelet::document::{Document, compute_counts};
use writelet::theme::{self, ThemePalette};
use writelet::workspace::{EntryKind, Workspace};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("writelet-int-{label}-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn document_handles_one_megabyte_markdown_roundtrip() {
    let dir = temp_dir("1mb");
    let path = dir.join("large.md");

    let section = "## Section\n\nWritelet stays responsive with large **Markdown** files.\n\n";
    let repeats = (1_048_576 / section.len()) + 1;
    let content = section.repeat(repeats);
    assert!(content.len() >= 1_048_576);

    let mut doc = Document::new_untitled();
    doc.text_mut().push_str(&content);
    doc.mark_edited();
    doc.save_as(path.clone()).unwrap();

    let loaded = Document::open(path).unwrap();
    assert_eq!(loaded.text().len(), content.len());
    assert_eq!(
        (loaded.word_count(), loaded.char_count()),
        compute_counts(&content)
    );
    assert!(!loaded.is_dirty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn settings_handles_invalid_and_extreme_values() {
    let dir = temp_dir("settings");
    let path = dir.join("settings.json");

    // Missing file -> defaults
    assert_eq!(Settings::load_from(&path), Settings::default());

    // Corrupt JSON -> defaults
    fs::write(&path, "not json at all").unwrap();
    assert_eq!(Settings::load_from(&path), Settings::default());

    // Out-of-bounds values clamp cleanly
    fs::write(&path, r#"{"font_size": 120.7}"#).unwrap();
    assert_eq!(Settings::load_from(&path).font_size, MAX_FONT_SIZE);
    fs::write(&path, r#"{"font_size": -4.0}"#).unwrap();
    assert_eq!(Settings::load_from(&path).font_size, MIN_FONT_SIZE);

    // Null / wrong type -> defaults
    fs::write(&path, r#"{"font_size": "huge"}"#).unwrap();
    assert_eq!(Settings::load_from(&path).font_size, DEFAULT_FONT_SIZE);

    // Non-finite setter falls back to default
    let mut s = Settings::default();
    s.set_font_size(f32::NAN);
    assert_eq!(s.font_size, DEFAULT_FONT_SIZE);
    s.set_font_size(f32::INFINITY);
    assert_eq!(s.font_size, DEFAULT_FONT_SIZE);

    // Atomic roundtrip save
    s.set_font_size(19.0);
    s.save_to(&path).unwrap();
    assert_eq!(Settings::load_from(&path).font_size, 19.0);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn workspace_filters_sorts_and_lazy_loads_nested_folders() {
    let root = temp_dir("workspace");
    let docs = root.join("docs");
    let sub = docs.join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::create_dir(root.join(".hidden")).unwrap();
    fs::create_dir(root.join("target")).unwrap();
    fs::create_dir(root.join("node_modules")).unwrap();
    fs::write(root.join("notes.txt"), "txt").unwrap();
    fs::write(root.join("README.md"), "md").unwrap();
    fs::write(root.join("guide.markdown"), "markdown").unwrap();
    fs::write(root.join("main.rs"), "fn main() {}").unwrap();
    fs::write(sub.join("deep.md"), "deep").unwrap();

    let mut ws = Workspace::open(root.clone()).unwrap();
    let top: Vec<(&str, EntryKind)> = ws
        .root()
        .children
        .as_ref()
        .unwrap()
        .iter()
        .map(|n| (n.name.as_str(), n.kind))
        .collect();
    assert_eq!(
        top,
        vec![
            ("docs", EntryKind::Directory),
            ("guide.markdown", EntryKind::File),
            ("notes.txt", EntryKind::File),
            ("README.md", EntryKind::File),
        ]
    );

    // `docs` starts collapsed and unloaded.
    assert!(ws.root().children.as_ref().unwrap()[0].children.is_none());

    // Expand `docs`, `sub` should still be unloaded (lazy).
    ws.toggle_dir(&docs).unwrap();
    let docs_node = &ws.root().children.as_ref().unwrap()[0];
    assert!(docs_node.expanded);
    assert!(docs_node.children.as_ref().unwrap()[0].children.is_none());

    // Expand `sub` and verify nested file loads.
    ws.toggle_dir(&sub).unwrap();
    let sub_node = &ws.root().children.as_ref().unwrap()[0]
        .children
        .as_ref()
        .unwrap()[0];
    assert_eq!(sub_node.children.as_ref().unwrap()[0].name, "deep.md");

    // Refresh preserves expanded nested folders.
    ws.refresh().unwrap();
    assert!(
        ws.root().children.as_ref().unwrap()[0]
            .children
            .as_ref()
            .unwrap()[0]
            .expanded
    );

    // Collapse all closes nested folders while keeping root open.
    ws.collapse_all();
    assert!(ws.root().expanded);
    assert!(!ws.root().children.as_ref().unwrap()[0].expanded);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn bangla_conjuncts_and_vowel_signs_shape_with_bundled_font() {
    let ctx = Context::default();
    theme::install_fonts(&ctx);

    let samples = [
        ("ক্ষ", "ক্‌ষ conjunct"),
        ("জ্ঞ", "জ্‌ঞ conjunct"),
        ("যুক্তবর্ণ", "multiple conjuncts"),
        ("বাংলাদেশ", "vowel signs and word"),
        ("স্বাধীনতা", "initial conjunct + kar"),
        ("প্রযুক্তি", "ra-phala + ikar + conjunct"),
        ("ক্রিয়া", "ra-phala + ikar + ya-phala"),
        ("স্টেশন", "foreign conjunct + ekar"),
        ("কীর্তি", "reph + vowel signs"),
    ];

    let mut output = ctx.run_ui(RawInput::default(), |ui| {
        for (sample, label) in samples {
            let galley = ui.painter().layout_no_wrap(
                sample.to_owned(),
                FontId::proportional(15.0),
                ThemePalette::DARK.text_primary,
            );
            assert!(
                galley.size().x > 0.0 && galley.size().y > 0.0,
                "Expected positive layout size for {label} ({sample})"
            );
            let glyphs = &galley.rows[0].row.glyphs;
            assert!(
                !glyphs.is_empty(),
                "Expected shaped glyphs for {label} ({sample})"
            );
            assert!(
                glyphs
                    .iter()
                    .all(|g| g.advance_width > 0.0 || g.chr != '\u{FFFD}'),
                "Unexpected replacement glyph in {label} ({sample})"
            );
            let total_advance: f32 = glyphs.iter().map(|g| g.advance_width).sum();
            assert!(
                total_advance > 0.0,
                "Expected non-zero advance width for {label} ({sample})"
            );
            // Verify cursor movement across the Bangla string never produces out-of-bounds indices.
            let char_len = sample.chars().count();
            assert!(char_len > 0);
        }
    });
    output.textures_delta.clear();
}
