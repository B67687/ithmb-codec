//! Regression tests for ArtworkDB files whose MHNI records reference external
//! `.ithmb` files instead of carrying inline pixel data (issue #15).
//!
//! Sample: `samples/reuhno-reference/ArtworkDB` — 30 MHNI records, all 76-byte
//! headers in the classic field layout, all pointing into external files
//! listed in `manifest.csv`.
#![allow(clippy::pedantic, clippy::unwrap_used, reason = "strict migration")]

use divan as _;
use image as _;
#[cfg(feature = "logging")]
use log as _;
#[cfg(feature = "cache")]
use lru as _;
use proptest as _;
use thiserror as _;
use zune_jpeg as _;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use ithmb_core::open_ithmb;
use ithmb_core::photodb::parser::{PhotoDbEntryKind, try_parse_photodb};

fn sample_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/reuhno-reference")
}

fn artworkdb() -> Vec<u8> {
    std::fs::read(sample_dir().join("ArtworkDB")).unwrap()
}

/// `(format_id, ithmb_offset, image_size, declared_w, declared_h)` from manifest.csv.
fn manifest_rows() -> Vec<(i32, i32, i32, i32, i32)> {
    let text = std::fs::read_to_string(sample_dir().join("manifest.csv")).unwrap();
    text.lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let cols: Vec<&str> = line.split(',').collect();
            let format: i32 = cols[0]
                .trim_start_matches('F')
                .split('_')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            (
                format,
                cols[1].parse().unwrap(),
                cols[2].parse().unwrap(),
                cols[3].parse().unwrap(),
                cols[4].parse().unwrap(),
            )
        })
        .collect()
}

#[test]
fn parses_all_thirty_entries() {
    let mut entries = Vec::new();
    try_parse_photodb(&artworkdb(), &mut entries).unwrap();
    assert_eq!(entries.len(), 30);
}

#[test]
fn every_entry_is_an_external_reference_with_no_inline_data() {
    let mut entries = Vec::new();
    try_parse_photodb(&artworkdb(), &mut entries).unwrap();
    for (i, entry) in entries.iter().enumerate() {
        assert_eq!(
            entry.kind,
            PhotoDbEntryKind::ExternalReference,
            "entry {i} (format {}, offset {}) should be external",
            entry.format_id,
            entry.ithmb_offset
        );
        assert!(
            entry.data.is_empty(),
            "entry {i} must not carry inline data sliced from the container"
        );
    }
}

#[test]
fn metadata_matches_the_manifest_for_all_thirty_entries() {
    let mut entries = Vec::new();
    try_parse_photodb(&artworkdb(), &mut entries).unwrap();

    let mut got: Vec<(i32, i32, i32, i32, i32)> = entries
        .iter()
        .map(|e| (e.format_id, e.ithmb_offset, e.image_size, e.width, e.height))
        .collect();
    let mut want = manifest_rows();
    got.sort_unstable();
    want.sort_unstable();
    assert_eq!(got, want);
}

#[test]
fn external_entries_carry_their_ithmb_filenames() {
    let mut entries = Vec::new();
    try_parse_photodb(&artworkdb(), &mut entries).unwrap();

    let text = std::fs::read_to_string(sample_dir().join("manifest.csv")).unwrap();
    let mut expected: Vec<String> = text
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').next().unwrap().to_string())
        .collect();
    expected.sort();

    let mut got: Vec<String> = entries.iter().map(|e| e.ithmb_path.clone()).collect();
    got.sort();
    assert_eq!(got, expected);
}

#[test]
fn open_ithmb_does_not_decode_container_bytes_as_pixels() {
    let images = open_ithmb(&artworkdb(), &AtomicBool::new(false), None).unwrap();
    assert!(
        images.is_empty(),
        "external-reference ArtworkDB must not yield images from container bytes; got {} image(s), first {}x{}",
        images.len(),
        images.first().map_or(0, |i| i.width),
        images.first().map_or(0, |i| i.height)
    );
}
