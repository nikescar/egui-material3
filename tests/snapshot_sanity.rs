// ============================================================================
// Module:       snapshot_sanity (integration test)
// Description:  Every committed snapshot PNG has content and its theme variants differ.
//
// Dependencies: image
// ============================================================================

//! A snapshot that is blank, a single colour, or identical to its other
//! theme variant passes its own comparison forever while checking nothing:
//! a widget that paints nothing, or ignores the theme, would be recorded
//! that way. This walks `tests/snapshots` and fails for any such file.

use std::collections::BTreeMap;
use std::path::Path;

/// Distinct colours below which an image counts as blank.
const MIN_DISTINCT_COLOURS: usize = 3;
/// The fraction of pixels that must differ between theme variants.
const MIN_DIFFERING_FRACTION: f64 = 0.01;

struct Snapshot {
    width: u32,
    height: u32,
    pixels: Vec<[u8; 4]>,
}

fn load(path: &Path) -> Result<Snapshot, Box<dyn std::error::Error>> {
    let image = image::open(path)?.to_rgba8();
    Ok(Snapshot {
        width: image.width(),
        height: image.height(),
        pixels: image.pixels().map(|p| p.0).collect(),
    })
}

fn distinct_colours(snapshot: &Snapshot) -> usize {
    let mut seen = std::collections::BTreeSet::new();
    for pixel in &snapshot.pixels {
        seen.insert(*pixel);
        if seen.len() >= MIN_DISTINCT_COLOURS {
            break;
        }
    }
    seen.len()
}

fn differing_fraction(a: &Snapshot, b: &Snapshot) -> f64 {
    if a.width != b.width || a.height != b.height {
        return 1.0;
    }
    let differing = a
        .pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(p, q)| p != q)
        .count();
    differing as f64 / a.pixels.len().max(1) as f64
}

/// `name_light.png` -> (`name`, `light`); the variant is the theme suffix.
fn split_variant(file: &str) -> Option<(&str, &str)> {
    let stem = file.strip_suffix(".png")?;
    for variant in ["_dark_high_contrast", "_light", "_dark"] {
        if let Some(base) = stem.strip_suffix(variant) {
            return Some((base, variant.trim_start_matches('_')));
        }
    }
    None
}

#[test]
fn snapshots_have_content_and_theme_variants_differ() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots");
    let mut problems = Vec::new();
    let mut groups: BTreeMap<String, Vec<(String, Snapshot)>> = BTreeMap::new();
    let mut count = 0_usize;
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        let Some(file) = path.file_name().and_then(|f| f.to_str()) else {
            continue;
        };
        // Failed runs leave `.new.png` and `.diff.png` files beside the
        // committed ones; only the committed snapshots are checked.
        if !file.ends_with(".png")
            || [".new.png", ".diff.png", ".old.png"]
                .iter()
                .any(|suffix| file.ends_with(suffix))
        {
            continue;
        }
        count += 1;
        let snapshot = load(&path)?;
        if distinct_colours(&snapshot) < MIN_DISTINCT_COLOURS {
            problems.push(format!("{file}: blank or a single colour"));
        }
        match split_variant(file) {
            Some((base, variant)) => groups
                .entry(base.to_owned())
                .or_default()
                .push((variant.to_owned(), snapshot)),
            None => problems.push(format!("{file}: no _light/_dark theme suffix")),
        }
    }
    for (base, variants) in &groups {
        if variants.len() < 2 {
            problems.push(format!("{base}: only one theme variant"));
        }
        for (i, (name_a, a)) in variants.iter().enumerate() {
            for (name_b, b) in variants.iter().skip(i + 1) {
                let fraction = differing_fraction(a, b);
                if fraction < MIN_DIFFERING_FRACTION {
                    problems.push(format!(
                        "{base}: {name_a} and {name_b} differ in only {:.3} % of pixels",
                        fraction * 100.0
                    ));
                }
            }
        }
    }
    assert!(count > 0, "snapshots found in {}", dir.display());
    assert!(
        problems.is_empty(),
        "{} suspicious snapshot(s) of {count}:\n{}",
        problems.len(),
        problems.join("\n")
    );
    Ok(())
}
