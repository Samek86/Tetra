//! PDF pages for the preview pane and Quick Look, rendered by Windows itself (`Windows.Data.Pdf`,
//! built into Windows 10 and 11). No third-party PDF library: the page is rendered to PNG in an
//! in-memory stream and decoded with the `image` crate. Background threads only.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};

use arke_core::thumbs::Thumbnail;
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::StorageFile;
use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::HSTRING;

use crate::types::PdfRender;

use crate::error::PlatformError;

/// Largest side rendered, whatever the caller asks for (a 4K Quick Look at 200 % stays sane).
const MAX_SIDE: u32 = 4096;

/// Pixel size that fits a `page_w` × `page_h` page (any unit) inside `max`, keeping its aspect
/// ratio. Never 0, never past [`MAX_SIDE`].
pub(crate) fn fit_page(page_w: f32, page_h: f32, max: (u32, u32)) -> (u32, u32) {
    let (mw, mh) = (
        max.0.clamp(1, MAX_SIDE) as f32,
        max.1.clamp(1, MAX_SIDE) as f32,
    );
    let (pw, ph) = (page_w.max(1.), page_h.max(1.));
    let scale = (mw / pw).min(mh / ph);
    let side = |v: f32| ((v * scale).round() as u32).clamp(1, MAX_SIDE);
    (side(pw), side(ph))
}

/// One render for the renderer thread, and where its answer goes.
struct Job {
    path: PathBuf,
    page: u32,
    max: (u32, u32),
    reply: Sender<Result<PdfRender, PlatformError>>,
}

/// The renderer thread's inbox, once it runs. It lives for the process: its WinRT
/// apartment and the PDF runtime loaded into it are never torn down between renders.
static RENDERER: parking_lot::Mutex<Option<Sender<Job>>> = parking_lot::Mutex::new(None);

/// Renders one page. Opens the file through the Storage API, so it must be local content (the
/// caller skips cloud placeholders).
///
/// On the renderer thread, never the caller's: the WinRT calls need a multithreaded
/// apartment, and a caller already in a single-threaded one (the UI thread, a test thread
/// that touched OLE) faults inside the runtime instead of failing cleanly. One thread for
/// the process, with a stack of its own: a fresh thread per page initialised and
/// uninitialised the apartment every time, unloading the PDF runtime between renders,
/// and that faulted too. Renders queue on it; a page is a moment's work.
pub fn render_page(path: &Path, page: u32, max: (u32, u32)) -> Result<PdfRender, PlatformError> {
    // Once more if the thread died between renders (its inbox is gone): a fresh one.
    for _ in 0..2 {
        let (reply, answer) = std::sync::mpsc::channel();
        let job = Job {
            path: path.to_path_buf(),
            page,
            max,
            reply,
        };
        match renderer()?.send(job) {
            Ok(()) => {
                return answer.recv().unwrap_or_else(|_| {
                    *RENDERER.lock() = None;
                    Err(PlatformError::Io(std::io::Error::other(
                        "the PDF renderer stopped",
                    )))
                });
            }
            Err(_) => *RENDERER.lock() = None,
        }
    }
    Err(PlatformError::Io(std::io::Error::other(
        "the PDF renderer stopped",
    )))
}

/// The renderer thread's inbox, starting the thread when it isn't running.
fn renderer() -> Result<Sender<Job>, PlatformError> {
    let mut slot = RENDERER.lock();
    if let Some(inbox) = &*slot {
        return Ok(inbox.clone());
    }
    let (inbox, jobs): (Sender<Job>, Receiver<Job>) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("pdf-render".into())
        .stack_size(8 << 20)
        .spawn(move || {
            // SAFETY: this thread's own WinRT init, kept for the thread's life: it never
            // uninitialises, so the apartment outlives every render it serves.
            let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
            while let Ok(job) = jobs.recv() {
                let _ = job.reply.send(render(&job.path, job.page, job.max));
            }
        })
        .map_err(PlatformError::Io)?;
    *slot = Some(inbox.clone());
    Ok(inbox)
}

