//! The batch rename plan and its preview. Nothing is renamed here.
//!
//! A template (`{name}`, `{n}`, `{n:3}`, `{ext}`, `{date}`) is easier to read than a stack of
//! rule cards. Numbering can step over a name that is already taken. A name that would swap
//! with another selected item is reported before anything is written.

use std::collections::{HashMap, HashSet};

/// One selected item, in the order the folder shows it.
#[derive(Clone, Debug)]
pub(crate) struct Source {
    pub(crate) name: String,
    pub(crate) is_dir: bool,
    /// Last write time, seconds since the Unix epoch. `{date}` uses today when this is missing.
    pub(crate) modified: Option<i64>,
}

/// How letter case is applied to the stem before the template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CaseMode {
    Keep,
    Lower,
    Upper,
    Title,
}

/// Where an extra number goes when the template has no `{n}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NumberWhere {
    Prefix,
    Suffix,
}

/// What the user is editing. Numbers that do not parse stay at the last safe value.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is its own switch on the preview"
)]
#[derive(Clone, Debug)]
pub(crate) struct Plan {
    pub(crate) template: String,
    pub(crate) find: String,
    pub(crate) replace: String,
    pub(crate) case_sensitive: bool,
    pub(crate) case_mode: CaseMode,
    pub(crate) number: bool,
    pub(crate) start: i64,
    pub(crate) step: i64,
    pub(crate) pad: u8,
    pub(crate) where_num: NumberWhere,
    pub(crate) keep_ext: bool,
    /// When a numbered name is taken, try the next number instead of marking a collision.
    pub(crate) skip_taken: bool,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            template: "{name}".into(),
            find: String::new(),
            replace: String::new(),
            case_sensitive: false,
            case_mode: CaseMode::Keep,
            number: false,
            start: 1,
            step: 1,
            pad: 0,
            where_num: NumberWhere::Suffix,
            keep_ext: true,
            skip_taken: true,
        }
    }
}

/// Why a row must not be renamed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Issue {
    Empty,
    Invalid,
    Reserved,
    Trailing,
    TooLong,
    Duplicate,
    Exists,
    /// Two items would have to trade names. Windows renames one after another, so that cannot run.
    Cycle,
}

/// One preview row, parallel to the sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) old_name: String,
    pub(crate) new_name: String,
    pub(crate) issue: Option<Issue>,
    pub(crate) changed: bool,
}

