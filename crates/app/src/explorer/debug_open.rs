//! What the help-capture hooks do inside one folder pane: pick items once the list is in, then
//! call the same methods a key would. Debug builds only (the module is `#[cfg(debug_assertions)]`).

use gpui::{Context, Window};

use super::Explorer;

/// The batch-rename pattern a capture starts from: every preview row changes, numbered.
const CAPTURE_TEMPLATE: &str = "{name} ({n:3})";

/// Which item menu to open after the first file (or the selection already there) is current.
enum ItemMenu {
    Main,
    More,
    Tags,
    Convert,
}

impl Explorer {
    /// The folder list has finished this navigation. A capture hook waits for this, then proceeds
    /// with whatever is loaded if it never arrives.
    pub(crate) fn debug_listing_ready(&self) -> bool {
        self.pending.is_none() && self.model.as_ref().is_some_and(|model| model.complete)
    }

    /// The keyboard context menu. Keeps a selection that is already there; otherwise the first
    /// file, or the first item when the folder has only folders. An empty folder opens the
    /// background menu.
    pub(crate) fn debug_open_context_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_item_menu(ItemMenu::Main, window, cx);
    }

    /// [`Self::debug_open_context_menu`], then "More options" when that row is a submenu.
    pub(crate) fn debug_open_context_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_item_menu(ItemMenu::More, window, cx);
    }

    /// [`Self::debug_open_context_menu`], then the Tags submenu when the row is there.
    pub(crate) fn debug_open_tag_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_item_menu(ItemMenu::Tags, window, cx);
    }

    /// [`Self::debug_open_context_menu`] on the first picture, then the Convert submenu.
    pub(crate) fn debug_open_convert_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_item_menu(ItemMenu::Convert, window, cx);
    }

    /// Several items selected, then the batch-rename preview with a pattern already filled in
    /// (`template`, from `ARKE_DEBUG_QUERY`, else [`CAPTURE_TEMPLATE`]) so the preview shows
    /// real changes instead of "0 changing". Prefers up to eight files. With fewer than two
    /// files, the first items including folders. An empty folder does nothing.
    pub(crate) fn debug_open_batch_rename(
        &mut self,
        template: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let count = self.debug_select_several(cx);
        if count == 0 {
            log::info!("debug open: batch rename skipped, the folder has no items");
            return;
        }
        if count < 2 {
            log::info!("debug open: batch rename with one item");
        }
        self.open_batch_rename_preset(Some(template.unwrap_or(CAPTURE_TEMPLATE)), cx);
    }

    /// The Compress dialog on several items, in the state a capture asks for
    /// (`ARKE_DEBUG_OPEN=compress`, `compress-zip`, `compress-7z`, `compress-tar-gz`;
    /// the last three with the advanced settings open).
    pub(crate) fn debug_open_compress(
        &mut self,
        format: super::compress_dialog::CompressFormat,
        details: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.debug_select_several(cx) == 0 {
            log::info!("debug open: compress skipped, the folder has no items");
            return;
        }
        let targets = self.menu_targets();
        self.open_compress(&targets, window, cx);
        self.debug_preset_compress(format, details, cx);
    }

    /// Properties of the first file. With no file, the folder's own properties (what Alt+Enter
    /// does when nothing is selected).
    pub(crate) fn debug_open_properties(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.debug_select_first_file(false, cx) {
            self.selection.clear();
            cx.notify();
            log::info!("debug open: no file; properties of the current folder");
        }
        self.show_properties(&super::ShowProperties, window, cx);
    }

    /// Quick Look (the in-app card, not the external preview program) for the first image, else
    /// the first file, else the first item.
    pub(crate) fn debug_open_quick_look(&mut self, cx: &mut Context<Self>) {
        let Some(image) = self.debug_select_quick_look(cx) else {
            log::info!("debug open: quick look skipped, the folder has no items");
            return;
        };
        if !image {
            log::info!("debug open: no image; quick look uses the first item");
        }
        if self.quick_look.open {
            return;
        }
        self.toggle_quick_look(cx);
    }

    /// The pictures-to-PDF detail dialog, on the first pictures in the folder.
    pub(crate) fn debug_open_convert_pdf(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = self.debug_paths(super::convert::is_source, 3);
        if paths.is_empty() {
            log::info!("debug open: convert pdf skipped, the folder has no picture");
            return;
        }
        self.open_convert(paths, super::convert::OutFormat::Pdf, window, cx);
    }

    /// The PDF-pages detail dialog, on the first PDF in the folder.
    pub(crate) fn debug_open_convert_pages(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = self.debug_paths(super::convert::is_pdf_source, 1);
        if paths.is_empty() {
            log::info!("debug open: convert pages skipped, the folder has no PDF");
            return;
        }
        self.open_convert(paths, super::convert::OutFormat::Png, window, cx);
    }

    /// The first `most` listed files whose path `want` accepts.
    fn debug_paths(
        &self,
        want: impl Fn(&std::path::Path) -> bool,
        most: usize,
    ) -> Vec<std::path::PathBuf> {
        let (Some(model), Some(view)) = (self.model.as_ref(), self.view()) else {
            return Vec::new();
        };
        view.iter()
            .filter(|entry| !entry.is_dir_like())
            .map(|entry| model.path.join(&*entry.name))
            .filter(|path| want(path))
            .take(most)
            .collect()
    }

    /// Tetra's PDF viewer window on the first PDF in the folder.
    pub(crate) fn debug_open_pdf_viewer(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.view() else {
            log::info!("debug open: pdf viewer skipped, the folder is not loaded");
            return;
        };
        let Some(ix) = view.iter().position(|entry| {
            arke_core::filetype::file_kind(entry) == arke_core::filetype::FileKind::Pdf
        }) else {
            log::info!("debug open: pdf viewer skipped, the folder has no PDF");
            return;
        };
        self.select_index(ix, cx);
        let Some((path, _)) = self.item_target(true) else {
            return;
        };
        crate::pdf_viewer::open(path, 0, self.services.clone(), cx);
    }

    /// Tetra's Markdown viewer window on the first Markdown file in the folder.
    pub(crate) fn debug_open_markdown_viewer(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.view() else {
            log::info!("debug open: markdown viewer skipped, the folder is not loaded");
            return;
        };
        let Some(ix) = view.iter().position(|entry| {
            std::path::Path::new(&*entry.name)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
        }) else {
            log::info!("debug open: markdown viewer skipped, the folder has no Markdown file");
            return;
        };
        self.select_index(ix, cx);
        let Some((path, _)) = self.item_target(true) else {
            return;
        };
        crate::md_viewer::open(path, self.services.clone(), cx);
    }

    /// Ctrl+F. `query`, when set, is typed in (the box reports a change, as a key would).
    pub(crate) fn debug_open_search(
        &mut self,
        query: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_filter(&super::FocusFilter, window, cx);
        let Some(query) = query.map(str::trim).filter(|text| !text.is_empty()) else {
            return;
        };
        self.filter_input
            .update(cx, |input, cx| input.set_text(query, cx));
        let input = self.filter_input.clone();
        self.on_filter_event(&input, &crate::text_input::InputEvent::Changed, window, cx);
    }

    /// Subfolder search (Ctrl+Shift+F) for `query`, or the starter work tag when `query` is
    /// absent. The chip path ([`Explorer::write_query`]) keeps the tag panel open.
    pub(crate) fn debug_open_tag_search(
        &mut self,
        query: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Scope first, while the box is still empty, so the search waits for the query the way
        // Ctrl+Shift+F does. The query then starts it and leaves the tag chips open.
        self.focus_search(&super::FocusSearch, window, cx);
        self.write_query(tag_query(query), None, true, window, cx);
    }

    fn open_item_menu(&mut self, kind: ItemMenu, window: &mut Window, cx: &mut Context<Self>) {
        if !self.debug_select_first_file(true, cx) {
            log::info!("debug open: context menu on the folder background");
        }
        self.debug_open_keyboard_menu(window, cx);
        match kind {
            ItemMenu::Main => {}
            ItemMenu::More => {
                self.debug_expand_more(cx);
            }
            ItemMenu::Tags => {
                self.debug_expand_tags(cx);
            }
            ItemMenu::Convert => {
                self.debug_expand_convert(cx);
            }
        }
    }

    /// `keep`: a selection already made stays. Otherwise the first file, or the first item when
    /// there is no file. `false` when the list is empty or not loaded.
    fn debug_select_first_file(&mut self, keep: bool, cx: &mut Context<Self>) -> bool {
        if keep && !self.selection.is_empty() {
            return true;
        }
        let Some(view) = self.view() else {
            return false;
        };
        if view.is_empty() {
            return false;
        }
        let ix = view
            .iter()
            .position(|entry| !entry.is_dir_like())
            .unwrap_or(0);
        self.select_index(ix, cx);
        true
    }

    /// How many items were selected for the batch rename. Zero when there is nothing to select.
    fn debug_select_several(&mut self, cx: &mut Context<Self>) -> usize {
        let Some(view) = self.view() else {
            return 0;
        };
        if view.is_empty() {
            return 0;
        }
        let files: Vec<usize> = view
            .iter()
            .enumerate()
            .filter(|(_, entry)| !entry.is_dir_like())
            .map(|(ix, _)| ix)
            .take(8)
            .collect();
        let picks: Vec<usize> = if files.len() >= 2 {
            files
        } else {
            (0..view.len().min(8)).collect()
        };
        let Some(&first) = picks.first() else {
            return 0;
        };
        self.select_index(first, cx);
        if picks.len() > 1
            && let Some(view) = self.view()
        {
            for &ix in &picks[1..] {
                self.selection.toggle(view.as_slice(), ix);
            }
            cx.notify();
        }
        picks.len()
    }

    /// `Some(true)` when the chosen item is an image. `None` when the list is empty.
    fn debug_select_quick_look(&mut self, cx: &mut Context<Self>) -> Option<bool> {
        let view = self.view()?;
        if view.is_empty() {
            return None;
        }
        let image = view.iter().position(|entry| {
            arke_core::filetype::file_kind(entry) == arke_core::filetype::FileKind::Image
        });
        let ix = image
            .or_else(|| view.iter().position(|entry| !entry.is_dir_like()))
            .unwrap_or(0);
        self.select_index(ix, cx);
        Some(image.is_some())
    }
}

