//! GPUI tests for selecting a preview's text with the mouse and copying it (#273), and for folding
//! the preview pane's details away so the preview takes their room (#180).

use std::fmt::Write as _;

use super::*;
use crate::explorer::{PreviewBody, TogglePreviewDetails};
use crate::settings::SettingsStore;
use gpui::{Bounds, Modifiers, MouseButton, Pixels, Point, point, px};

const NOTES: &str = "alpha beta\ngamma delta\nepsilon";

/// A folder holding only `name` with `body`, shown with the preview pane on and `name` selected;
/// waits until its preview is `ready`.
fn previewed<'a>(
    cx: &'a mut TestAppContext,
    shell: Arc<FakeShell>,
    name: &str,
    body: &str,
    ready: fn(&PreviewBody) -> bool,
) -> (Entity<Explorer>, &'a mut VisualTestContext) {
    let dir = r"C:\sel";
    let fs = FakeFs::new();
    fs.insert_dir(dir, vec![file(name, body.len() as u64)]);
    fs.set_content(Path::new(dir).join(name), body.as_bytes().to_vec());
    let (view, cx) = setup(cx, fs, shell, dir);
    wait_until(cx, &view, "load", loaded(dir));
    cx.simulate_resize(gpui::size(px(1500.), px(900.)));
    // Through the settings, as the Preview button does: folding the details saves a setting, and
    // the pane follows every settings change (a pane switched on only in its own state would go).
    cx.update(|_, cx| {
        SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.preview_pane = true, cx));
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("down");
    wait_until_app(cx, &view, "the preview", move |v, cx| {
        v.preview.read(cx).shown().is_some_and(|p| ready(&p.body))
    });
    cx.run_until_parked();
    (view, cx)
}

fn is_text(body: &PreviewBody) -> bool {
    matches!(body, PreviewBody::Text { .. })
}

fn is_markdown(body: &PreviewBody) -> bool {
    matches!(body, PreviewBody::Markdown(..))
}

/// Where `selector` was drawn in the last frame.
fn drawn(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    let id: &'static str = selector.to_owned().leak();
    cx.debug_bounds(id)
        .unwrap_or_else(|| panic!("{selector} should be drawn"))
}

/// Line `ix` of the text preview's row.
fn line(cx: &mut VisualTestContext, ix: usize) -> Bounds<Pixels> {
    drawn(cx, &format!("preview-line-{ix}"))
}

/// The start of line `ix` (a press on its number lands before its first letter).
fn line_start(cx: &mut VisualTestContext, ix: usize) -> Point<Pixels> {
    let row = line(cx, ix);
    point(row.left() + px(2.), row.center().y)
}

/// Past the end of line `ix`.
fn line_end(cx: &mut VisualTestContext, ix: usize) -> Point<Pixels> {
    let row = line(cx, ix);
    point(row.right() - px(2.), row.center().y)
}

/// Presses the left button at `from`, moves to `to` with it held, and lets go there.
fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    cx.simulate_mouse_move(
        point((from.x + to.x) / 2., (from.y + to.y) / 2.),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

fn click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

/// What the preview's copy put on the clipboard, once it has.
fn copied(shell: &FakeShell) -> String {
    wait_shell("the text on the clipboard", || {
        shell.clipboard_text.lock().is_some()
    });
    shell.clipboard_text.lock().take().unwrap_or_default()
}

/// Dragging from the start of the first line to the end of the second selects both, and Ctrl+C
/// puts the text on the clipboard (lines ending in CRLF), not the file. Without the change a
/// drag selected nothing and Ctrl+C copied the file.
#[gpui::test]
fn a_drag_over_lines_selects_them_and_ctrl_c_copies_the_text(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (_view, cx) = previewed(cx, Arc::clone(&shell), "notes.txt", NOTES, is_text);
    let (from, to) = (line_start(cx, 0), line_end(cx, 1));
    drag(cx, from, to);
    cx.simulate_keystrokes("ctrl-c");
    assert_eq!(copied(&shell), "alpha beta\r\ngamma delta");
    assert!(shell.clipboard().is_none(), "no file on the clipboard");

    // Shift+click moves the end of the selection: down to the last line's end.
    let end = line_end(cx, 2);
    cx.simulate_mouse_down(end, MouseButton::Left, Modifiers::shift());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::shift());
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-c");
    assert_eq!(copied(&shell), NOTES.replace('\n', "\r\n"));
}

