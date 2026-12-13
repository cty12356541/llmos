//! Validate the PNG container, the decoded pixels and the exact zlib stream.

use std::io::{BufRead, Cursor, Seek};

use flate2::{Decompress, FlushDecompress, Status};
use png::{ColorType, DecodeOptions, Decoder, Info, InterlaceInfo, Limits, Reader, chunk};

use super::Result;

const INVALID: &str = "expected one complete static PNG";

pub(super) fn validate_png(data: &[u8]) -> Result<()> {
    let mut cursor = Cursor::new(data);
    let mut options = DecodeOptions::default();
    options.set_ignore_checksums(false);
    options.set_skip_ancillary_crc_failures(false);
    let mut decoder = Decoder::new_with_options(&mut cursor, options);
    decoder.set_limits(Limits { bytes: 4 << 20 });
    let header = decoder.read_header_info().map_err(|_| INVALID)?;
    if header.width > 2048 || header.height > 2048 {
        return Err("PNG exceeds 2048 x 2048");
    }
    let compressed = idat_bytes(data, header)?;
    let mut reader = decoder.read_info().map_err(|_| INVALID)?;
    if reader.info().animation_control.is_some() {
        return Err(INVALID);
    }
    let expected = validate_rows(&mut reader)?;
    reader.finish().map_err(|_| INVALID)?;
    if cursor.position() != data.len() as u64 {
        return Err(INVALID);
    }
    validate_stream(&compressed, expected)
}

fn validate_rows<R: BufRead + Seek>(reader: &mut Reader<R>) -> Result<u64> {
    let info = reader.info();
    let width = info.width as usize;
    let depth = info.bit_depth as u8;
    let stride = info.raw_row_length() - 1;
    let mut indices = Vec::new();
    let mut colors = 0;
    if info.color_type == ColorType::Indexed {
        let palette = info.palette.as_ref().ok_or(INVALID)?;
        colors = palette.len() / 3;
        if !(1..=1 << depth).contains(&colors) {
            return Err(INVALID);
        }
        // Only Adam7 needs reassembly, at most one byte per pixel (4 MiB).
        if info.interlaced {
            indices.resize(stride * info.height as usize, 0);
        }
    }
    // Ignore padding bits beyond the width of a packed row.
    let check_indices = |row: &[u8]| {
        let bits = usize::from(depth);
        for offset in (0..width * bits).step_by(bits) {
            let shift = 8 - bits - offset % 8;
            let index = usize::from(row[offset / 8] >> shift) & ((1 << bits) - 1);
            if index >= colors {
                return Err(INVALID);
            }
        }
        Ok(())
    };
    let mut expected = 0;
    while let Some(row) = reader.next_interlaced_row().map_err(|_| INVALID)? {
        // The identity transform preserves the packed width of each pass.
        // Include one filter byte for every nonempty scanline.
        expected += row.data().len() as u64 + 1;
        if colors != 0 {
            match row.interlace() {
                InterlaceInfo::Null(_) => check_indices(row.data())?,
                InterlaceInfo::Adam7(pass) => {
                    png::expand_interlaced_row(&mut indices, stride, row.data(), pass, depth);
                }
            }
        }
    }
    for row in indices.chunks_exact(stride) {
        check_indices(row)?;
    }
    Ok(expected)
}

// png may ignore malformed ancillary chunks or narrow tRNS samples to
// the image depth. Check the original bytes before that normalization.
fn valid_transparency(info: &Info<'_>, colors: usize, payload: &[u8]) -> bool {
    match info.color_type {
        ColorType::Indexed => (1..=colors).contains(&payload.len()),
        ColorType::Grayscale | ColorType::Rgb => {
            payload.len() == 2 * info.color_type.samples()
                && payload.as_chunks::<2>().0.iter().all(|&pair| {
                    u32::from(u16::from_be_bytes(pair)) < (1_u32 << info.bit_depth as u8)
                })
        }
        ColorType::GrayscaleAlpha | ColorType::Rgba => false,
    }
}

// Concatenate only the IDAT payloads (at most the 256 KiB attachment size).
// png checks CRCs and decodes rows, but may accept an incomplete zlib trailer.
fn idat_bytes(data: &[u8], info: &Info<'_>) -> Result<Vec<u8>> {
    let mut chunks = data.get(8..).ok_or(INVALID)?;
    let mut compressed = None;
    let mut ended = false;
    let mut colors = 0;
    let mut has_transparency = false;
    while !chunks.is_empty() {
        let (header, rest) = chunks.split_at_checked(8).ok_or(INVALID)?;
        let len = u32::from_be_bytes(header[..4].try_into().map_err(|_| INVALID)?);
        let (payload, rest) = rest.split_at_checked(len as usize).ok_or(INVALID)?;
        chunks = rest.get(4..).ok_or(INVALID)?;
        let kind = chunk::ChunkType(header[4..].try_into().map_err(|_| INVALID)?);
        if !kind.0.iter().all(u8::is_ascii_alphabetic) || chunk::reserved_set(kind) {
            return Err(INVALID);
        }
        match kind {
            chunk::PLTE => {
                if compressed.is_some()
                    || has_transparency
                    || matches!(
                        info.color_type,
                        ColorType::Grayscale | ColorType::GrayscaleAlpha
                    )
                    || !payload.len().is_multiple_of(3)
                {
                    return Err(INVALID);
                }
                colors = payload.len() / 3;
            }
            chunk::tRNS => {
                if compressed.is_some()
                    || has_transparency
                    || !valid_transparency(info, colors, payload)
                {
                    return Err(INVALID);
                }
                has_transparency = true;
            }
            chunk::IDAT if !ended => compressed
                .get_or_insert_with(Vec::new)
                .extend_from_slice(payload),
            chunk::IDAT | chunk::acTL | chunk::fcTL | chunk::fdAT => return Err(INVALID),
            _ => ended = compressed.is_some(),
        }
    }
    compressed.ok_or(INVALID)
}

fn validate_stream(input: &[u8], expected: u64) -> Result<()> {
    let mut inflater = Decompress::new(true);
    let mut buffer = [0; 8192];
    loop {
        let before = (inflater.total_in(), inflater.total_out());
        let offset = usize::try_from(before.0).map_err(|_| INVALID)?;
        let status = inflater
            .decompress(&input[offset..], &mut buffer, FlushDecompress::None)
            .map_err(|_| INVALID)?;
        let after = (inflater.total_in(), inflater.total_out());
        if status == Status::StreamEnd {
            return if after == (input.len() as u64, expected) {
                Ok(())
            } else {
                Err(INVALID)
            };
        }
        if after == before || after.1 > expected {
            return Err(INVALID);
        }
    }
}
