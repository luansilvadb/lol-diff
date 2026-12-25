//! The square art of the game is written with near black named as the transparent colour, which
//! opens holes in its darkest parts. The key is dropped; rune pictures are discs and need theirs.

/// The folder of the database's rune pictures.
pub(super) const RUNES: &str = "img/perk-images/";

const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// Where a PNG says whether it is gray (0) or RGB (2), the kinds that key a colour.
const COLOR_TYPE: usize = 25;

// None when there is nothing to drop, or the file is not the PNG it says it is.
fn without_key(png: &[u8]) -> Option<Vec<u8>> {
    if !png.starts_with(SIGNATURE) || !matches!(png.get(COLOR_TYPE)?, 0 | 2) {
        return None;
    }
    let (signature, mut rest) = png.split_at(SIGNATURE.len());
    let mut kept = signature.to_vec();
    let mut found = false;
    while !rest.is_empty() {
        // A chunk is its length, its name, that many bytes and a checksum.
        let length = u32::from_be_bytes(rest.get(..4)?.try_into().ok()?);
        let chunk = rest.get(..usize::try_from(length).ok()?.checked_add(12)?)?;
        if chunk.get(4..8)? == b"tRNS" {
            found = true;
        } else {
            kept.extend_from_slice(chunk);
        }
        rest = &rest[chunk.len()..];
    }
    found.then_some(kept)
}

/// The picture with no transparent colour; anything else comes back as it is.
pub(super) fn drop_color_key(bytes: Vec<u8>) -> Vec<u8> {
    without_key(&bytes).unwrap_or(bytes)
}