/// #2693: over the scrollbars at the text's right and along its bottom the pointer is the arrow,
/// not the text's, and it stays that while the thumb is dragged off its track.
#[gpui::test]
fn the_scrollbars_over_text_have_the_arrow(cx: &mut TestAppContext) {
    use super::quick_look::{cursor_at, shown_cursor};
    let row = (0..60).map(|c| format!("column_{c}")).collect::<Vec<_>>();
    let body = vec![row.join(","); 200].join("\n");
    let shell = Arc::new(FakeShell::default());
    let (_view, cx) = previewed(cx, shell, "wide.csv", &body, is_text);
    let text = drawn(cx, "pane-text");
    assert_eq!(cursor_at(cx, text.center()), "IBeam", "over the text");
    for off in [px(1.), px(11.)] {
        let right = point(text.right() - off, text.center().y);
        assert_eq!(cursor_at(cx, right), "Arrow", "the bar at the right");
        let bottom = point(text.center().x, text.bottom() - off);
        assert_eq!(cursor_at(cx, bottom), "Arrow", "the bar along the bottom");
    }

    // The thumb is at the top of its track.
    let thumb = point(text.right() - px(4.), text.top() + px(4.));
    cx.simulate_mouse_down(thumb, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(text.center(), MouseButton::Left, Modifiers::none());
    assert_eq!(shown_cursor(cx), "Arrow", "dragged over the text");
    cx.simulate_mouse_up(text.center(), MouseButton::Left, Modifiers::none());
    assert_eq!(cursor_at(cx, text.center()), "IBeam", "let go");
}

/// A double click takes the word under the pointer.
#[gpui::test]
fn a_double_click_selects_a_word(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (_view, cx) = previewed(cx, Arc::clone(&shell), "notes.txt", NOTES, is_text);
    let at = line_start(cx, 1);
    for click_count in [1, 2] {
        cx.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(gpui::MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::none(),
            click_count,
        });
    }
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-c");
    assert_eq!(copied(&shell), "gamma");
}

/// A press anywhere else in the pane (here the item's name under the preview) drops the
/// selection, so Ctrl+C copies the file again, as it does in the list.
#[gpui::test]
fn a_press_elsewhere_gives_ctrl_c_back_to_the_files(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (_view, cx) = previewed(cx, Arc::clone(&shell), "notes.txt", NOTES, is_text);
    let (from, to) = (line_start(cx, 0), line_end(cx, 0));
    drag(cx, from, to);
    let name = drawn(cx, "pane-name").center();
    click(cx, name);
    cx.simulate_keystrokes("ctrl-c");
    wait_shell("the file on the clipboard", || shell.clipboard().is_some());
    assert!(shell.clipboard_text.lock().is_none(), "no text copied");
}

/// A right click on the text opens a menu with Copy (greyed out while nothing is selected) and
/// Select all; Select all then Copy puts the whole text on the clipboard.
#[gpui::test]
fn the_text_menu_selects_all_and_copies(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = previewed(cx, Arc::clone(&shell), "notes.txt", NOTES, is_text);
    let right_click = |cx: &mut VisualTestContext| {
        let at = line_start(cx, 1);
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        cx.run_until_parked();
    };
    right_click(cx);
    assert_eq!(
        menu_labels(&view, cx),
        Some(vec![
            t!("menu.copy").into_owned(),
            t!("menu.select_all").into_owned()
        ])
    );
    assert!(
        !view.update(cx, |v, cx| v.preview.read(cx).has_text_selection()),
        "nothing selected yet"
    );
    run_command(&view, cx, MenuCommand::SelectAllText);
    right_click(cx);
    assert!(
        view.update(cx, |v, cx| v.preview.read(cx).has_text_selection()),
        "the right click keeps the selection"
    );
    run_command(&view, cx, MenuCommand::CopyText);
    assert_eq!(copied(&shell), NOTES.replace('\n', "\r\n"));
}

