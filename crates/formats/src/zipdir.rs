//! A zip's central directory, sized from its end-of-central-directory record before the
//! `zip` crate parses the directory whole. A crafted file can carry millions of entries (or
//! a few entries with 64 KB names) in a directory far larger than anything a preview needs;
//! opening a folder shouldn't allocate for all of it just to find the one part it reads.

use std::io::{self, Read, Seek, SeekFrom};

/// End of central directory record signature (`PK\x05\x06`).
const EOCD: [u8; 4] = [0x50, 0x4B, 0x05, 0x06];
/// Zip64 end of central directory locator signature (`PK\x06\x07`).
const ZIP64_LOCATOR: [u8; 4] = [0x50, 0x4B, 0x06, 0x07];
/// Zip64 end of central directory record signature (`PK\x06\x06`).
const ZIP64_EOCD: [u8; 4] = [0x50, 0x4B, 0x06, 0x06];
/// Fixed size of the end of central directory record; a comment of up to 64 KB follows it.
const EOCD_LEN: u64 = 22;
/// Fixed size of the zip64 locator, which sits right before the end record.
const ZIP64_LOCATOR_LEN: u64 = 20;
/// Fixed size of the zip64 end record (without its extensible data sector).
const ZIP64_EOCD_LEN: u64 = 56;

/// Whether the zip in `reader` declares at most `max_entries` entries in a central directory
/// of at most `max_bytes`. `false` also when no end record can be found (not a zip, or a
/// multi-disk one): the caller refuses the file either way. The reader is left wherever the
/// check ended; seek before handing it on.
pub fn directory_within<R: Read + Seek>(
    reader: &mut R,
    max_entries: u64,
    max_bytes: u64,
) -> io::Result<bool> {
    let len = reader.seek(SeekFrom::End(0))?;
    if len < EOCD_LEN {
        return Ok(false);
    }
    // The end record is in the last 22 bytes plus a comment of up to 64 KB.
    let tail_len = len.min(EOCD_LEN + u64::from(u16::MAX));
    reader.seek(SeekFrom::Start(len - tail_len))?;
    let mut tail = vec![0_u8; usize::try_from(tail_len).unwrap_or(usize::MAX)];
    reader.read_exact(&mut tail)?;
    // The last signature whose comment length lands exactly on the end of the file, so a
    // signature inside the comment (or a part's data) doesn't pass for the record.
    let Some(at) = (0..=tail.len() - EOCD_LEN as usize).rev().find(|&at| {
        tail[at..at + 4] == EOCD
            && at + EOCD_LEN as usize + usize::from(u16_at(&tail, at + 20)) == tail.len()
    }) else {
        return Ok(false);
    };
    let eocd_at = len - tail_len + at as u64;
    // Multi-disk archives aren't read here.
    if u16_at(&tail, at + 4) != 0 || u16_at(&tail, at + 6) != 0 {
        return Ok(false);
    }
    let entries = u64::from(u16_at(&tail, at + 10));
    let bytes = u64::from(u32_at(&tail, at + 12));
    let (entries, bytes) = if entries == u64::from(u16::MAX) || bytes == u64::from(u32::MAX) {
        // The real counts are in the zip64 end record, pointed at by the locator before this.
        let Some(pair) = zip64_counts(reader, eocd_at)? else {
            return Ok(false);
        };
        pair
    } else {
        (entries, bytes)
    };
    Ok(entries <= max_entries && bytes <= max_bytes)
}

