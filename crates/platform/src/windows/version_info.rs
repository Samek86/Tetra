//! What a program file says about itself: its version resource (the strings Windows'
//! Properties "Details" tab shows) and the architecture in its PE header. Read directly
//! with `GetFileVersionInfoW`/`VerQueryValueW`, never through a shell property handler, so
//! no third-party code is loaded and the file is never run. The strings are untrusted
//! input: control characters are dropped and each is capped in length.

use std::io::Read as _;
use std::path::Path;

use arke_core::wide;
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::core::PCWSTR;

use crate::types::VersionInfo;

/// A version resource bigger than this is not one a program honestly carries.
const MAX_RESOURCE: u32 = 8 * 1024 * 1024;
/// Longest string kept from the resource.
const MAX_TEXT: usize = 256;

/// The version information of the program file at `path`; `None` when it has none (or
/// cannot be read). A file whose content is not on this PC — a cloud placeholder, a share,
/// or a local link leading to either — is left alone: selecting it must not fetch it, so
/// that is judged by where the path really leads, not by how it is written.
pub fn version_info(path: &Path) -> Option<VersionInfo> {
    if arke_core::fs::reading_fetches(path) {
        return None;
    }
    let architecture = architecture(path);
    let strings = resource_strings(path);
    let mut info = VersionInfo {
        architecture,
        ..VersionInfo::default()
    };
    if let Some(ResourceStrings {
        language: block,
        fixed,
        get,
    }) = strings
    {
        info.description = get("FileDescription");
        info.product = get("ProductName");
        info.file_version = get("FileVersion").or_else(|| fixed.clone().map(|f| f.0));
        info.product_version = get("ProductVersion").or_else(|| fixed.map(|f| f.1));
        info.company = get("CompanyName");
        info.original_name = get("OriginalFilename");
        info.copyright = get("LegalCopyright");
        info.comments = get("Comments");
        info.language = language_name(block);
    }
    (!info.is_empty()).then_some(info)
}

/// One string from the resource, cleaned: trimmed, control and format characters
/// dropped (a bidi override in a description must not reorder what is shown), capped.
fn clean(text: &str) -> Option<String> {
    let text: String = text
        .trim_end_matches('\0')
        .chars()
        .filter(|c| !c.is_control() && !is_format(*c))
        .take(MAX_TEXT)
        .collect();
    let text = text.trim().to_owned();
    (!text.is_empty()).then_some(text)
}

/// Unicode format characters (category Cf, the ones that can hide or reorder text):
/// the bidi controls and zero-width characters, the tag characters that spell invisible
/// text of their own, and the rest of the category.
fn is_format(c: char) -> bool {
    matches!(c,
        '\u{00AD}' | '\u{0600}'..='\u{0605}' | '\u{061C}' | '\u{06DD}' | '\u{070F}'
        | '\u{0890}'..='\u{0891}' | '\u{08E2}' | '\u{180E}' | '\u{200B}'..='\u{200F}'
        | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}'
        | '\u{2066}'..='\u{206F}' | '\u{FEFF}' | '\u{FFF9}'..='\u{FFFB}'
        | '\u{13430}'..='\u{1343F}'
        | '\u{1BCA0}'..='\u{1BCA3}' | '\u{1D173}'..='\u{1D17A}'
        | '\u{E0001}' | '\u{E0020}'..='\u{E007F}')
}

/// `path` as a verbatim (`\\?\`) path, so a program deeper than MAX_PATH still
/// reads; a path already verbatim, or not absolute, is left as it is.
fn verbatim(path: &Path) -> std::path::PathBuf {
    let text = path.to_string_lossy();
    if text.starts_with(r"\\?\") {
        return path.to_path_buf();
    }
    if let Some(rest) = text.strip_prefix(r"\\") {
        return std::path::PathBuf::from(format!(r"\\?\UNC\{rest}"));
    }
    let bytes = text.as_bytes();
    if bytes.len() >= 3 && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/') {
        return std::path::PathBuf::from(format!(r"\\?\{}", text.replace('/', "\\")));
    }
    path.to_path_buf()
}

/// A version resource read out: the language it declares first, the fixed
/// file/product versions, and a getter by string name.
struct ResourceStrings {
    language: u16,
    fixed: Option<(String, String)>,
    get: StringGetter,
}