/// Markdown in Quick Look: a drag from the top of the page to its bottom selects every block's
/// text, which Ctrl+C copies (the keys stay with the list while Quick Look is open).
#[gpui::test]
fn markdown_in_quick_look_can_be_selected_and_copied(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = previewed(
        cx,
        Arc::clone(&shell),
        "readme.md",
        "# Title\n\nSome **bold** text.\n\n- one\n- two\n",
        is_markdown,
    );
    cx.simulate_keystrokes("space");
    assert!(view.update(cx, |v, _| v.quick_look.open));
    cx.run_until_parked();
    // Well inside the stage: the card's edges (which the stage runs to on the left and right)
    // are the grips that size it.
    let page = drawn(cx, "ql-text");
    drag(
        cx,
        page.origin + point(px(40.), px(8.)),
        point(page.right() - px(40.), page.bottom() - px(8.)),
    );
    assert!(view.update(cx, |v, _| v.quick_look.open), "still open");
    cx.simulate_keystrokes("ctrl-c");
    assert_eq!(copied(&shell), "Title\r\nSome bold text.\r\none\r\ntwo");
    assert!(shell.clipboard().is_none(), "no file on the clipboard");
}

/// A folder of `first` (with [`NOTES`], or a few bytes that are no text in a `.bin`) and `second.txt`, Quick Look open on `first`.
fn looking_at<'a>(
    cx: &'a mut TestAppContext,
    shell: Arc<FakeShell>,
    first: &str,
    ready: fn(&PreviewBody) -> bool,
) -> (Entity<Explorer>, &'a mut VisualTestContext) {
    let dir = r"C:\sel";
    let fs = FakeFs::new();
    fs.insert_dir(
        dir,
        vec![file(first, NOTES.len() as u64), file("second.txt", 1)],
    );
    let content = if Path::new(first)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("bin"))
    {
        vec![0, 1, 2, 3]
    } else {
        NOTES.as_bytes().to_vec()
    };
    fs.set_content(Path::new(dir).join(first), content);
    let (view, cx) = setup(cx, fs, shell, dir);
    wait_until(cx, &view, "load", loaded(dir));
    cx.simulate_resize(gpui::size(px(1500.), px(900.)));
    cx.simulate_keystrokes("down space");
    assert!(view.update(cx, |v, _| v.quick_look.open));
    wait_until_app(cx, &view, "the preview", move |v, cx| {
        v.preview.read(cx).shown().is_some_and(|p| ready(&p.body))
    });
    cx.run_until_parked();
    (view, cx)
}

/// #2450: Ctrl+A in Quick Look takes the text shown, which Ctrl+C then copies; the list behind
/// keeps its one item selected. Without the change it selected both files.
#[gpui::test]
fn ctrl_a_in_quick_look_selects_the_text(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = looking_at(cx, Arc::clone(&shell), "notes.txt", is_text);
    cx.simulate_keystrokes("ctrl-a");
    cx.run_until_parked();
    assert_eq!(view.update(cx, |v, _| v.selection.len()), 1);
    cx.simulate_keystrokes("ctrl-c");
    assert_eq!(copied(&shell), NOTES.replace('\n', "\r\n"));
    assert!(shell.clipboard().is_none(), "no file on the clipboard");
}

/// #2450: what Quick Look shows without text leaves Ctrl+A to the list, as before.
#[gpui::test]
fn ctrl_a_in_quick_look_without_text_selects_the_files(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = looking_at(cx, shell, "data.bin", |body| {
        matches!(body, PreviewBody::Nothing)
    });
    cx.simulate_keystrokes("ctrl-a");
    cx.run_until_parked();
    assert_eq!(view.update(cx, |v, _| v.selection.len()), 2);
}