fn render(path: &Path, page: u32, max: (u32, u32)) -> Result<PdfRender, PlatformError> {
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.join()?;
    let document = PdfDocument::LoadFromFileAsync(&file)?.join()?;
    let pages = document.PageCount()?;
    if pages == 0 {
        return Err(PlatformError::Unsupported);
    }
    let pdf_page = document.GetPage(page.min(pages - 1))?;
    // Size in device-independent pixels, already rotated
    let size = pdf_page.Size()?;
    let (width, height) = fit_page(size.Width, size.Height, max);
    let options = PdfPageRenderOptions::new()?;
    options.SetDestinationWidth(width)?;
    options.SetDestinationHeight(height)?;
    let stream = InMemoryRandomAccessStream::new()?;
    pdf_page
        .RenderWithOptionsToStreamAsync(&stream, &options)?
        .join()?;
    let _ = pdf_page.Close();
    let len = u32::try_from(stream.Size()?).map_err(|_too_big| PlatformError::Unsupported)?;
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    let loaded = reader.LoadAsync(len)?.join()?;
    let mut png = vec![0; loaded as usize];
    reader.ReadBytes(&mut png)?;
    let decoded = arke_core::thumbs::load_image(&png, image::ImageFormat::Png)
        .map_err(|e| PlatformError::Io(std::io::Error::other(e)))?
        .into_rgba8();
    Ok(PdfRender {
        pages,
        image: Thumbnail {
            width: decoded.width(),
            height: decoded.height(),
            rgba: decoded.into_raw(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_fit_the_box() {
        // A4 portrait into a wide box: height-bound.
        assert_eq!(fit_page(595., 842., (1000, 500)), (353, 500));
        // Landscape into a tall box: width-bound.
        assert_eq!(fit_page(842., 595., (400, 1000)), (400, 283));
        // Degenerate input still gives a drawable size, capped at the max side.
        assert_eq!(fit_page(0., 0., (0, 0)), (1, 1));
        assert_eq!(fit_page(10., 20., (100_000, 100_000)), (2048, MAX_SIDE));
    }

    /// A minimal two-page PDF with a correct cross-reference table.
    fn tiny_pdf() -> Vec<u8> {
        // Each page has a (blank) content stream, as a real document's pages do.
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Contents 5 0 R >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 200] /Contents 6 0 R >>",
            "<< /Length 0 >>\nstream\n\nendstream",
            "<< /Length 0 >>\nstream\n\nendstream",
        ];
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::new();
        for (ix, body) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{body}\nendobj\n", ix + 1).as_bytes());
        }
        let xref = out.len();
        out.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
        );
        for offset in offsets {
            out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
                objects.len() + 1
            )
            .as_bytes(),
        );
        out
    }

    /// The real Windows renderer, on a file in the temp folder.
    #[test]
    fn renders_pages_with_windows() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        let path = dir.join("two pages.pdf");
        std::fs::write(&path, tiny_pdf()).unwrap();
        let first = render_page(&path, 0, (400, 400)).unwrap();
        assert_eq!(first.pages, 2);
        assert_eq!((first.image.width, first.image.height), (400, 200));
        assert_eq!(first.image.rgba.len(), 400 * 200 * 4);
        // Blank page: white
        assert_eq!(&first.image.rgba[..4], &[255, 255, 255, 255]);
        let second = render_page(&path, 1, (400, 400)).unwrap();
        assert_eq!((second.image.width, second.image.height), (200, 400));
        // Past the end: the last page
        let past = render_page(&path, 9, (400, 400)).unwrap();
        assert_eq!((past.image.width, past.image.height), (200, 400));
        // Not a PDF: an error, not a panic
        std::fs::write(dir.join("bad.pdf"), b"not a pdf").unwrap();
        assert!(render_page(&dir.join("bad.pdf"), 0, (100, 100)).is_err());
    }
}