/// One string from the resource by name, cleaned.
type StringGetter = Box<dyn Fn(&str) -> Option<String>>;

/// The resource's strings, read in the first language it declares, else US English.
/// The getter borrows the resource buffer, so the strings are copied out before it goes.
fn resource_strings(path: &Path) -> Option<ResourceStrings> {
    let name: Vec<u16> = wide(verbatim(path));
    // SAFETY: name is NUL-terminated and valid for the call.
    let size = unsafe { GetFileVersionInfoSizeW(PCWSTR(name.as_ptr()), None) };
    if size == 0 || size > MAX_RESOURCE {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    // SAFETY: name is NUL-terminated; the buffer is as large as the system asked for.
    unsafe { GetFileVersionInfoW(PCWSTR(name.as_ptr()), None, size, data.as_mut_ptr().cast()) }
        .ok()?;
    // A value as UTF-16 units (copied, the buffer has no alignment guarantee); `len` counts
    // characters for strings and bytes for the translation table and the fixed info, so
    // both read `len` units at most and stop at the buffer's end.
    let query = move |key: &str| -> Option<Vec<u16>> {
        let key = wide(key);
        let mut value: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut len = 0u32;
        // SAFETY: data holds the version resource read above; key is NUL-terminated; the out
        // pointers are valid for the call.
        let found = unsafe {
            VerQueryValueW(
                data.as_ptr().cast(),
                PCWSTR(key.as_ptr()),
                &raw mut value,
                &raw mut len,
            )
        }
        .as_bool();
        if !found || value.is_null() || len == 0 {
            return None;
        }
        let start = value.cast_const().cast::<u8>();
        let base = data.as_ptr();
        // SAFETY: the value VerQueryValueW points to lives inside `data`, so both pointers
        // are in the same allocation.
        let offset = unsafe { start.offset_from(base) };
        if offset < 0 {
            return None;
        }
        let available = data.len().saturating_sub(offset.cast_unsigned());
        let units = (len as usize).min(available / 2);
        Some(
            (0..units)
                .map(|i| {
                    // SAFETY: `units` stops at the end of `data`, so both bytes are inside
                    // it, read before it's dropped.
                    unsafe { start.wrapping_add(i * 2).cast::<u16>().read_unaligned() }
                })
                .collect(),
        )
    };
    // Pairs of (language, code page), each a u16. Every declared block is tried, then
    // the common ones: files whose Translation disagrees with their StringFileInfo
    // block are common, and their strings are still there under another name.
    let pairs = query(r"\VarFileInfo\Translation").unwrap_or_default();
    let language = pairs.first().copied().unwrap_or(0x0409);
    // A crafted Translation table must not make selection spin through
    // millions of blocks; real files declare a handful of languages.
    let mut blocks: Vec<String> = pairs
        .as_chunks::<2>()
        .0
        .iter()
        .take(32)
        .map(|pair| format!("{:04X}{:04X}", pair[0], pair[1]))
        .collect();
    for common in ["040904B0", "040904E4", "000004B0"] {
        if !blocks.iter().any(|block| block == common) {
            blocks.push(common.to_owned());
        }
    }
    // VS_FIXEDFILEINFO: signature, then file version MS/LS and product version MS/LS at
    // u32 offsets 2..6 (each MS is major<<16|minor).
    let fixed = query("\\").and_then(|units| {
        let word = |ix: usize| -> Option<u32> {
            let lo = u32::from(*units.get(ix * 2)?);
            let hi = u32::from(*units.get(ix * 2 + 1)?);
            Some(lo | (hi << 16))
        };
        if word(0)? != 0xFEEF_04BD {
            return None;
        }
        let version =
            |ms: u32, ls: u32| format!("{}.{}.{}.{}", ms >> 16, ms & 0xFFFF, ls >> 16, ls & 0xFFFF);
        Some((version(word(2)?, word(3)?), version(word(4)?, word(5)?)))
    });
    let get = move |key: &str| {
        blocks.iter().find_map(|block| {
            let chars = query(&format!(r"\StringFileInfo\{block}\{key}"))?;
            clean(&String::from_utf16_lossy(&chars))
        })
    };
    Some(ResourceStrings {
        language,
        fixed,
        get: Box::new(get),
    })
}

/// The architecture from the PE header's Machine field; `None` when the file is not a PE
/// (or cannot be read). Only the first kilobytes are read.
fn architecture(path: &Path) -> Option<&'static str> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut head = [0u8; 4096];
    let read = file.read(&mut head).ok()?;
    let head = &head[..read];
    if head.get(..2)? != b"MZ" {
        return None;
    }
    let pe_at = usize::try_from(u32::from_le_bytes(head.get(0x3C..0x40)?.try_into().ok()?)).ok()?;
    if head.get(pe_at..pe_at + 4)? != b"PE\0\0" {
        return None;
    }
    let machine = u16::from_le_bytes(head.get(pe_at + 4..pe_at + 6)?.try_into().ok()?);
    Some(match machine {
        0x8664 => "x64",
        0x014C => "x86",
        0xAA64 => "ARM64",
        0x01C0 | 0x01C4 => "ARM",
        0x0200 => "IA64",
        _ => return None,
    })
}