/// Ctrl+A with the preview pane selects files, so Ctrl+C then copies them, not the text the
/// pane had selected.
#[gpui::test]
fn selecting_the_files_gives_ctrl_c_back_to_them(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (_view, cx) = previewed(cx, Arc::clone(&shell), "notes.txt", NOTES, is_text);
    let (from, to) = (line_start(cx, 0), line_end(cx, 0));
    drag(cx, from, to);
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    wait_shell("the file on the clipboard", || shell.clipboard().is_some());
    assert!(shell.clipboard_text.lock().is_none(), "no text copied");
}

/// The button over the details folds them away: the preview takes their room, the choice is
/// saved, and the command brings them back. Without the change there was no such button.
#[gpui::test]
fn the_details_fold_away_and_the_preview_takes_their_room(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (_view, cx) = previewed(cx, shell, "notes.txt", NOTES, is_text);
    let hidden = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            SettingsStore::global(cx)
                .read(cx)
                .settings
                .preview_info_hidden
        })
    };
    assert!(!hidden(cx));
    let frame = drawn(cx, "preview-frame");
    assert!(cx.debug_bounds("pane-info-value-0").is_some());

    let toggle = drawn(cx, "pane-info-toggle").center();
    click(cx, toggle);
    assert!(hidden(cx), "the choice is saved");
    assert!(crate::prefs::preview_info_hidden());
    assert!(
        cx.debug_bounds("pane-info-value-0").is_none(),
        "the details are folded away"
    );
    let tall = drawn(cx, "preview-frame");
    assert!(
        tall.size.height > frame.size.height + px(100.),
        "the preview takes their room: {tall:?} / {frame:?}"
    );
    // The name and the heading with its button stay, inside the window.
    assert!(drawn(cx, "pane-name").bottom() <= px(900.));
    assert!(drawn(cx, "pane-info-toggle").bottom() <= px(900.));

    cx.dispatch_action(TogglePreviewDetails);
    cx.run_until_parked();
    assert!(!hidden(cx));
    assert!(cx.debug_bounds("pane-info-value-0").is_some(), "back again");
    let back = drawn(cx, "preview-frame");
    assert!(
        (back.size.height - frame.size.height).abs() < px(1.),
        "the preview is as tall as before: {back:?} / {frame:?}"
    );
}

/// An Office document in the preview takes the keyboard when clicked, so its keys are
/// routed as the document's: Ctrl+C reaches the document (which copies its selected
/// text) and never the file copy bound around it, and Escape still reaches the pane
/// that closes Quick Look, although the list that usually takes it is not around the
/// document. The tree here is the pane's shape in miniature: Explorer around an
/// OfficePreview around a focused document that hears its own keys, as MiruOffice's
/// entity does.
#[gpui::test]
fn office_document_keys_are_the_documents_not_the_files(cx: &mut TestAppContext) {
    use gpui::{Context, FocusHandle, KeyDownEvent, Render, Window, div, prelude::*};

    #[derive(Default)]
    struct Keys {
        focus: Option<FocusHandle>,
        copied_files: usize,
        escaped: usize,
        seen: Vec<String>,
    }

    impl Render for Keys {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
            div()
                .key_context("Explorer")
                .size_full()
                .on_action(cx.listener(|this, _: &crate::explorer::CopyFiles, _, _| {
                    this.copied_files += 1;
                }))
                .on_action(cx.listener(|this, _: &crate::explorer::Escape, _, _| {
                    this.escaped += 1;
                }))
                .child(
                    div()
                        .key_context(crate::explorer::OFFICE_PREVIEW_CONTEXT)
                        .size_full()
                        .child(
                            div()
                                .id("document")
                                .track_focus(&focus)
                                .size_full()
                                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, _| {
                                    this.seen.push(format!(
                                        "{}{}",
                                        if event.keystroke.modifiers.control {
                                            "ctrl-"
                                        } else {
                                            ""
                                        },
                                        event.keystroke.key
                                    ));
                                })),
                        ),
                )
        }
    }

    cx.update(crate::explorer::bind_keys);
    let (view, cx) = cx.add_window_view(|_, _| Keys::default());
    let focus = view.update(cx, |keys, cx| {
        keys.focus.get_or_insert_with(|| cx.focus_handle()).clone()
    });
    cx.update(|window, cx| window.focus(&focus, cx));
    cx.run_until_parked();

    cx.simulate_keystrokes("ctrl-c");
    cx.run_until_parked();
    view.update(cx, |keys, _| {
        assert_eq!(
            keys.copied_files, 0,
            "Ctrl+C in the document copies no files"
        );
        assert_eq!(keys.seen, ["ctrl-c"], "the document hears Ctrl+C");
    });

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.update(cx, |keys, _| {
        assert_eq!(
            keys.escaped, 1,
            "Escape reaches the pane, closing Quick Look"
        );
    });
}

