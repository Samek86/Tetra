//! Pretendard JP, shipped inside the app so the UI does not depend on a system install.
//!
//! The file is the official variable font (SIL Open Font License, `fonts/OFL.txt`). Its family
//! name is [`crate::theme::DEFAULT_UI_FONT`]. DirectWrite uses the weight axis, so regular,
//! medium and semibold text come from this one file.

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::App;

/// The variable font. Registered once, the first time a window's text system exists.
const PRETENDARD_JP: &[u8] = include_bytes!("../fonts/PretendardJPVariable.ttf");

/// Gives the text system the bundled font. Later calls do nothing.
pub(crate) fn install(cx: &App) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    if let Err(err) = cx
        .text_system()
        .add_fonts(vec![Cow::Borrowed(PRETENDARD_JP)])
    {
        DONE.store(false, Ordering::Relaxed);
        log::warn!("UI font was not registered: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::PRETENDARD_JP;

    #[test]
    fn the_bundled_font_is_a_truetype_file() {
        assert!(PRETENDARD_JP.len() > 1_000_000);
        // TrueType: the first four bytes are the scaler type 0x00010000.
        assert_eq!(&PRETENDARD_JP[..4], &[0x00, 0x01, 0x00, 0x00]);
    }
}