/// A language id named as Windows' Details tab names it, for the languages Tetra speaks
/// and a few more; `None` for the rest (the row is then left out rather than guessed).
fn language_name(id: u16) -> Option<String> {
    let name = match id {
        0x0409 | 0x0809 | 0x0C09 | 0x1009 | 0x1409 | 0x1809 | 0x1C09 | 0x2009 | 0x2409 | 0x2809
        | 0x2C09 | 0x3009 | 0x3409 | 0x3809 | 0x4009 | 0x4409 | 0x4809 | 0x4C09 => "English",
        0x0411 => "Japanese",
        0x0412 => "Korean",
        0x0404 | 0x0C04 | 0x1404 => "Chinese (Traditional)",
        0x0804 | 0x1004 => "Chinese (Simplified)",
        0x0407 | 0x0807 | 0x0C07 | 0x1007 | 0x1407 => "German",
        0x040A | 0x080A | 0x0C0A | 0x100A | 0x140A | 0x180A | 0x1C0A | 0x200A | 0x240A | 0x280A
        | 0x2C0A | 0x300A | 0x340A | 0x380A | 0x3C0A | 0x400A | 0x440A | 0x480A | 0x4C0A
        | 0x500A | 0x540A => "Spanish",
        0x040C | 0x080C | 0x0C0C | 0x100C | 0x140C | 0x180C => "French",
        0x0416 | 0x0816 => "Portuguese",
        0x0419 => "Russian",
        0x041E => "Thai",
        // 0x0000 (none) and 0x007F (invariant) name no language either.
        _ => return None,
    };
    // The commonest spelling carries its place, as the Details tab has it.
    Some(match id {
        0x0409 => "English (United States)".to_owned(),
        0x0809 => "English (United Kingdom)".to_owned(),
        _ => name.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_are_cleaned_and_capped() {
        assert_eq!(clean("  Tetra\0\0"), Some("Tetra".to_owned()));
        assert_eq!(clean("a\u{7}b\nc"), Some("abc".to_owned()));
        assert_eq!(clean("a\u{202E}b\u{200B}c"), Some("abc".to_owned()));
        // Tag characters and the rest of the format category hide text just as well.
        assert_eq!(
            clean("1\u{E0032}\u{2067}.\u{FFF9}0\u{0600}"),
            Some("1.0".to_owned())
        );
        assert_eq!(clean("   "), None);
        assert_eq!(clean(&"x".repeat(300)).map(|s| s.len()), Some(MAX_TEXT));
    }

    #[test]
    fn languages_are_named_or_left_out() {
        assert_eq!(
            language_name(0x0409).as_deref(),
            Some("English (United States)")
        );
        assert_eq!(language_name(0x0411).as_deref(), Some("Japanese"));
        assert_eq!(language_name(0x9999), None);
    }

    /// This test program itself is a PE with a version resource only if it was given one;
    /// either way the read answers without running anything.
    #[test]
    fn reading_this_program_answers() {
        let exe = std::env::current_exe().expect("the test program");
        if let Some(info) = version_info(&exe) {
            assert!(info.architecture.is_some(), "{info:?}");
        }
    }
}
