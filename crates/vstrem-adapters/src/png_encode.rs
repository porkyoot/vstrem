//! Minimal zero-dependency RFC 2083 RGBA PNG encoder for headless visual inspection snapshots.

const PNG_SIG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
const MAX_STORED_BLOCK: usize = 65_535;
const ADLER_MOD: u32 = 65_521;

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(bytes: &[u8]) -> u32 {
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &byte in bytes {
        s1 = (s1 + u32::from(byte)) % ADLER_MOD;
        s2 = (s2 + s1) % ADLER_MOD;
    }
    (s2 << 16) | s1
}

fn push_chunk(out: &mut Vec<u8>, chunk_type: [u8; 4], data: &[u8]) -> Result<(), String> {
    let len = u32::try_from(data.len()).map_err(|_| "PNG chunk exceeds u32".to_owned())?;
    out.extend_from_slice(&len.to_be_bytes());
    let start = out.len();
    out.extend_from_slice(&chunk_type);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
    Ok(())
}

fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + (raw.len() / MAX_STORED_BLOCK + 1) * 5 + 6);
    out.extend_from_slice(&[0x78, 0x01]);
    let mut offset = 0;
    while offset < raw.len() {
        let end = (offset + MAX_STORED_BLOCK).min(raw.len());
        let is_final = u8::from(end == raw.len());
        let block = &raw[offset..end];
        let len = u16::try_from(block.len()).unwrap_or(u16::MAX);
        out.push(is_final);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(block);
        offset = end;
    }
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

/// Encodes tightly packed 8-bit `RGBA` pixel bytes into a valid PNG byte stream.
///
/// # Errors
///
/// Returns an error string if dimensions are zero or `rgba.len() != width * height * 4`.
pub fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("PNG dimensions must be strictly positive".to_owned());
    }
    let row_bytes = usize::try_from(width)
        .ok()
        .and_then(|w| w.checked_mul(4))
        .ok_or_else(|| "PNG row size overflow".to_owned())?;
    let expected = usize::try_from(height)
        .ok()
        .and_then(|h| h.checked_mul(row_bytes))
        .ok_or_else(|| "PNG buffer size overflow".to_owned())?;
    if rgba.len() != expected {
        return Err(format!(
            "PNG buffer length mismatch: expected {expected}, got {}",
            rgba.len()
        ));
    }

    let mut raw = Vec::with_capacity(expected + usize::try_from(height).unwrap_or(0));
    for row in rgba.chunks_exact(row_bytes) {
        raw.push(0);
        raw.extend_from_slice(row);
    }

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);

    let mut png = Vec::with_capacity(raw.len() + 128);
    png.extend_from_slice(&PNG_SIG);
    push_chunk(&mut png, *b"IHDR", &ihdr)?;
    let compressed = zlib_stored(&raw);
    push_chunk(&mut png, *b"IDAT", &compressed)?;
    push_chunk(&mut png, *b"IEND", &[])?;
    Ok(png)
}

#[cfg(test)]
mod tests {
    use super::encode_rgba_png;

    #[test]
    fn encodes_valid_rgba_png_and_rejects_bad_inputs() -> Result<(), String> {
        assert!(encode_rgba_png(0, 4, &[]).is_err());
        assert!(encode_rgba_png(2, 2, &[0; 4]).is_err());

        let pixels = [
            0, 43, 54, 255, 42, 161, 152, 255, 133, 153, 0, 255, 211, 54, 130, 255,
        ];
        let bytes = encode_rgba_png(2, 2, &pixels)?;
        assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&bytes[12..16], b"IHDR");
        assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
        Ok(())
    }
}