/// A `.docx` of plain paragraphs, one distinct line after another, for the
/// MiruOffice selection and viewer tests below.
fn office_doc() -> Vec<u8> {
    let body: String = (0..12).fold(String::new(), |mut body, n| {
        let _ = write!(
            body,
            "<w:p><w:r><w:t>Line{n} alpha beta gamma delta epsilon zeta eta theta</w:t></w:r></w:p>"
        );
        body
    });
    arke_core::office::fixtures::docx(&body)
}

/// A folder holding only the Office file `name`, preview pane on and the file
/// selected, waiting until MiruOffice's entity is the preview body.
fn office_previewed<'a>(
    cx: &'a mut TestAppContext,
    shell: Arc<FakeShell>,
    name: &str,
    doc: Vec<u8>,
) -> (Entity<Explorer>, &'a mut VisualTestContext) {
    let dir = r"C:\sel";
    let fs = FakeFs::new();
    fs.insert_dir(dir, vec![file(name, doc.len() as u64)]);
    fs.set_content(Path::new(dir).join(name), doc);
    let (view, cx) = setup(cx, fs, shell, dir);
    wait_until(cx, &view, "load", loaded(dir));
    cx.simulate_resize(gpui::size(px(1500.), px(900.)));
    cx.update(|_, cx| {
        SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.preview_pane = true, cx));
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("down");
    wait_until_app(cx, &view, "the office preview", |v, cx| {
        matches!(
            v.preview.read(cx).shown().map(|p| &p.body),
            Some(PreviewBody::Office(_))
        )
    });
    cx.run_until_parked();
    (view, cx)
}

/// Dragging over a MiruOffice document in the pane selects its text, and
/// Ctrl+C puts that text (not the file) on the clipboard. The entity parses
/// on a background executor, so the drag is retried until the page is there.
#[gpui::test]
fn dragging_over_an_office_document_selects_and_ctrl_c_copies(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = office_previewed(cx, Arc::clone(&shell), "report.docx", office_doc());
    let frame = drawn(cx, "preview-frame");
    let from = frame.origin + point(px(48.), px(64.));
    let to = point(frame.right() - px(24.), frame.top() + px(260.));
    let deadline = Instant::now() + Duration::from_secs(20);
    let text = loop {
        drag(cx, from, to);
        cx.simulate_keystrokes("ctrl-c");
        cx.run_until_parked();
        let text = cx
            .update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
            .unwrap_or_default();
        if text.contains("alpha") {
            break text;
        }
        assert!(
            Instant::now() < deadline,
            "no office text copied; clipboard held {text:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(
        text.contains("beta"),
        "the drag took a run of text: {text:?}"
    );
    assert!(
        shell.clipboard().is_none(),
        "Ctrl+C copied the text, not the file"
    );

    // The same in Quick Look: a drag over the document selects there too,
    // Quick Look stays open, and Ctrl+C copies the text again.
    cx.update(|_, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(String::new()));
    });
    // The document has the keyboard; Escape hands it back to the list
    // without clearing the file selection, so Space opens Quick Look.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(view.update(cx, |v, _| v.selection.len()), 1);
    cx.simulate_keystrokes("space");
    assert!(view.update(cx, |v, _| v.quick_look.open));
    cx.run_until_parked();
    let stage = drawn(cx, "ql-stage");
    drag(
        cx,
        stage.origin + point(px(120.), px(90.)),
        point(stage.right() - px(120.), stage.top() + px(340.)),
    );
    assert!(view.update(cx, |v, _| v.quick_look.open), "still open");
    cx.simulate_keystrokes("ctrl-c");
    cx.run_until_parked();
    let text = cx
        .update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
        .unwrap_or_default();
    assert!(
        text.contains("alpha") && text.contains("beta"),
        "Quick Look copied the dragged text: {text:?}"
    );
    assert!(shell.clipboard().is_none(), "no file on the clipboard");
}

