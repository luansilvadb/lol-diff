//! The hashed names of the game's files: where a name was left out, its 32-bit FNV-1a hash stands
//! for it as "{1a2b3c4d}".

pub fn hashed(name: &str) -> String {
    let hash = name.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte.to_ascii_lowercase())).wrapping_mul(0x0100_0193)
    });
    format!("{{{hash:08x}}}")
}

/// Whether `key`, as the files write it, names `name`: itself in any case, or its hash.
pub fn names(key: &str, name: &str) -> bool {
    key.eq_ignore_ascii_case(name) || (key.starts_with('{') && key.eq_ignore_ascii_case(&hashed(name)))
}