/// The tag-search query: `override_query` whole, or `tag:` plus the starter work tag in the UI
/// language (`tags.starter_work`, "업무" in Korean).
fn tag_query(override_query: Option<&str>) -> String {
    match override_query
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        Some(query) => query.to_owned(),
        None => crate::tags::term_for(&rust_i18n::t!("tags.starter_work")),
    }
}

#[cfg(test)]
mod tests {
    use super::{CAPTURE_TEMPLATE, tag_query};

    #[test]
    fn capture_template_numbers_every_row() {
        // `{name}` alone would preview "0 changing"; the number token makes each row differ.
        assert!(CAPTURE_TEMPLATE.starts_with("{name}"), "{CAPTURE_TEMPLATE}");
        assert!(CAPTURE_TEMPLATE.contains("{n"), "{CAPTURE_TEMPLATE}");
    }

    #[test]
    fn override_replaces_the_starter_tag() {
        let starter = crate::tags::term_for(&rust_i18n::t!("tags.starter_work"));
        assert!(starter.starts_with("tag:"), "{starter}");
        assert_eq!(tag_query(None), starter);
        assert_eq!(tag_query(Some("")), starter);
        assert_eq!(tag_query(Some("   ")), starter);
        assert_eq!(tag_query(Some("tag:other")), "tag:other");
        assert_eq!(tag_query(Some("  name  ")), "name");
    }
}