/// Dragging over a MiruOffice workbook in the pane selects its cells, and
/// Ctrl+C copies them tab-separated.
#[gpui::test]
fn dragging_over_an_office_workbook_copies_tab_separated(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let rows: String = (1..=8).fold(String::new(), |mut rows, r| {
        let _ = write!(
            rows,
            r#"<row r="{r}"><c r="A{r}" t="s"><v>0</v></c><c r="B{r}" t="s"><v>1</v></c><c r="C{r}"><v>{r}</v></c></row>"#
        );
        rows
    });
    let book = arke_core::office::fixtures::xlsx(&[("Data", &rows)], &["alpha", "beta"], "");
    let (_view, cx) = office_previewed(cx, Arc::clone(&shell), "budget.xlsx", book);
    let frame = drawn(cx, "preview-frame");
    let from = frame.origin + point(px(16.), px(16.));
    let to = point(frame.right() - px(16.), frame.top() + px(220.));
    let deadline = Instant::now() + Duration::from_secs(20);
    let text = loop {
        drag(cx, from, to);
        cx.simulate_keystrokes("ctrl-c");
        cx.run_until_parked();
        let text = cx
            .update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
            .unwrap_or_default();
        if text.contains("alpha") {
            break text;
        }
        assert!(
            Instant::now() < deadline,
            "no workbook text copied; clipboard held {text:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(
        text.contains("alpha\tbeta"),
        "cells copy tab-separated: {text:?}"
    );
    assert!(shell.clipboard().is_none(), "no file on the clipboard");
}

/// Quick Look's info card for a file with no preview: in a short window the
/// card is taller than the stage, and the wheel scrolls it so the fact rows
/// at its foot come into view. The card has no Open button of its own --
/// the title bar's is the only one, not a duplicate above and below.
#[gpui::test]
fn the_info_card_scrolls_in_a_short_window(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollEvent};
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = looking_at(cx, shell, "data.bin", |body| {
        matches!(body, PreviewBody::Nothing)
    });
    assert!(view.update(cx, |v, _| v.quick_look.open));
    cx.simulate_resize(gpui::size(px(900.), px(340.)));
    cx.run_until_parked();
    let card = drawn(cx, "ql-info-card");
    assert!(
        cx.debug_bounds("ql-info-open").is_none(),
        "no second Open button under the card"
    );
    drawn(cx, "ql-open");
    let rows = drawn(cx, "ql-info-rows");
    assert!(
        rows.bottom() > card.bottom(),
        "the card overflows the stage to start with: rows {rows:?}, card {card:?}"
    );
    // The tracked handle knows the overflow, so its scrollbar thumb draws:
    // without this the card scrolls with nothing showing there is more.
    let max = view.update(cx, |v, cx| {
        v.preview.read(cx).previewer.look_scroll.max_offset().y
    });
    assert!(
        max > px(0.),
        "the scroll handle reports the overflow: {max:?}"
    );
    let bar = drawn(cx, "preview-scrollbar");
    assert!(
        bar.size.height >= card.size.height - px(1.) && bar.right() <= card.right() + px(1.),
        "the scrollbar track spans the card: bar {bar:?}, card {card:?}"
    );
    cx.simulate_event(ScrollEvent {
        position: card.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-600.))),
        ..ScrollEvent::default()
    });
    cx.run_until_parked();
    let rows = drawn(cx, "ql-info-rows");
    assert!(
        rows.bottom() <= card.bottom() + px(1.),
        "the wheel brought the fact rows into view: rows {rows:?}, card {card:?}"
    );
    assert!(view.update(cx, |v, _| v.quick_look.open), "still open");
}

