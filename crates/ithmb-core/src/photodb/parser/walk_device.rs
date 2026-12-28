//! Device-layout (`ArtworkDB`) tree walker.
//!
//! Real iPod Classic `ArtworkDB` files differ from the minimal fixtures the
//! main walker builds:
//!
//! - chunk headers are variable-length: `header_size` is the header length and
//!   children start at `pos + header_size` (MHFD 132, MHSD 96, MHL 92, MHII 152,
//!   MHNI 76, MHOD 24 on the reference sample);
//! - the field at `+8` is a total length for MHFD / MHSD / MHII, a count for
//!   MHL (`mhli`), a chunk length for MHOD, and the length of the MHNI record
//!   including its filename MHOD for MHNI;
//! - MHNI records sit inside container MHODs (tag at `+12` = 2):
//!   `mhii -> mhod -> mhni -> mhod(filename)`.
//!
//! The main walker (`walk.rs`) implements the simplified fixed-header layout
//! used by the synthetic fixtures. `try_parse_photodb` picks this walker when
//! the MHFD header is larger than the 12-byte simplified one.

use crate::error::DecodeError;
use crate::photodb::types::*;

use super::walk::{MAX_DEPTH, classify_mhni_payload};
use super::{PhotoDbEntry, PhotoDbEntryKind, PhotoDbMetadata};

/// Walk a device-layout chunk tree in `data[start..end]`, collecting MHNI
/// entries into `entries`.
///
/// # Errors
///
/// Returns [`DecodeError::BufferTooShort`] if an MHNI header cannot be read.
pub(super) fn walk_device_entries(
    data: &[u8],
    start: usize,
    end: usize,
    little_endian: bool,
    entries: &mut Vec<PhotoDbEntry>,
    depth: u32,
) -> Result<(), DecodeError> {
    if depth > MAX_DEPTH || start >= end || start >= data.len() {
        return Ok(());
    }

    let limit = end.min(data.len());
    let mut pos = start;
    while pos + 8 <= limit {
        let magic = read_u32(data, pos, little_endian);
        let hdr_size = read_u32(data, pos + 4, little_endian) as usize;
        let field8 = read_u32(data, pos + 8, little_endian) as usize;
        if hdr_size < 8 {
            break;
        }

        // MHL (`mhli`) is the exception: `+8` is a child count, not a length.
        // Its bounds are the parent range; each MHII child carries its own
        // total length at `+8`.
        if magic == MHL {
            let count = field8;
            let mut child = pos + hdr_size;
            for _ in 0..count {
                if child + 8 > limit {
                    break;
                }
                let child_total = read_u32(data, child + 8, little_endian) as usize;
                let child_hdr = read_u32(data, child + 4, little_endian) as usize;
                if child_hdr < 8 || child_total < child_hdr || child + child_total > limit {
                    break;
                }
                walk_device_entries(
                    data,
                    child + child_hdr,
                    child + child_total,
                    little_endian,
                    entries,
                    depth + 1,
                )?;
                child += child_total;
            }
            // Children were walked above; continue after the last one (not
            // after the header, or they would be visited a second time).
            pos = child;
            continue;
        }

        // Every other chunk must have a sane header and total span. Anything
        // else means the stream is not what we think it is — stop rather than
        // guess.
        if field8 < hdr_size || pos.saturating_add(field8) > limit {
            break;
        }
        let chunk_end = pos + field8;

        match magic {
            MHFD | MHSD | MHII | MHBA | MHIA => {
                walk_device_entries(data, pos + hdr_size, chunk_end, little_endian, entries, depth + 1)?;
            }

            MHNI => {
                let mut record_end = pos;
                let mhni = MhniHeader::parse(data, &mut record_end, little_endian)?;
                let (entry_data, kind) = classify_mhni_payload(data, mhni.ithmb_offset, mhni.image_size, record_end);
                entries.push(PhotoDbEntry {
                    format_id: mhni.format_id,
                    data: entry_data,
                    ithmb_offset: mhni.ithmb_offset,
                    image_size: mhni.image_size,
                    width: mhni.width,
                    height: mhni.height,
                    kind,
                    ithmb_path: String::new(),
                    metadata: PhotoDbMetadata::default(),
                });
                // The MHNI record covers its filename MHOD(s).
                walk_device_entries(data, record_end, chunk_end, little_endian, entries, depth + 1)?;
            }

            MHOD => {
                let tag = read_u32(data, pos + 12, little_endian);
                if tag == 2 {
                    // Container MHOD — recurses into child MHNI/MHOD chunks.
                    walk_device_entries(data, pos + hdr_size, chunk_end, little_endian, entries, depth + 1)?;
                } else if let Some(last) = entries.last_mut() {
                    attach_mhod_string(data, pos, hdr_size, chunk_end, little_endian, last);
                }
            }

            _ => break,
        }

        pos = chunk_end;
    }

    Ok(())
}

/// Decode a classic MHOD string payload (12-byte prefix before the text) and
/// attach it to the most recent entry.
fn attach_mhod_string(
    data: &[u8],
    pos: usize,
    hdr_size: usize,
    chunk_end: usize,
    little_endian: bool,
    last: &mut PhotoDbEntry,
) {
    let payload = pos + hdr_size;
    if payload + 12 > chunk_end {
        return;
    }
    let byte_count = read_u32(data, payload, little_endian) as usize;
    let encoding = read_u32(data, payload + 4, little_endian);
    let text_start = payload + 12;
    if text_start + byte_count > chunk_end {
        return;
    }
    let raw = &data[text_start..text_start + byte_count];
    let text = if encoding == 2 {
        let units: Vec<u16> = raw
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&u| u != 0)
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(raw).trim_end_matches('\0').to_string()
    };
    if text.is_empty() {
        return;
    }
    if last.kind == PhotoDbEntryKind::ExternalReference && last.ithmb_path.is_empty() && text.starts_with(':') {
        last.ithmb_path = text.trim_start_matches(':').to_string();
    }
    last.metadata.mhod_strings.push(text);
}
