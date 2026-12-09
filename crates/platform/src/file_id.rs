//! A file's volume serial and file id, for tagging a path that was renamed outside Tetra.
//!
//! Windows fills these in `windows::file_id`. Other systems return an empty identity
//! and [`IdHit::Unreachable`], so a repair pass never marks a file lost just because this
//! process isn't on Windows.

use std::path::Path;

/// What [`read`] could see of one file. `vol` and `fid` stay empty when the volume has no file
/// id (network, FAT, or the open failed).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileIdentity {
    /// 64-bit volume serial, 16 hex digits.
    pub vol: Option<String>,
    /// 128-bit file id, 32 hex digits.
    pub fid: Option<String>,
    /// Size in bytes, when the file could be read.
    pub size: Option<u64>,
    /// Last write time, as the system reports it.
    pub mtime: Option<u64>,
    /// Whether the path is a directory.
    pub dir: bool,
}

/// Where a stored file id is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdHit {
    /// Opened by id. The path is the current DOS path.
    Found(String),
    /// The id is not on this volume.
    Gone,
    /// The volume could not be asked (offline, or this isn't Windows).
    Unreachable,
}

/// `fid` as 32 hex digits into 16 bytes.
pub fn parse_fid(hex: &str) -> Option<[u8; 16]> {
    let hex = hex.trim();
    if hex.len() != 32 {
        return None;
    }
    let mut out = [0u8; 16];
    for (index, byte) in out.iter_mut().enumerate() {
        let digits = hex.get(index * 2..index * 2 + 2)?;
        *byte = u8::from_str_radix(digits, 16).ok()?;
    }
    Some(out)
}

/// Open `path` and read its identity. A missing file comes back empty, not as an error.
pub fn read(path: &Path) -> FileIdentity {
    #[cfg(windows)]
    {
        crate::windows::file_id::read(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        FileIdentity::default()
    }
}

/// Open `root` (a drive root such as `C:\`) and look up `fid_hex`.
pub fn lookup(root: &str, fid_hex: &str) -> IdHit {
    #[cfg(windows)]
    {
        crate::windows::file_id::lookup(root, fid_hex)
    }
    #[cfg(not(windows))]
    {
        let _ = (root, fid_hex);
        IdHit::Unreachable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fid_hex_round_trips() {
        let bytes = [
            0x0au8, 0x1b, 0x2c, 0x3d, 0x4e, 0x5f, 0x60, 0x71, 0, 0, 0, 0, 0, 0, 0, 0xff,
        ];
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        let mut hex = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            hex.push(char::from(HEX[usize::from(b >> 4)]));
            hex.push(char::from(HEX[usize::from(b & 0x0F)]));
        }
        assert_eq!(parse_fid(&hex), Some(bytes));
        assert_eq!(parse_fid("abc"), None);
        assert_eq!(parse_fid(&hex.to_lowercase()), Some(bytes));
    }
}