/// "Open in Tetra" on an Office preview opens Tetra's own viewer window,
/// maximized (full-window), and a drag there selects and copies its text.
#[gpui::test]
fn open_in_tetra_opens_the_office_viewer_full_window(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (_view, cx) = office_previewed(cx, Arc::clone(&shell), "report.docx", office_doc());
    let before = cx.update(|_, cx| cx.windows());
    click_drawn(cx, "pane-office-open-tetra");
    let deadline = Instant::now() + Duration::from_secs(20);
    let window = loop {
        cx.run_until_parked();
        let found = cx
            .update(|_, cx| cx.windows())
            .into_iter()
            .filter(|w| !before.contains(w))
            .find_map(|w| w.downcast::<crate::office_viewer::OfficeViewerWindow>());
        if let Some(window) = found {
            break window;
        }
        assert!(Instant::now() < deadline, "the office viewer never opened");
        std::thread::sleep(Duration::from_millis(10));
    };
    let mut viewer = VisualTestContext::from_window(window.into(), &cx.cx);
    viewer.run_until_parked();
    assert!(viewer.window_maximized(), "the viewer opens full-window");
    // The document loads and parses in the background; drag until its text
    // is there to select, then Ctrl+C copies it.
    let deadline = Instant::now() + Duration::from_secs(20);
    let text = loop {
        let from = point(px(160.), px(160.));
        let to = point(px(760.), px(420.));
        viewer.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        viewer.run_until_parked();
        viewer.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        viewer.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        viewer.run_until_parked();
        viewer.simulate_keystrokes("ctrl-c");
        viewer.run_until_parked();
        let text = viewer
            .update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
            .unwrap_or_default();
        if text.contains("alpha") {
            break text;
        }
        assert!(
            Instant::now() < deadline,
            "no office text copied in the viewer; clipboard held {text:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(
        text.contains("beta"),
        "the drag took a run of text: {text:?}"
    );
    assert!(shell.clipboard().is_none(), "no file on the clipboard");
    // The full window zooms the same way: Ctrl+wheel up in, down out, and
    // Ctrl+= / Ctrl+- step the same direction.
    let root = cx.update(|_, cx| window.root(cx).expect("the office viewer"));
    let zoom_of = |viewer: &mut VisualTestContext| viewer.update(|_, cx| root.read(cx).zoom(cx));
    let wheel = |viewer: &mut VisualTestContext, lines: f32| {
        viewer.simulate_event(gpui::ScrollEvent {
            position: point(px(600.), px(400.)),
            delta: gpui::ScrollDelta::Lines(point(0., lines)),
            modifiers: Modifiers::control(),
            ..gpui::ScrollEvent::default()
        });
        viewer.run_until_parked();
    };
    let before = zoom_of(&mut viewer);
    wheel(&mut viewer, 3.);
    let zoomed = zoom_of(&mut viewer);
    assert!(zoomed > before, "viewer Ctrl+wheel up zooms in");
    wheel(&mut viewer, -3.);
    assert!(
        zoom_of(&mut viewer) < zoomed,
        "viewer Ctrl+wheel down zooms out"
    );
    let before = zoom_of(&mut viewer);
    viewer.simulate_keystrokes("ctrl-=");
    viewer.run_until_parked();
    assert!(zoom_of(&mut viewer) > before, "viewer Ctrl+= zooms in");
    viewer.simulate_keystrokes("escape");
    viewer.run_until_parked();
}

/// The zoom the Office preview entity is painted at.
fn office_zoom(view: &Entity<Explorer>, cx: &mut VisualTestContext) -> f32 {
    view.update(cx, |v, cx| {
        match v.preview.read(cx).shown().map(|p| &p.body) {
            Some(PreviewBody::Office(office)) => office.read(cx).zoom(cx),
            _ => panic!("the preview should be an Office document"),
        }
    })
}

/// Ctrl+wheel over the preview at `at`: positive `lines` is wheel up.
fn office_ctrl_wheel(cx: &mut VisualTestContext, at: Point<Pixels>, lines: f32) {
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Lines(point(0., lines)),
        modifiers: Modifiers::control(),
        ..gpui::ScrollEvent::default()
    });
    cx.run_until_parked();
}

