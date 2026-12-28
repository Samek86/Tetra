//! PDF pages for the preview pane, Quick Look and thumbnails.
//!
//! The shared hayro renderer (`crate::pdf`) draws the page and reads its characters. When it
//! cannot, and poppler's command line tools are installed (`pdfinfo` and `pdftoppm`, in
//! poppler-utils), those draw the page instead, each in a process of its own, ended past a time
//! limit. A file hayro cannot read and poppler is not installed for has no page.
//!
//! Thumbnails prefer the desktop's thumbnailer (`thumbnailer.rs`, shared with the file manager
//! through the thumbnail cache). With none installed for PDFs, the first page is rendered here.

use std::path::Path;
use std::process::Command;

use arke_core::thumbs::Thumbnail;

use super::thumbnailer::{self, Outcome, Ran, Scratch, TIMEOUT};
use crate::error::PlatformError;
use crate::types::PdfRender;

pub(crate) use crate::pdf::{MAX_SIDE, fit_page};

/// What `pdfinfo` tells of a document and of one of its pages.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Info {
    /// Pages in the document.
    pages: u32,
    /// The page's size in points as it is shown: turned when the page is.
    size: Option<(f32, f32)>,
}

/// `pdfinfo`'s output read: `Pages:`, then `Page size:` and `Page rot:`, or with a page range
/// `Page    3 size:` and `Page    3 rot:` (the first page's only).
fn parse_info(text: &str) -> Info {
    let mut info = Info::default();
    let mut turned = 0_i32;
    let mut sized = false;
    let mut rotated = false;
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        if key == "Pages" {
            info.pages = value.parse().unwrap_or(0);
        } else if key.starts_with("Page ") && key.ends_with(" size") && !sized {
            sized = true;
            // `595 x 842 pts (A4)`
            let mut words = value.split_whitespace();
            let width = words.next().and_then(|w| w.parse::<f32>().ok());
            let height = words.nth(1).and_then(|h| h.parse::<f32>().ok());
            if let (Some(width), Some(height)) = (width, height) {
                info.size = Some((width, height));
            }
        } else if key.starts_with("Page ") && key.ends_with(" rot") && !rotated {
            rotated = true;
            turned = value.parse().unwrap_or(0);
        }
    }
    if turned.rem_euclid(180) == 90 {
        info.size = info.size.map(|(w, h)| (h, w));
    }
    info
}

/// What `pdfinfo` tells of the document at `path` and of its page `page` (0-based; the first
/// without one). `None` when it can't read it (damaged, protected by a password, a page past
/// the end) or isn't installed.
fn read_info(path: &Path, page: Option<u32>) -> Option<Info> {
    let mut command = Command::new("pdfinfo");
    if let Some(page) = page {
        let n = page.saturating_add(1).to_string();
        command.args(["-f", n.as_str(), "-l", n.as_str()]);
    }
    // Numbers as C writes them, whatever the user's locale.
    command.arg(path).env("LC_ALL", "C");
    match thumbnailer::run(command, TIMEOUT, true) {
        Ran::Exited {
            success: true,
            stdout,
        } => Some(parse_info(&String::from_utf8_lossy(&stdout))),
        _ => None,
    }
}

fn unreadable() -> PlatformError {
    std::io::Error::new(std::io::ErrorKind::InvalidData, "the PDF can't be read").into()
}

/// Whether poppler's tools are installed.
pub fn can_render() -> bool {
    super::apps::find_program("pdftoppm").is_some()
        && super::apps::find_program("pdfinfo").is_some()
}

