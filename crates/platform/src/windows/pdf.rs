//! PDF pages for the preview pane, Quick Look and thumbnails.
//!
//! The shared hayro renderer (`crate::pdf`) draws the page and reads its characters. When it
//! cannot (a damaged file, a password, a file past its limits, a timeout), Windows itself
//! (`Windows.Data.Pdf`, built into Windows 10 and 11) draws the page instead, without character
//! positions. That fallback renders to PNG in an in-memory stream and decodes it with the `image`
//! crate. Background threads only.

use std::os::windows::ffi::OsStrExt as _;
use std::path::Path;

use arke_core::thumbs::Thumbnail;
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::Streams::{DataReader, IRandomAccessStream, InMemoryRandomAccessStream};
use windows::Win32::System::Com::{
    COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize, STGM_READ,
};
use windows::Win32::System::WinRT::CreateRandomAccessStreamOnFile;
use windows::core::PCWSTR;

use crate::error::PlatformError;
use crate::types::PdfRender;

#[cfg(test)]
use crate::pdf::MAX_SIDE;
pub(crate) use crate::pdf::fit_page;

/// Renders one page with hayro, and with Windows itself when hayro cannot read the file.
/// The caller skips cloud placeholders: reading would download them.
pub fn render_page(path: &Path, page: u32, max: (u32, u32)) -> Result<PdfRender, PlatformError> {
    match crate::pdf::render_file(path, page, max) {
        Ok(rendered) => Ok(rendered),
        Err(err) => {
            log::debug!("hayro could not render {}: {err}", path.display());
            render_with_windows(path, page, max)
        }
    }
}

/// Renders one page at `dpi` (up to 600) for Convert's PDF to pictures, hayro first and
/// Windows itself when hayro cannot read the file. Background threads only.
pub fn render_export_page(path: &Path, page: u32, dpi: u32) -> Result<PdfRender, PlatformError> {
    match crate::pdf::render_export_file(path, page, dpi) {
        Ok(rendered) => Ok(rendered),
        Err(err) => {
            log::debug!("hayro could not export {}: {err}", path.display());
            render_export_with_windows(path, page, dpi)
        }
    }
}

/// Windows itself (`Windows.Data.Pdf`), used when hayro cannot read the file.
///
/// On a thread of its own, never the caller's: the WinRT calls need a multithreaded
/// apartment, and a caller already in a single-threaded one (the UI thread, a test thread
/// that touched OLE) faults inside the runtime instead of failing cleanly. The thread
/// initialises, renders, closes every WinRT object, uninitialises and is joined, so
/// nothing of the renderer's is alive at process exit: a renderer left alive kept its
/// GPU device into DLL teardown, which faulted in the graphics driver.
pub(crate) fn render_with_windows(
    path: &Path,
    page: u32,
    max: (u32, u32),
) -> Result<PdfRender, PlatformError> {
    render_on_thread(path, page, Ask::Fit(max))
}

/// Windows itself at `dpi`, for an export hayro could not draw.
fn render_export_with_windows(
    path: &Path,
    page: u32,
    dpi: u32,
) -> Result<PdfRender, PlatformError> {
    render_on_thread(path, page, Ask::Dpi(dpi))
}

/// What size a page is drawn at: fitted in a box (preview), or at a resolution (export).
#[derive(Clone, Copy)]
enum Ask {
    Fit((u32, u32)),
    Dpi(u32),
}

fn render_on_thread(path: &Path, page: u32, ask: Ask) -> Result<PdfRender, PlatformError> {
    let path = path.to_path_buf();
    std::thread::Builder::new()
        .name("pdf-render".into())
        .stack_size(8 << 20)
        .spawn(move || {
            // SAFETY: this thread's own COM init, balanced below after `render` has
            // closed everything it created.
            unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
                .ok()
                .map_err(|_init_failed| {
                    PlatformError::Io(std::io::ErrorKind::Unsupported.into())
                })?;
            let answer = render(&path, page, ask);
            // SAFETY: balances the CoInitializeEx above; no WinRT object outlives it.
            unsafe { CoUninitialize() };
            answer
        })
        .map_err(PlatformError::Io)?
        .join()
        .unwrap_or_else(|_panicked| Err(PlatformError::Io(std::io::ErrorKind::BrokenPipe.into())))
}