/// User instruction, repeated: Excel, PowerPoint, and Word zoom in the
/// preview, and Ctrl+wheel up zooms in while Ctrl+wheel down zooms out —
/// never the reverse, for any of the three formats.
fn check_office_ctrl_wheel_direction(cx: &mut TestAppContext, name: &str, doc: Vec<u8>) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = office_previewed(cx, shell, name, doc);
    let frame = drawn(cx, "preview-frame");
    // The entity parses and lays out in the background; wheel up until the
    // zoom moves, as the drag tests retry until the text is there.
    let deadline = Instant::now() + Duration::from_secs(20);
    let before = office_zoom(&view, cx);
    let zoomed = loop {
        office_ctrl_wheel(cx, frame.center(), 3.);
        let zoom = office_zoom(&view, cx);
        if zoom > before {
            break zoom;
        }
        assert!(
            Instant::now() < deadline,
            "{name}: Ctrl+wheel up never zoomed in (zoom {zoom}, before {before})"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    office_ctrl_wheel(cx, frame.center(), -3.);
    let back = office_zoom(&view, cx);
    assert!(
        back < zoomed,
        "{name}: Ctrl+wheel down should zoom out ({zoomed} -> {back})"
    );
}

#[gpui::test]
fn ctrl_wheel_up_zooms_in_for_excel(cx: &mut TestAppContext) {
    let rows = "<row r=\"1\"><c r=\"A1\" t=\"s\"><v>0</v></c></row>";
    let book = arke_core::office::fixtures::xlsx(&[("Data", rows)], &["alpha"], "");
    check_office_ctrl_wheel_direction(cx, "budget.xlsx", book);
}

#[gpui::test]
fn ctrl_wheel_up_zooms_in_for_powerpoint(cx: &mut TestAppContext) {
    let deck = arke_core::office::fixtures::pptx(&[("One", &["alpha"]), ("Two", &[])], None);
    check_office_ctrl_wheel_direction(cx, "slides.pptx", deck);
}

#[gpui::test]
fn ctrl_wheel_up_zooms_in_for_word_and_quick_look_keys(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = office_previewed(cx, shell, "report.docx", office_doc());
    let frame = drawn(cx, "preview-frame");
    let deadline = Instant::now() + Duration::from_secs(20);
    let before = office_zoom(&view, cx);
    let zoomed = loop {
        office_ctrl_wheel(cx, frame.center(), 3.);
        let zoom = office_zoom(&view, cx);
        if zoom > before {
            break zoom;
        }
        assert!(Instant::now() < deadline, "Ctrl+wheel up never zoomed in");
        std::thread::sleep(Duration::from_millis(10));
    };
    office_ctrl_wheel(cx, frame.center(), -3.);
    assert!(office_zoom(&view, cx) < zoomed, "Ctrl+wheel down zooms out");

    // Quick Look: the same wheel direction, and Ctrl+= / Ctrl+- / Ctrl+0
    // reach the document instead of dying in Quick Look's handler.
    cx.simulate_keystrokes("space");
    assert!(view.update(cx, |v, _| v.quick_look.open));
    cx.run_until_parked();
    let stage = drawn(cx, "ql-stage");
    let before = office_zoom(&view, cx);
    office_ctrl_wheel(cx, stage.center(), 3.);
    let zoomed = office_zoom(&view, cx);
    assert!(zoomed > before, "Quick Look Ctrl+wheel up zooms in");
    office_ctrl_wheel(cx, stage.center(), -3.);
    assert!(
        office_zoom(&view, cx) < zoomed,
        "Quick Look Ctrl+wheel down zooms out"
    );
    let before = office_zoom(&view, cx);
    cx.simulate_keystrokes("ctrl-=");
    cx.run_until_parked();
    assert!(
        office_zoom(&view, cx) > before,
        "Quick Look Ctrl+= zooms in"
    );
    let zoomed = office_zoom(&view, cx);
    cx.simulate_keystrokes("ctrl--");
    cx.run_until_parked();
    assert!(
        office_zoom(&view, cx) < zoomed,
        "Quick Look Ctrl+- zooms out"
    );
}