/// `yyyy-MM-dd` in UTC for `{date}`.
pub(crate) fn utc_ymd(unix: i64) -> (i32, u32, u32) {
    let days = unix.div_euclid(86_400);
    // Civil from days, Howard Hinnant. Epoch day 0 is 1970-01-01.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i32 + era as i32 * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

pub(crate) fn format_date(unix: i64) -> String {
    let (y, m, d) = utc_ymd(unix);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Preview of `plan` for `items`, in that order. `existing` is every name in the folder, folded.
pub(crate) fn preview(
    plan: &Plan,
    items: &[Source],
    existing: &HashSet<String>,
    today: i64,
) -> Vec<Row> {
    let mut rows: Vec<Row> = items
        .iter()
        .enumerate()
        .map(|(ix, item)| draft(plan, item, ix, today))
        .collect();
    if plan.skip_taken && plan.step != 0 && uses_number(plan) {
        skip_taken(plan, items, existing, today, &mut rows);
    }
    mark_clashes(&mut rows, existing);
    rows
}

fn uses_number(plan: &Plan) -> bool {
    plan.number || has_number_token(&plan.template)
}

/// Whether the template carries a `{n}` or `{n:3}` token. `{name}` is not one.
pub(crate) fn has_number_token(template: &str) -> bool {
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else { break };
        let token = &after[..end];
        if token == "n" || token.starts_with("n:") {
            return true;
        }
        rest = &after[end + 1..];
    }
    false
}

fn draft(plan: &Plan, item: &Source, index: usize, today: i64) -> Row {
    let n = plan.start.saturating_add(
        plan.step
            .saturating_mul(i64::try_from(index).unwrap_or(i64::MAX)),
    );
    let new_name = render(plan, item, n, today);
    Row {
        old_name: item.name.clone(),
        changed: new_name != item.name,
        issue: None,
        new_name,
    }
}

fn render(plan: &Plan, item: &Source, n: i64, today: i64) -> String {
    let (stem, ext) = split_name(&item.name, item.is_dir);
    let mut stem = replace_text(&stem, &plan.find, &plan.replace, plan.case_sensitive);
    let ext = if plan.keep_ext {
        ext
    } else {
        replace_text(&ext, &plan.find, &plan.replace, plan.case_sensitive)
    };
    stem = apply_case(&stem, plan.case_mode);
    let date = format_date(item.modified.unwrap_or(today));
    let template;
    let template = if ext.is_empty() && plan.template.contains("{ext}") {
        template = plan.template.replace(".{ext}", "").replace("{ext}", "");
        &template
    } else {
        &plan.template
    };
    let mut rendered = expand(template, &stem, &ext, n, plan.pad, &date);
    if plan.number && !has_number_token(&plan.template) {
        let num = pad_num(n, plan.pad);
        rendered = match plan.where_num {
            NumberWhere::Prefix => format!("{num}{rendered}"),
            NumberWhere::Suffix => format!("{rendered}{num}"),
        };
    }
    // `{ext}` already placed the extension. Otherwise keep it, unless the user turned that off.
    if plan.keep_ext && !plan.template.contains("{ext}") && !ext.is_empty() {
        format!("{rendered}.{ext}")
    } else {
        rendered
    }
}

fn split_name(name: &str, is_dir: bool) -> (String, String) {
    if is_dir {
        return (name.to_owned(), String::new());
    }
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => {
            (stem.to_owned(), ext.to_owned())
        }
        _ => (name.to_owned(), String::new()),
    }
}

fn replace_text(text: &str, find: &str, replace: &str, case_sensitive: bool) -> String {
    if find.is_empty() {
        return text.to_owned();
    }
    if case_sensitive {
        return text.replace(find, replace);
    }
    let lower_find = find.to_lowercase();
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let hit = rest
            .char_indices()
            .find(|(at, _)| rest[*at..].to_lowercase().starts_with(&lower_find));
        let Some((at, _)) = hit else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..at]);
        out.push_str(replace);
        let skip: usize = rest[at..]
            .chars()
            .take(find.chars().count())
            .map(char::len_utf8)
            .sum();
        if skip == 0 {
            break;
        }
        rest = &rest[at + skip..];
    }
    out
}

fn apply_case(text: &str, mode: CaseMode) -> String {
    match mode {
        CaseMode::Keep => text.to_owned(),
        CaseMode::Lower => text.to_lowercase(),
        CaseMode::Upper => text.to_uppercase(),
        CaseMode::Title => {
            let mut cap = true;
            text.chars()
                .map(|c| {
                    if c.is_whitespace() {
                        cap = true;
                        c.to_string()
                    } else if cap {
                        cap = false;
                        c.to_uppercase().to_string()
                    } else {
                        c.to_lowercase().to_string()
                    }
                })
                .collect()
        }
    }
}

fn pad_num(n: i64, pad: u8) -> String {
    let raw = n.to_string();
    let width = usize::from(pad);
    if raw.len() >= width || n < 0 {
        raw
    } else {
        format!("{raw:0>width$}")
    }
}

fn expand(template: &str, name: &str, ext: &str, n: i64, pad: u8, date: &str) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            out.push_str(&rest[start..]);
            break;
        };
        let token = &after[..end];
        out.push_str(&token_value(token, name, ext, n, pad, date));
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

