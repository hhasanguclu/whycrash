//! Reads the header of Windows kernel crash dumps (minidumps and MEMORY.DMP).
//! The header holds the stop code and its four parameters.

/// `(stop code, parameters)` from the first bytes of a kernel dump file.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_header(b: &[u8]) -> Option<(u32, [u64; 4])> {
    let u32_at = |o: usize| b.get(o..o + 4).map(|s| u32::from_le_bytes(s.try_into().unwrap()));
    let u64_at = |o: usize| b.get(o..o + 8).map(|s| u64::from_le_bytes(s.try_into().unwrap()));
    if b.len() < 0x60 || &b[0..4] != b"PAGE" {
        return None;
    }
    match &b[4..8] {
        b"DU64" => {
            let code = u32_at(0x38)?;
            Some((code, [u64_at(0x40)?, u64_at(0x48)?, u64_at(0x50)?, u64_at(0x58)?]))
        }
        b"DUMP" => {
            let code = u32_at(0x28)?;
            let p = |o| u32_at(o).map(u64::from);
            Some((code, [p(0x2C)?, p(0x30)?, p(0x34)?, p(0x38)?]))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_64_bit_header() {
        let mut b = vec![0u8; 0x100];
        b[0..8].copy_from_slice(b"PAGEDU64");
        b[0x38..0x3C].copy_from_slice(&0x116u32.to_le_bytes());
        b[0x40..0x48].copy_from_slice(&0xffffa50b2c2e4010u64.to_le_bytes());
        b[0x58..0x60].copy_from_slice(&0xdu64.to_le_bytes());
        let (c, p) = parse_header(&b).unwrap();
        assert_eq!(c, 0x116);
        assert_eq!(p, [0xffffa50b2c2e4010, 0, 0, 0xd]);
    }

    #[test]
    fn reads_32_bit_header_and_rejects_others() {
        let mut b = vec![0u8; 0x100];
        b[0..8].copy_from_slice(b"PAGEDUMP");
        b[0x28..0x2C].copy_from_slice(&0xD1u32.to_le_bytes());
        b[0x2C..0x30].copy_from_slice(&0x28u32.to_le_bytes());
        assert_eq!(parse_header(&b), Some((0xD1, [0x28, 0, 0, 0])));
        assert_eq!(parse_header(b"MDMP...."), None);
        let mut m = vec![0u8; 0x100];
        m[0..4].copy_from_slice(b"MDMP");
        assert_eq!(parse_header(&m), None);
    }
}
