//! The Excel rows on the file menu, and the tidy dialog remembering its boxes.

use std::sync::Arc;

use super::*;

/// Puts the locale back when the test ends, including when it fails.
struct Locale(String);

impl Drop for Locale {
    fn drop(&mut self) {
        rust_i18n::set_locale(&self.0);
    }
}

/// Puts the session's tidy boxes back. This test is the only one that changes them.
struct Boxes(crate::excel::TidyChoices);

impl Drop for Boxes {
    fn drop(&mut self) {
        crate::excel::remember(self.0);
    }
}

fn labels_for(
    view: &Entity<Explorer>,
    cx: &mut VisualTestContext,
    names: &[&str],
    click: &str,
) -> Vec<String> {
    view.update(cx, |v, _| {
        v.selection
            .select_names(names.iter().copied().map(Arc::<str>::from));
    });
    let ix = view.update(cx, |v, _| {
        v.view()
            .unwrap()
            .iter()
            .position(|e| &*e.name == click)
            .unwrap()
    });
    right_click(view, cx, Some(ix));
    menu_labels(view, cx).unwrap()
}

fn has(labels: &[String], text: &str) -> bool {
    labels.iter().any(|label| label == text)
}

#[gpui::test]
fn excel_rows_follow_the_selection_and_tidy_boxes_are_remembered(cx: &mut TestAppContext) {
    let _locale = Locale(rust_i18n::locale().to_string());
    let _boxes = Boxes(crate::excel::choices());

    let fs = FakeFs::new();
    fs.insert_dir(
        r"C:\sheets",
        vec![
            file("a.xlsx", 10),
            file("b.csv", 10),
            file("c.txt", 10),
            file("d.xls", 10),
            file("e.xlsm", 10),
        ],
    );
    let shell = Arc::new(FakeShell::default());
    apply_to_fake_fs(&fs, &shell);
    let (view, cx) = setup(cx, Arc::clone(&fs), shell, r"C:\sheets");
    wait_until(cx, &view, "load", loaded(r"C:\sheets"));
    wait_watcher(&fs, Path::new(r"C:\sheets"));
    // `setup` forces English so other tests' expected text matches. This one checks the Korean
    // menu, so the locale is set after that.
    rust_i18n::set_locale("ko");

    let both = labels_for(&view, cx, &["a.xlsx", "e.xlsm"], "a.xlsx");
    assert!(has(&both, "읽기 전용으로 열기"));
    assert!(has(&both, "A1 · 100% 정리…"));

    let csv = labels_for(&view, cx, &["a.xlsx", "b.csv"], "b.csv");
    assert!(has(&csv, "읽기 전용으로 열기"));
    assert!(!has(&csv, "A1 · 100% 정리…"));

    let mixed = labels_for(&view, cx, &["a.xlsx", "c.txt"], "a.xlsx");
    assert!(!has(&mixed, "읽기 전용으로 열기"));
    assert!(!has(&mixed, "A1 · 100% 정리…"));

    let xls = labels_for(&view, cx, &["d.xls"], "d.xls");
    assert!(has(&xls, "읽기 전용으로 열기"));
    assert!(!has(&xls, "A1 · 100% 정리…"));

    let xlsm = labels_for(&view, cx, &["e.xlsm"], "e.xlsm");
    assert!(has(&xlsm, "A1 · 100% 정리…"));
    run_command(&view, cx, MenuCommand::ExcelTidy);
    view.update(cx, |v, _| {
        let choices = &v.excel_tidy.as_ref().unwrap().choices;
        assert!(choices.a1 && choices.zoom && choices.first && !choices.backup);
    });
    cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.excel_tidy.as_mut().unwrap().choices = crate::excel::TidyChoices {
                a1: false,
                zoom: false,
                first: false,
                backup: true,
            };
            v.confirm_excel_tidy(window, cx);
        });
    });
    assert!(!crate::excel::choices().a1);
    assert!(crate::excel::choices().backup);
    assert!(view.update(cx, |v, _| v.excel_tidy.is_none()));

    let _ = labels_for(&view, cx, &["e.xlsm"], "e.xlsm");
    run_command(&view, cx, MenuCommand::ExcelTidy);
    view.update(cx, |v, _| {
        let choices = &v.excel_tidy.as_ref().unwrap().choices;
        assert!(!choices.a1 && !choices.zoom && !choices.first && choices.backup);
    });
    cx.update(|window, cx| {
        view.update(cx, |v, cx| v.cancel_excel_tidy(window, cx));
    });
    assert!(crate::excel::choices().backup);
}