fn token_value(token: &str, name: &str, ext: &str, n: i64, pad: u8, date: &str) -> String {
    if token == "name" {
        name.to_owned()
    } else if token == "ext" {
        ext.to_owned()
    } else if token == "date" {
        date.to_owned()
    } else if token == "n" {
        pad_num(n, pad)
    } else if let Some(width) = token.strip_prefix("n:") {
        let width = width.parse::<u8>().unwrap_or(pad).min(8);
        pad_num(n, width)
    } else {
        format!("{{{token}}}")
    }
}

fn skip_taken(
    plan: &Plan,
    items: &[Source],
    existing: &HashSet<String>,
    today: i64,
    rows: &mut [Row],
) {
    let mut used: HashSet<String> = HashSet::new();
    let mut seq = 0i64;
    for (ix, item) in items.iter().enumerate() {
        let mut tries = 0u32;
        loop {
            let n = plan.start.saturating_add(plan.step.saturating_mul(seq));
            let name = render(plan, item, n, today);
            let key = name.to_lowercase();
            let own = key == item.name.to_lowercase();
            let outside = !own && existing.contains(&key) && !vacated(items, rows, &key);
            let again = used.contains(&key);
            if !outside && !again {
                rows[ix].new_name = name;
                rows[ix].changed = rows[ix].new_name != item.name;
                used.insert(key);
                seq += 1;
                break;
            }
            tries += 1;
            seq += 1;
            if tries > 1000 {
                rows[ix].new_name = name;
                rows[ix].changed = rows[ix].new_name != item.name;
                used.insert(key);
                break;
            }
        }
    }
}

fn vacated(items: &[Source], rows: &[Row], key: &str) -> bool {
    items
        .iter()
        .zip(rows.iter())
        .any(|(item, row)| item.name.to_lowercase() == key && row.new_name.to_lowercase() != key)
}

fn mark_clashes(rows: &mut [Row], existing: &HashSet<String>) {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for row in rows.iter().filter(|row| row.changed) {
        *counts.entry(row.new_name.to_lowercase()).or_default() += 1;
    }
    for row in rows.iter_mut() {
        let key = row.new_name.to_lowercase();
        row.issue = name_issue(&row.new_name).or_else(|| {
            (row.changed && counts.get(&key).copied().unwrap_or(0) > 1).then_some(Issue::Duplicate)
        });
    }
    mark_cycles(rows);
    // A name is free only when its owner will actually be renamed. That can cascade.
    loop {
        let leaving: HashSet<String> = rows
            .iter()
            .filter(|row| {
                row.issue.is_none() && row.new_name.to_lowercase() != row.old_name.to_lowercase()
            })
            .map(|row| row.old_name.to_lowercase())
            .collect();
        let mut progressed = false;
        for row in rows.iter_mut() {
            if row.issue.is_some() {
                continue;
            }
            let key = row.new_name.to_lowercase();
            if existing.contains(&key)
                && key != row.old_name.to_lowercase()
                && !leaving.contains(&key)
            {
                row.issue = Some(Issue::Exists);
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }
}

fn mark_cycles(rows: &mut [Row]) {
    let old_of: HashMap<String, usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.changed)
        .map(|(ix, row)| (row.old_name.to_lowercase(), ix))
        .collect();
    let mut color = vec![0u8; rows.len()];
    for start in 0..rows.len() {
        if color[start] != 0 || !rows[start].changed {
            continue;
        }
        let mut at = start;
        loop {
            color[at] = 1;
            let next = old_of.get(&rows[at].new_name.to_lowercase()).copied();
            let Some(next) = next else {
                break;
            };
            if next == at {
                break;
            }
            if color[next] == 1 {
                let mut walk = next;
                loop {
                    if rows[walk].issue.is_none() {
                        rows[walk].issue = Some(Issue::Cycle);
                    }
                    let Some(step) = old_of.get(&rows[walk].new_name.to_lowercase()).copied()
                    else {
                        break;
                    };
                    if step == next {
                        if rows[step].issue.is_none() {
                            rows[step].issue = Some(Issue::Cycle);
                        }
                        break;
                    }
                    walk = step;
                }
                break;
            }
            if color[next] == 2 {
                break;
            }
            at = next;
        }
        let mut at = start;
        loop {
            if color[at] == 2 {
                break;
            }
            color[at] = 2;
            let Some(next) = old_of.get(&rows[at].new_name.to_lowercase()).copied() else {
                break;
            };
            at = next;
        }
    }
}

fn name_issue(name: &str) -> Option<Issue> {
    if name.is_empty() || name == "." || name == ".." {
        return Some(Issue::Empty);
    }
    if name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c)) {
        return Some(Issue::Invalid);
    }
    if name.ends_with([' ', '.']) {
        return Some(Issue::Trailing);
    }
    if name.encode_utf16().count() > 255 {
        return Some(Issue::TooLong);
    }
    let base = name.split('.').next().unwrap_or(name);
    if reserved(base) {
        return Some(Issue::Reserved);
    }
    None
}