fn render(path: &Path, page: u32, ask: Ask) -> Result<PdfRender, PlatformError> {
    // The file as a plain desktop stream, not a `StorageFile`: Tetra is an unpackaged
    // executable with no package identity, and the brokered Storage route refuses paths it
    // cannot attribute to the app (a temp folder's, a hidden file's) — and has faulted
    // inside the runtime on them rather than answering. `CreateRandomAccessStreamOnFile`
    // is the desktop route to the same `IRandomAccessStream` the PDF loader takes. The
    // stream is held to the end: the document reads from it as pages render.
    let wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return Err(PlatformError::Io(std::io::ErrorKind::InvalidInput.into()));
    }
    let wide: Vec<u16> = wide.into_iter().chain([0]).collect();
    // SAFETY: `wide` is the NUL-terminated path, alive for the call; the stream it returns
    // is owned by the `IRandomAccessStream` handed back.
    let input: IRandomAccessStream =
        unsafe { CreateRandomAccessStreamOnFile(PCWSTR(wide.as_ptr()), STGM_READ.0) }?;
    let document = PdfDocument::LoadFromStreamAsync(&input)?.join()?;
    // A count past the bound is not believed: it sizes vectors and page arithmetic
    // in the callers, and no real document the fallback should open is that long.
    let pages =
        crate::pdf::sane_page_count(document.PageCount()?).ok_or(PlatformError::Unsupported)?;
    let pdf_page = document.GetPage(page.min(pages - 1))?;
    // Size in device-independent pixels, already rotated
    let size = pdf_page.Size()?;
    let (width, height) = match ask {
        Ask::Fit(max) => fit_page(size.Width, size.Height, max),
        // A DIP is 1/96 inch and a point 1/72, so the page in points is 3/4 of its DIPs.
        Ask::Dpi(dpi) => crate::pdf::export_size(size.Width * 0.75, size.Height * 0.75, dpi)
            .ok_or(PlatformError::Unsupported)?,
    };
    let options = PdfPageRenderOptions::new()?;
    options.SetDestinationWidth(width)?;
    options.SetDestinationHeight(height)?;
    let stream = InMemoryRandomAccessStream::new()?;
    pdf_page
        .RenderWithOptionsToStreamAsync(&stream, &options)?
        .join()?;
    let len = u32::try_from(stream.Size()?).map_err(|_too_big| PlatformError::Unsupported)?;
    if len == 0 {
        return Err(PlatformError::Unsupported);
    }
    // The input stream is bound, not a temporary handed to the reader, and the page stays
    // open until its PNG is read: everything the render touched is closed in order below,
    // after the bytes are out, not while the reader still works on them.
    let png_in = stream.GetInputStreamAt(0)?;
    let reader = DataReader::CreateDataReader(&png_in)?;
    let loaded = reader.LoadAsync(len)?.join()?;
    if loaded != len {
        return Err(PlatformError::Unsupported);
    }
    let mut png = vec![0; loaded as usize];
    reader.ReadBytes(&mut png)?;
    let _ = reader.DetachStream();
    // Closed in order, while this thread and its apartment are still here: left to drop
    // alone, the page and streams outlived the render into process teardown.
    let _ = reader.Close();
    let _ = png_in.Close();
    let _ = stream.Close();
    let _ = pdf_page.Close();
    let _ = input.Close();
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
        text: std::sync::Arc::from([]),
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
        // Shaped like a real document's pages — resources, a font, drawn content — not a
        // bare page with an empty stream, which is a shape no writer produces.
        let content = |text: &str| {
            let body = format!("BT /F1 24 Tf 20 40 Td ({text}) Tj ET\n1 0 0 rg 10 10 50 25 re f");
            format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len())
        };
        let page = |media: &str, contents: u32| {
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox {media} \
                 /Resources << /Font << /F1 7 0 R >> >> /Contents {contents} 0 R >>"
            )
        };
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
            "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>".to_owned(),
            page("[0 0 200 100]", 5),
            page("[0 0 100 200]", 6),
            content("Tetra"),
            content("Page"),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        ];
        let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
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
        let first = render_with_windows(&path, 0, (400, 400)).unwrap();
        assert_eq!(first.pages, 2);
        assert_eq!((first.image.width, first.image.height), (400, 200));
        assert_eq!(first.image.rgba.len(), 400 * 200 * 4);
        // Blank page: white
        assert_eq!(&first.image.rgba[..4], &[255, 255, 255, 255]);
        let second = render_with_windows(&path, 1, (400, 400)).unwrap();
        assert_eq!((second.image.width, second.image.height), (200, 400));
        // Past the end: the last page
        let past = render_with_windows(&path, 9, (400, 400)).unwrap();
        assert_eq!((past.image.width, past.image.height), (200, 400));
        // Not a PDF: an error, not a panic
        std::fs::write(dir.join("bad.pdf"), b"not a pdf").unwrap();
        assert!(render_with_windows(&dir.join("bad.pdf"), 0, (100, 100)).is_err());
    }
}