/// Renders page `page` (0-based; past the end, the last) of the PDF at `path` to fit within `max`
/// device pixels. Hayro draws it. When that fails and poppler's tools are installed, `pdftoppm`
/// draws it instead ([`PlatformError`] from hayro when they are not, or the path is not absolute).
/// Background threads only.
pub fn render_page(path: &Path, page: u32, max: (u32, u32)) -> Result<PdfRender, PlatformError> {
    match crate::pdf::render_file(path, page, max) {
        Ok(rendered) => Ok(rendered),
        Err(err) => {
            log::debug!("hayro could not render {}: {err}", path.display());
            if path.is_absolute() && can_render() {
                render_with_poppler(path, page, max)
            } else {
                Err(err)
            }
        }
    }
}

/// Renders one page at `dpi` (up to 600) for Convert's PDF to pictures, hayro first and
/// poppler's tools when hayro cannot read the file. Background threads only.
pub fn render_export_page(path: &Path, page: u32, dpi: u32) -> Result<PdfRender, PlatformError> {
    match crate::pdf::render_export_file(path, page, dpi) {
        Ok(rendered) => Ok(rendered),
        Err(err) => {
            log::debug!("hayro could not export {}: {err}", path.display());
            if path.is_absolute() && can_render() {
                render_export_with_poppler(path, page, dpi)
            } else {
                Err(err)
            }
        }
    }
}

/// Poppler's `pdftoppm` at `dpi`, for an export hayro could not draw.
fn render_export_with_poppler(
    path: &Path,
    page: u32,
    dpi: u32,
) -> Result<PdfRender, PlatformError> {
    if !path.is_absolute() || !can_render() {
        return Err(PlatformError::Unsupported);
    }
    let info = read_info(path, Some(page))
        .or_else(|| read_info(path, None))
        .ok_or_else(unreadable)?;
    // A count past the bound is not believed (see `sane_page_count`).
    if crate::pdf::sane_page_count(info.pages).is_none() {
        return Err(unreadable());
    }
    // Refuse a page past the export caps before poppler draws hundreds of megabytes.
    if let Some((width, height)) = info.size
        && crate::pdf::export_size(width, height, dpi).is_none()
    {
        return Err(unreadable());
    }
    let page = page.min(info.pages - 1);
    let scratch = Scratch::new()?;
    let root = scratch.path().join("page");
    let n = page.saturating_add(1).to_string();
    let mut command = Command::new("pdftoppm");
    command.args([
        "-png",
        "-singlefile",
        "-cropbox",
        "-r",
        &dpi.clamp(1, 600).to_string(),
        "-f",
        n.as_str(),
        "-l",
        n.as_str(),
    ]);
    command.arg(path).arg(&root);
    match thumbnailer::run(command, TIMEOUT, false) {
        Ran::Exited { success: true, .. } => {}
        Ran::NotStarted(err) => return Err(err.into()),
        Ran::Exited { .. } | Ran::TimedOut => return Err(unreadable()),
    }
    let png = std::fs::read(root.with_extension("png"))?;
    let decoded = arke_core::thumbs::load_image(&png, image::ImageFormat::Png)
        .map_err(|e| PlatformError::Io(std::io::Error::other(e)))?
        .into_rgba8();
    Ok(PdfRender {
        pages: info.pages,
        image: Thumbnail {
            width: decoded.width(),
            height: decoded.height(),
            rgba: decoded.into_raw(),
        },
        text: std::sync::Arc::from([]),
    })
}