/// Entry count and directory size from the zip64 end record the locator before `eocd_at`
/// points at; `None` when the locator or record isn't where it should be.
fn zip64_counts<R: Read + Seek>(reader: &mut R, eocd_at: u64) -> io::Result<Option<(u64, u64)>> {
    if eocd_at < ZIP64_LOCATOR_LEN {
        return Ok(None);
    }
    let mut locator = [0_u8; ZIP64_LOCATOR_LEN as usize];
    reader.seek(SeekFrom::Start(eocd_at - ZIP64_LOCATOR_LEN))?;
    reader.read_exact(&mut locator)?;
    if locator[..4] != ZIP64_LOCATOR || u32_at(&locator, 4) != 0 {
        return Ok(None);
    }
    let record_at = u64_at(&locator, 8);
    // The record (56 bytes, plus any extensible sector) ends where the locator begins.
    if record_at
        .checked_add(ZIP64_EOCD_LEN)
        .is_none_or(|end| end > eocd_at - ZIP64_LOCATOR_LEN)
    {
        return Ok(None);
    }
    let mut record = [0_u8; ZIP64_EOCD_LEN as usize];
    reader.seek(SeekFrom::Start(record_at))?;
    if reader.read_exact(&mut record).is_err() || record[..4] != ZIP64_EOCD {
        return Ok(None);
    }
    // Entries on this disk at 24, in all at 32, directory size at 40.
    if u64_at(&record, 24) != u64_at(&record, 32) {
        return Ok(None);
    }
    Ok(Some((u64_at(&record, 32), u64_at(&record, 40))))
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    let mut word = [0_u8; 8];
    word.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(word)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// A file of `filler` bytes ending in an end record declaring `entries` entries in a
    /// directory of `bytes`, with `comment` after it.
    fn zip_tail(entries: u16, bytes: u32, comment: &[u8]) -> Cursor<Vec<u8>> {
        let mut file = vec![0_u8; 100];
        file.extend_from_slice(&EOCD);
        file.extend_from_slice(&0_u16.to_le_bytes()); // this disk
        file.extend_from_slice(&0_u16.to_le_bytes()); // directory's disk
        file.extend_from_slice(&entries.to_le_bytes());
        file.extend_from_slice(&entries.to_le_bytes());
        file.extend_from_slice(&bytes.to_le_bytes());
        file.extend_from_slice(&0_u32.to_le_bytes()); // directory offset
        file.extend_from_slice(&u16::try_from(comment.len()).unwrap().to_le_bytes());
        file.extend_from_slice(comment);
        Cursor::new(file)
    }

    #[test]
    fn a_directory_within_the_caps_passes() {
        assert!(directory_within(&mut zip_tail(3, 200, b""), 10, 1000).unwrap());
        assert!(directory_within(&mut zip_tail(10, 1000, b"hi"), 10, 1000).unwrap());
    }

    #[test]
    fn too_many_entries_or_too_big_a_directory_is_refused() {
        assert!(!directory_within(&mut zip_tail(11, 200, b""), 10, 1000).unwrap());
        assert!(!directory_within(&mut zip_tail(3, 1001, b""), 10, 1000).unwrap());
    }

    #[test]
    fn a_signature_inside_the_comment_is_not_the_record() {
        // The comment holds a second end-record signature claiming no entries; the real
        // one, declaring too many, is the one whose comment length reaches the file's end.
        let mut comment = Vec::new();
        comment.extend_from_slice(&EOCD);
        comment.extend_from_slice(&[0_u8; 18]);
        comment.extend_from_slice(b"trailing");
        assert!(!directory_within(&mut zip_tail(11, 200, &comment), 10, 1000).unwrap());
    }

    #[test]
    fn no_end_record_is_refused() {
        assert!(!directory_within(&mut Cursor::new(vec![0_u8; 100]), 10, 1000).unwrap());
        assert!(!directory_within(&mut Cursor::new(vec![0_u8; 10]), 10, 1000).unwrap());
    }

    #[test]
    fn zip64_counts_come_from_the_zip64_record() {
        let mut file = vec![0_u8; 100];
        let record_at = file.len() as u64;
        file.extend_from_slice(&ZIP64_EOCD);
        file.extend_from_slice(&44_u64.to_le_bytes()); // record size past this field
        file.extend_from_slice(&[0_u8; 12]); // versions, disks
        file.extend_from_slice(&1_000_000_u64.to_le_bytes()); // entries on this disk
        file.extend_from_slice(&1_000_000_u64.to_le_bytes()); // entries in all
        file.extend_from_slice(&46_000_000_u64.to_le_bytes()); // directory size
        file.extend_from_slice(&0_u64.to_le_bytes()); // directory offset
        file.extend_from_slice(&ZIP64_LOCATOR);
        file.extend_from_slice(&0_u32.to_le_bytes());
        file.extend_from_slice(&record_at.to_le_bytes());
        file.extend_from_slice(&1_u32.to_le_bytes());
        // The plain end record carries only the "see zip64" sentinels.
        file.extend_from_slice(&EOCD);
        file.extend_from_slice(&[0_u8; 4]);
        file.extend_from_slice(&u16::MAX.to_le_bytes());
        file.extend_from_slice(&u16::MAX.to_le_bytes());
        file.extend_from_slice(&u32::MAX.to_le_bytes());
        file.extend_from_slice(&u32::MAX.to_le_bytes());
        file.extend_from_slice(&0_u16.to_le_bytes());
        assert!(!directory_within(&mut Cursor::new(file.clone()), 50_000, 16 << 20).unwrap());
        assert!(directory_within(&mut Cursor::new(file), 2_000_000, 64 << 20).unwrap());
    }
}