fn reserved(base: &str) -> bool {
    let upper = base.to_ascii_uppercase();
    matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.as_bytes()[3].is_ascii_digit()
            && upper.as_bytes()[3] != b'0')
}

/// Names that can be written. The current owner of a name leaves before anyone else takes it.
pub(crate) fn applicable(rows: &[Row]) -> Vec<(String, String)> {
    let ready: Vec<&Row> = rows
        .iter()
        .filter(|row| row.changed && row.issue.is_none())
        .collect();
    let index: HashMap<String, usize> = ready
        .iter()
        .enumerate()
        .map(|(ix, row)| (row.old_name.to_lowercase(), ix))
        .collect();
    let mut waiting_on = vec![0usize; ready.len()];
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); ready.len()];
    for (ix, row) in ready.iter().enumerate() {
        let Some(&owner) = index.get(&row.new_name.to_lowercase()) else {
            continue;
        };
        if owner == ix {
            continue;
        }
        next[owner].push(ix);
        waiting_on[ix] += 1;
    }
    let mut free: Vec<usize> = waiting_on
        .iter()
        .enumerate()
        .filter(|(_, count)| **count == 0)
        .map(|(ix, _)| ix)
        .collect();
    let mut at = 0;
    let mut order = Vec::with_capacity(ready.len());
    while at < free.len() {
        let ix = free[at];
        at += 1;
        order.push(ix);
        for child in next[ix].drain(..) {
            waiting_on[child] -= 1;
            if waiting_on[child] == 0 {
                free.push(child);
            }
        }
    }
    order
        .into_iter()
        .map(|ix| (ready[ix].old_name.clone(), ready[ix].new_name.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> Source {
        Source {
            name: name.into(),
            is_dir: false,
            modified: Some(1_700_000_000),
        }
    }

    #[test]
    fn a_template_keeps_the_extension_and_numbers_in_list_order() {
        let plan = Plan {
            template: "{name} ({n})".into(),
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("a.txt"), file("b.txt")], &HashSet::new(), 0);
        assert_eq!(rows[0].new_name, "a (1).txt");
        assert_eq!(rows[1].new_name, "b (2).txt");
        assert!(rows.iter().all(|row| row.issue.is_none()));
    }

    #[test]
    fn a_taken_number_steps_forward_when_asked() {
        let plan = Plan {
            template: "{n}".into(),
            ..Plan::default()
        };
        let mut existing = HashSet::new();
        existing.insert("1.txt".into());
        let rows = preview(&plan, &[file("a.txt")], &existing, 0);
        assert_eq!(rows[0].new_name, "2.txt");
        assert!(rows[0].issue.is_none());
    }

    #[test]
    fn two_items_that_trade_names_are_a_cycle() {
        let mut rows = vec![
            Row {
                old_name: "a.txt".into(),
                new_name: "b.txt".into(),
                issue: None,
                changed: true,
            },
            Row {
                old_name: "b.txt".into(),
                new_name: "a.txt".into(),
                issue: None,
                changed: true,
            },
        ];
        let existing = HashSet::new();
        mark_clashes(&mut rows, &existing);
        assert_eq!(rows[0].issue, Some(Issue::Cycle));
        assert_eq!(rows[1].issue, Some(Issue::Cycle));
    }

    #[test]
    fn a_name_with_a_bar_is_invalid_and_a_duplicate_is_reported() {
        let plan = Plan {
            template: "a|b".into(),
            keep_ext: false,
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("a.txt")], &HashSet::new(), 0);
        assert_eq!(rows[0].issue, Some(Issue::Invalid));

        let plan = Plan {
            template: "same".into(),
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("a.txt"), file("b.txt")], &HashSet::new(), 0);
        assert!(rows.iter().all(|row| row.issue == Some(Issue::Duplicate)));
    }

    #[test]
    fn a_template_that_names_the_extension_does_not_add_it_twice() {
        let plan = Plan {
            template: "{name}.{ext}".into(),
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("a.txt")], &HashSet::new(), 0);
        assert_eq!(rows[0].new_name, "a.txt");
    }

    #[test]
    fn turning_keep_ext_off_drops_the_extension() {
        let plan = Plan {
            keep_ext: false,
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("a.txt")], &HashSet::new(), 0);
        assert_eq!(rows[0].new_name, "a");
        assert!(rows[0].changed);
    }

    #[test]
    fn a_name_already_in_the_folder_is_blocked() {
        let plan = Plan {
            template: "taken".into(),
            ..Plan::default()
        };
        let mut existing = HashSet::new();
        existing.insert("taken.txt".into());
        let rows = preview(&plan, &[file("a.txt")], &existing, 0);
        assert_eq!(rows[0].issue, Some(Issue::Exists));
    }

    #[test]
    fn an_invalid_owner_does_not_give_its_name_away() {
        let mut rows = vec![
            Row {
                old_name: "a.txt".into(),
                new_name: "b.txt".into(),
                issue: None,
                changed: true,
            },
            Row {
                old_name: "b.txt".into(),
                new_name: "bad|name".into(),
                issue: None,
                changed: true,
            },
        ];
        let mut existing = HashSet::new();
        existing.insert("a.txt".into());
        existing.insert("b.txt".into());
        mark_clashes(&mut rows, &existing);
        assert_eq!(rows[1].issue, Some(Issue::Invalid));
        assert_eq!(rows[0].issue, Some(Issue::Exists));
    }

    #[test]
    fn a_chain_renames_the_owner_before_anyone_takes_the_name() {
        let rows = vec![
            Row {
                old_name: "a.txt".into(),
                new_name: "b.txt".into(),
                issue: None,
                changed: true,
            },
            Row {
                old_name: "b.txt".into(),
                new_name: "c.txt".into(),
                issue: None,
                changed: true,
            },
        ];
        assert_eq!(
            applicable(&rows),
            vec![
                ("b.txt".into(), "c.txt".into()),
                ("a.txt".into(), "b.txt".into()),
            ]
        );
    }

    #[test]
    fn find_and_replace_ignores_case_unless_asked() {
        let plan = Plan {
            find: "Photo".into(),
            replace: "그림".into(),
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("photo 1.txt")], &HashSet::new(), 0);
        assert_eq!(rows[0].new_name, "그림 1.txt");
    }
    fn dir(name: &str) -> Source {
        Source {
            name: name.into(),
            is_dir: true,
            modified: Some(1_700_000_000),
        }
    }

    fn names(rows: &[Row]) -> Vec<&str> {
        rows.iter().map(|row| row.new_name.as_str()).collect()
    }

    #[test]
    fn the_number_switch_works_with_the_default_name_template() {
        // {name} starts with "{n" but is not a number token.
        assert!(!has_number_token("{name}"));
        assert!(has_number_token("{name} ({n})"));
        assert!(has_number_token("{n:3}"));
        let plan = Plan {
            number: true,
            pad: 3,
            ..Plan::default()
        };
        let rows = preview(
            &plan,
            &[file("사진.jpg"), file("사진2.jpg")],
            &HashSet::new(),
            0,
        );
        assert_eq!(names(&rows), ["사진001.jpg", "사진2002.jpg"]);
        let plan = Plan {
            number: true,
            where_num: NumberWhere::Prefix,
            start: 10,
            step: 5,
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("a.txt"), file("b.txt")], &HashSet::new(), 0);
        assert_eq!(names(&rows), ["10a.txt", "15b.txt"]);
    }

    #[test]
    fn numbering_already_correct_names_stay_put() {
        let plan = Plan {
            template: "{n}".into(),
            ..Plan::default()
        };
        let existing: HashSet<String> = ["1.txt".into(), "2.txt".into()].into();
        let rows = preview(&plan, &[file("1.txt"), file("2.txt")], &existing, 0);
        assert_eq!(names(&rows), ["1.txt", "2.txt"]);
        assert!(rows.iter().all(|row| !row.changed && row.issue.is_none()));
        assert!(applicable(&rows).is_empty());
    }

    #[test]
    fn find_replace_case_and_extension_scenarios() {
        // Korean/Japanese names, case-insensitive find, extension kept.
        let plan = Plan {
            find: "IMG".into(),
            replace: "사진".into(),
            ..Plan::default()
        };
        let rows = preview(
            &plan,
            &[file("img_会議.jpg"), file("IMG_旅行.png")],
            &HashSet::new(),
            0,
        );
        assert_eq!(names(&rows), ["사진_会議.jpg", "사진_旅行.png"]);
        // Case-sensitive find leaves the other case alone.
        let plan = Plan {
            find: "IMG".into(),
            replace: "x".into(),
            case_sensitive: true,
            ..Plan::default()
        };
        let rows = preview(
            &plan,
            &[file("img.txt"), file("IMG.txt")],
            &HashSet::new(),
            0,
        );
        assert_eq!(names(&rows), ["img.txt", "x.txt"]);
        // Extension change through the template, and dropping it.
        let plan = Plan {
            template: "{name}.md".into(),
            keep_ext: false,
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("メモ.txt")], &HashSet::new(), 0);
        assert_eq!(names(&rows), ["メモ.md"]);
        // Multi-dot names keep only the last extension; case mode touches the stem.
        let plan = Plan {
            case_mode: CaseMode::Upper,
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("archive.tar.gz")], &HashSet::new(), 0);
        assert_eq!(names(&rows), ["ARCHIVE.TAR.gz"]);
        // {name}.{ext} on a folder or extensionless file gains no trailing dot.
        let plan = Plan {
            template: "{name}.{ext}".into(),
            ..Plan::default()
        };
        let rows = preview(
            &plan,
            &[dir("フォルダ.v1"), file("README")],
            &HashSet::new(),
            0,
        );
        assert_eq!(names(&rows), ["フォルダ.v1", "README"]);
        assert!(rows.iter().all(|row| row.issue.is_none()));
    }

    #[test]
    fn collisions_duplicates_and_problem_rows_are_excluded_from_apply() {
        // One row collides with an unselected file, one is fine: only the fine one applies.
        let plan = Plan {
            template: "{name}-new".into(),
            ..Plan::default()
        };
        let existing: HashSet<String> = ["a-new.txt".into()].into();
        let rows = preview(&plan, &[file("a.txt"), file("b.txt")], &existing, 0);
        assert_eq!(rows[0].issue, Some(Issue::Exists));
        assert_eq!(
            applicable(&rows),
            vec![("b.txt".into(), "b-new.txt".into())]
        );
        // Renaming onto an unchanged selected file blocks the mover, not the owner.
        let plan = Plan {
            find: "a".into(),
            replace: "b".into(),
            ..Plan::default()
        };
        let existing: HashSet<String> = ["a.txt".into(), "b.txt".into()].into();
        let rows = preview(&plan, &[file("a.txt"), file("b.txt")], &existing, 0);
        assert_eq!(rows[0].issue, Some(Issue::Exists));
        assert_eq!(rows[1].issue, None);
        // Reserved, trailing, empty and over-long (UTF-16) names are problems.
        for (template, issue) in [
            ("CON", Issue::Reserved),
            ("name ", Issue::Trailing),
            ("", Issue::Empty),
        ] {
            let plan = Plan {
                template: template.into(),
                keep_ext: false,
                ..Plan::default()
            };
            let rows = preview(&plan, &[file("a.txt")], &HashSet::new(), 0);
            assert_eq!(rows[0].issue, Some(issue), "{template:?}");
        }
        let plan = Plan {
            template: "😀".repeat(200),
            keep_ext: false,
            ..Plan::default()
        };
        let rows = preview(&plan, &[file("a.txt")], &HashSet::new(), 0);
        assert_eq!(rows[0].issue, Some(Issue::TooLong));
        // Case-only rename is applicable.
        let plan = Plan {
            case_mode: CaseMode::Upper,
            ..Plan::default()
        };
        let existing: HashSet<String> = ["a.txt".into()].into();
        let rows = preview(&plan, &[file("a.txt")], &existing, 0);
        assert_eq!(applicable(&rows), vec![("a.txt".into(), "A.txt".into())]);
    }

    #[test]
    fn folders_many_files_and_a_real_filesystem_apply() {
        // Folders rename like files, dots in folder names are part of the name.
        let plan = Plan {
            template: "{date}_{name}".into(),
            ..Plan::default()
        };
        let rows = preview(
            &plan,
            &[dir("프로젝트.v2"), file("회의록.docx")],
            &HashSet::new(),
            0,
        );
        assert_eq!(
            names(&rows),
            ["2023-11-14_프로젝트.v2", "2023-11-14_회의록.docx"]
        );
        // Many files number without duplicates.
        let items: Vec<Source> = (0..2000).map(|i| file(&format!("f{i}.txt"))).collect();
        let plan = Plan {
            template: "사진{n:4}".into(),
            ..Plan::default()
        };
        let rows = preview(&plan, &items, &HashSet::new(), 0);
        assert_eq!(rows[1999].new_name, "사진2000.txt");
        assert!(rows.iter().all(|row| row.issue.is_none()));
        // Apply the applicable pairs to a real folder, in order, like the shell engine does.
        let root = std::env::temp_dir().join(format!("tetra-rename-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("폴더")).unwrap();
        for name in ["a.txt", "b.txt", "사진.jpg"] {
            std::fs::write(root.join(name), name).unwrap();
        }
        let items = [file("a.txt"), file("b.txt"), file("사진.jpg"), dir("폴더")];
        let existing: HashSet<String> = [
            "a.txt".into(),
            "b.txt".into(),
            "사진.jpg".into(),
            "폴더".into(),
        ]
        .into();
        let plan = Plan {
            template: "{n:2}_{name}".into(),
            ..Plan::default()
        };
        let rows = preview(&plan, &items, &existing, 0);
        for (old, new) in applicable(&rows) {
            std::fs::rename(root.join(&old), root.join(&new)).unwrap();
        }
        let mut got: Vec<String> = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        got.sort();
        assert_eq!(got, ["01_a.txt", "02_b.txt", "03_사진.jpg", "04_폴더"]);
        // Contents survive the rename.
        assert_eq!(
            std::fs::read_to_string(root.join("03_사진.jpg")).unwrap(),
            "사진.jpg"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