/// Poppler's `pdftoppm`, used when hayro cannot read the file. `path` is absolute and the tools
/// are installed. Waits up to `TIMEOUT` (8 s) for each tool.
fn render_with_poppler(
    path: &Path,
    page: u32,
    max: (u32, u32),
) -> Result<PdfRender, PlatformError> {
    if !path.is_absolute() || !can_render() {
        return Err(PlatformError::Unsupported);
    }
    // A page past the end makes `pdfinfo` fail: then the whole document is read, with the first
    // page's size.
    let asked = read_info(path, Some(page));
    let of_page = asked.is_some();
    let mut info = asked
        .or_else(|| read_info(path, None))
        .ok_or_else(unreadable)?;
    // A count past the bound is not believed (see `sane_page_count`).
    if crate::pdf::sane_page_count(info.pages).is_none() {
        return Err(unreadable());
    }
    let page = page.min(info.pages - 1);
    if !of_page
        && page > 0
        && let Some(last) = read_info(path, Some(page))
    {
        info.size = last.size;
    }
    let scratch = Scratch::new()?;
    let root = scratch.path().join("page");
    let n = page.saturating_add(1).to_string();
    let mut command = Command::new("pdftoppm");
    // The crop box, the part of the page that is shown, which `pdfinfo` gives the size of.
    command.args([
        "-png",
        "-singlefile",
        "-cropbox",
        "-f",
        n.as_str(),
        "-l",
        n.as_str(),
    ]);
    match info.size {
        Some((width, height)) => {
            let (x, y) = fit_page(width, height, max);
            command
                .arg("-scale-to-x")
                .arg(x.to_string())
                .arg("-scale-to-y")
                .arg(y.to_string());
        }
        // The square the box holds.
        None => {
            command
                .arg("-scale-to")
                .arg(max.0.min(max.1).clamp(1, MAX_SIDE).to_string());
        }
    }
    command.arg(path).arg(&root);
    match thumbnailer::run(command, TIMEOUT, false) {
        Ran::Exited { success: true, .. } => {}
        Ran::NotStarted(err) => return Err(err.into()),
        Ran::Exited { .. } | Ran::TimedOut => return Err(unreadable()),
    }
    let png = std::fs::read(root.with_extension("png"))?;
    let decoded = arke_core::thumbs::load_image(&png, image::ImageFormat::Png)
        .map_err(|e| PlatformError::Io(std::io::Error::other(e)))?
        .into_rgba8();
    Ok(PdfRender {
        pages: info.pages,
        image: Thumbnail {
            width: decoded.width(),
            height: decoded.height(),
            rgba: decoded.into_raw(),
        },
        text: std::sync::Arc::from([]),
    })
}

/// The thumbnail of the PDF at `path`, fitted within `max_side`: the desktop's thumbnailer's for
/// PDFs (Evince's, Papers'...), from the shared cache or made and kept there; with none
/// installed, its first page from [`render_page`] (hayro, then poppler's tools). `None` when
/// neither makes one (an encrypted or damaged file). Background threads only.
pub fn thumbnail(path: &Path, max_side: u32) -> Option<Thumbnail> {
    match thumbnailer::thumbnail(path, max_side) {
        Outcome::Picture(picture) => Some(picture),
        Outcome::Nothing => None,
        Outcome::NoThumbnailer => render_page(path, 0, (max_side, max_side))
            .ok()
            .map(|r| r.image),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_fit_the_box() {
        assert_eq!(fit_page(595., 842., (1000, 500)), (353, 500));
        assert_eq!(fit_page(842., 595., (400, 1000)), (400, 283));
        assert_eq!(fit_page(0., 0., (0, 0)), (1, 1));
        assert_eq!(fit_page(10., 20., (100_000, 100_000)), (2048, MAX_SIDE));
    }

    #[test]
    fn pdfinfo_gives_the_count_and_the_page_size() {
        let one = "Title:           Manual: Page one\nPages:           93\nEncrypted:       no\n\
                   Page size:       595 x 842 pts (A4)\nPage rot:        0\nFile size:  1 bytes\n";
        assert_eq!(
            parse_info(one),
            Info {
                pages: 93,
                size: Some((595., 842.)),
            }
        );
        // With a page range; a page turned a quarter shows the other way round.
        let ranged = "Pages:           12\nPage    3 size:  612 x 792 pts (letter)\n\
                      Page    3 rot:   270\n";
        assert_eq!(
            parse_info(ranged),
            Info {
                pages: 12,
                size: Some((792., 612.)),
            }
        );
        assert_eq!(parse_info("garbage"), Info::default());
    }
}
