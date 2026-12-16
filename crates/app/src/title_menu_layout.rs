//! The title bar menu as the user arranged it: which buttons show, and in what order.
//!
//! Every button can move, leave the row, or come back from the palette. A separator (`"|"`) may
//! appear any number of times. An empty stored list is the built-in row. Unknown keys are
//! skipped. A command is kept once: the first copy stays.

use rust_i18n::t;

use crate::assets::Icon;
use crate::key_reorder::KeyMove;

/// A button the title bar menu can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum TitleCmd {
    NewFolder,
    NewFile,
    Paste,
    Cut,
    Copy,
    Rename,
    Delete,
    Sort,
    View,
    Sync,
    Compare,
    Preview,
    SplitRight,
    SplitBelow,
    CopyPath,
    Properties,
    Terminal,
    TerminalAdmin,
    ShowHidden,
    Undo,
    Redo,
    TabColor,
    DuplicateTab,
    FolderTree,
    Basket,
    FolderWatch,
    GroupBy,
}

/// One place on the row: a button, or a separator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TitleItem {
    Cmd(TitleCmd),
    Separator,
}

/// Commands that are not on the built-in row, in the order the editor lists them after those.
const PALETTE: [TitleCmd; 12] = [
    TitleCmd::Sync,
    TitleCmd::Compare,
    TitleCmd::Properties,
    TitleCmd::TerminalAdmin,
    TitleCmd::ShowHidden,
    TitleCmd::Undo,
    TitleCmd::Redo,
    TitleCmd::TabColor,
    TitleCmd::DuplicateTab,
    TitleCmd::Basket,
    TitleCmd::FolderWatch,
    TitleCmd::GroupBy,
];

impl TitleCmd {
    /// Its stable settings key.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::NewFolder => "new_folder",
            Self::NewFile => "new_file",
            Self::Paste => "paste",
            Self::Cut => "cut",
            Self::Copy => "copy",
            Self::Rename => "rename",
            Self::Delete => "delete",
            Self::Sort => "sort",
            Self::View => "view",
            Self::Sync => "sync",
            Self::Compare => "compare",
            Self::Preview => "preview",
            Self::SplitRight => "split_right",
            Self::SplitBelow => "split_below",
            Self::CopyPath => "copy_path",
            Self::Properties => "properties",
            Self::Terminal => "terminal",
            Self::TerminalAdmin => "terminal_admin",
            Self::ShowHidden => "show_hidden",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::TabColor => "tab_color",
            Self::DuplicateTab => "duplicate_tab",
            Self::FolderTree => "folder_tree",
            Self::Basket => "basket",
            Self::FolderWatch => "folder_watch",
            Self::GroupBy => "group_by",
        }
    }

    /// The command registry id, when the button runs a registered command.
    pub(crate) const fn command_id(self) -> Option<&'static str> {
        match self {
            Self::NewFolder => Some("new_folder"),
            Self::NewFile => Some("new_file"),
            Self::Paste => Some("paste"),
            Self::Cut => Some("cut"),
            Self::Copy => Some("copy"),
            Self::Rename => Some("rename"),
            Self::Delete => Some("delete"),
            Self::Sync => Some("toggle_sync_browsing"),
            Self::Compare => Some("compare_folders"),
            Self::CopyPath => Some("copy_as_path"),
            Self::ShowHidden => Some("toggle_hidden"),
            Self::Undo => Some("undo"),
            Self::Redo => Some("redo"),
            Self::Terminal => Some("open_terminal"),
            Self::TerminalAdmin => Some("open_terminal_admin"),
            Self::DuplicateTab => Some("duplicate_tab"),
            Self::FolderTree => Some("toggle_folder_tree"),
            Self::Basket => Some("open_basket"),
            Self::FolderWatch => Some("folder_watch"),
            Self::Properties => Some("properties"),
            Self::Sort
            | Self::View
            | Self::Preview
            | Self::SplitRight
            | Self::SplitBelow
            | Self::GroupBy
            | Self::TabColor => None,
        }
    }

    /// The button's id on the title bar. Stable, so tests and the focus ring keep finding it.
    pub(crate) const fn button_id(self) -> &'static str {
        match self {
            Self::NewFolder => "menu-new-folder",
            Self::NewFile => "menu-new-file",
            Self::Paste => "menu-paste",
            Self::Cut => "menu-cut",
            Self::Copy => "menu-copy",
            Self::Rename => "menu-rename",
            Self::Delete => "menu-delete",
            Self::Sort => "sort-options",
            Self::View => "view-options",
            Self::Sync => "toggle-sync",
            Self::Compare => "toggle-compare",
            Self::Preview => "toggle-preview",
            Self::SplitRight => "toggle-split",
            Self::SplitBelow => "split-below",
            Self::CopyPath => "menu-copy-path",
            Self::Properties => "menu-properties",
            Self::Terminal => "menu-terminal",
            Self::TerminalAdmin => "menu-terminal-admin",
            Self::ShowHidden => "menu-show-hidden",
            Self::Undo => "menu-undo",
            Self::Redo => "menu-redo",
            Self::TabColor => "menu-tab-color",
            Self::DuplicateTab => "menu-duplicate-tab",
            Self::FolderTree => "toggle-folder-tree",
            Self::Basket => "menu-basket",
            Self::FolderWatch => "menu-folder-watch",
            Self::GroupBy => "menu-group-by",
        }
    }

    /// The same button in the layout editor, so it does not repeat the title bar's id.
    pub(crate) const fn editor_id(self) -> &'static str {
        match self {
            Self::NewFolder => "toolbar-item-new-folder",
            Self::NewFile => "toolbar-item-new-file",
            Self::Paste => "toolbar-item-paste",
            Self::Cut => "toolbar-item-cut",
            Self::Copy => "toolbar-item-copy",
            Self::Rename => "toolbar-item-rename",
            Self::Delete => "toolbar-item-delete",
            Self::Sort => "toolbar-item-sort",
            Self::View => "toolbar-item-view",
            Self::Sync => "toolbar-item-sync",
            Self::Compare => "toolbar-item-compare",
            Self::Preview => "toolbar-item-preview",
            Self::SplitRight => "toolbar-item-split-right",
            Self::SplitBelow => "toolbar-item-split-below",
            Self::CopyPath => "toolbar-item-copy-path",
            Self::Properties => "toolbar-item-properties",
            Self::Terminal => "toolbar-item-terminal",
            Self::TerminalAdmin => "toolbar-item-terminal-admin",
            Self::ShowHidden => "toolbar-item-show-hidden",
            Self::Undo => "toolbar-item-undo",
            Self::Redo => "toolbar-item-redo",
            Self::TabColor => "toolbar-item-tab-color",
            Self::DuplicateTab => "toolbar-item-duplicate-tab",
            Self::FolderTree => "toolbar-item-folder-tree",
            Self::Basket => "toolbar-item-basket",
            Self::FolderWatch => "toolbar-item-folder-watch",
            Self::GroupBy => "toolbar-item-group-by",
        }
    }

    /// The same button's card in the editor's palette. Every command has one: a built-in
    /// button taken off the row is offered back there.
    pub(crate) const fn palette_id(self) -> &'static str {
        match self {
            Self::NewFolder => "toolbar-add-new-folder",
            Self::NewFile => "toolbar-add-new-file",
            Self::Paste => "toolbar-add-paste",
            Self::Cut => "toolbar-add-cut",
            Self::Copy => "toolbar-add-copy",
            Self::Rename => "toolbar-add-rename",
            Self::Delete => "toolbar-add-delete",
            Self::Sort => "toolbar-add-sort",
            Self::View => "toolbar-add-view",
            Self::Sync => "toolbar-add-sync",
            Self::Compare => "toolbar-add-compare",
            Self::Preview => "toolbar-add-preview",
            Self::SplitRight => "toolbar-add-split-right",
            Self::SplitBelow => "toolbar-add-split-below",
            Self::CopyPath => "toolbar-add-copy-path",
            Self::Properties => "toolbar-add-properties",
            Self::Terminal => "toolbar-add-terminal",
            Self::TerminalAdmin => "toolbar-add-terminal-admin",
            Self::ShowHidden => "toolbar-add-show-hidden",
            Self::Undo => "toolbar-add-undo",
            Self::Redo => "toolbar-add-redo",
            Self::TabColor => "toolbar-add-tab-color",
            Self::DuplicateTab => "toolbar-add-duplicate-tab",
            Self::FolderTree => "toolbar-add-folder-tree",
            Self::Basket => "toolbar-add-basket",
            Self::FolderWatch => "toolbar-add-folder-watch",
            Self::GroupBy => "toolbar-add-group-by",
        }
    }

    pub(crate) fn label(self) -> std::borrow::Cow<'static, str> {
        match self {
            Self::NewFolder => t!("ctx.new_folder"),
            Self::NewFile => t!("toolbar.new_file"),
            Self::Paste => t!("ctx.paste"),
            Self::Cut => t!("sel.cut"),
            Self::Copy => t!("sel.copy"),
            Self::Rename => t!("sel.rename"),
            Self::Delete => t!("sel.delete"),
            Self::Sort => t!("view.sort"),
            Self::View => t!("view.options"),
            Self::Sync => t!("compare.sync_tip"),
            Self::Compare => t!("compare.compare_tip"),
            Self::Preview => t!("ctx.preview"),
            Self::SplitRight => t!("ctx.split_right"),
            Self::SplitBelow => t!("pane.open_below"),
            Self::CopyPath => t!("menu.copy_as_path"),
            Self::Properties => t!("menu.properties"),
            Self::Terminal => t!("menu.open_terminal"),
            Self::TerminalAdmin => t!("menu.open_terminal_admin"),
            Self::ShowHidden => t!("toolbar.show_hidden"),
            Self::Undo => t!("cmd.undo"),
            Self::Redo => t!("cmd.redo"),
            Self::TabColor => t!("toolbar.tab_color"),
            Self::DuplicateTab => t!("sidebar.duplicate_tab"),
            Self::FolderTree => t!("settings.show_folder_tree"),
            Self::Basket => t!("basket.open"),
            Self::FolderWatch => t!("cmd.folder_watch"),
            Self::GroupBy => t!("menu.group_by"),
        }
    }

    /// The icon on the editor's card. The live View button uses the current view's icon instead.
    pub(crate) const fn icon(self) -> Icon {
        match self {
            Self::NewFolder => Icon::FolderPlus,
            Self::NewFile => Icon::FileNew,
            Self::Paste => Icon::Paste,
            Self::Cut => Icon::Cut,
            Self::Copy => Icon::Copy,
            Self::Rename => Icon::Rename,
            Self::Delete => Icon::Trash,
            Self::Sort => Icon::Sort,
            Self::View => Icon::ViewList,
            Self::Sync => Icon::Link,
            Self::Compare => Icon::Compare,
            Self::Preview => Icon::Preview,
            Self::SplitRight => Icon::ArrowRight,
            Self::SplitBelow => Icon::ArrowDown,
            Self::CopyPath => Icon::CopyPath,
            Self::Properties => Icon::Info,
            Self::Terminal => Icon::Terminal,
            Self::TerminalAdmin => Icon::UacShield,
            Self::ShowHidden => Icon::EyeOff,
            Self::Undo => Icon::Undo,
            Self::Redo => Icon::Redo,
            Self::TabColor => Icon::Accent,
            Self::DuplicateTab => Icon::TabNew,
            Self::FolderTree => Icon::Subfolders,
            Self::Basket => Icon::Shelf,
            Self::FolderWatch => Icon::Clock,
            Self::GroupBy => Icon::Stack,
        }
    }

    fn parse(key: &str) -> Option<Self> {
        Some(match key {
            "new_folder" => Self::NewFolder,
            "new_file" => Self::NewFile,
            "paste" => Self::Paste,
            "cut" => Self::Cut,
            "copy" => Self::Copy,
            "rename" => Self::Rename,
            "delete" => Self::Delete,
            "sort" => Self::Sort,
            "view" => Self::View,
            "sync" => Self::Sync,
            "compare" => Self::Compare,
            "preview" => Self::Preview,
            "split_right" => Self::SplitRight,
            "split_below" => Self::SplitBelow,
            "copy_path" => Self::CopyPath,
            "properties" => Self::Properties,
            "terminal" => Self::Terminal,
            "terminal_admin" => Self::TerminalAdmin,
            "show_hidden" => Self::ShowHidden,
            "undo" => Self::Undo,
            "redo" => Self::Redo,
            "tab_color" => Self::TabColor,
            "duplicate_tab" => Self::DuplicateTab,
            "folder_tree" => Self::FolderTree,
            "basket" => Self::Basket,
            "folder_watch" => Self::FolderWatch,
            "group_by" => Self::GroupBy,
            _ => return None,
        })
    }
}

impl TitleItem {
    fn parse(key: &str) -> Option<Self> {
        if key == "|" {
            Some(Self::Separator)
        } else {
            TitleCmd::parse(key).map(Self::Cmd)
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::Cmd(cmd) => cmd.key(),
            Self::Separator => "|",
        }
    }
}

/// The built-in row.
pub(crate) fn default_items() -> Vec<TitleItem> {
    use TitleCmd::{
        Copy, CopyPath, Cut, Delete, FolderTree, NewFile, NewFolder, Paste, Preview, Rename, Sort,
        SplitBelow, SplitRight, Terminal, View,
    };
    use TitleItem::{Cmd, Separator};
    vec![
        Cmd(NewFolder),
        Cmd(NewFile),
        Separator,
        Cmd(Copy),
        Cmd(Paste),
        Cmd(Cut),
        Cmd(Rename),
        Cmd(Delete),
        Cmd(CopyPath),
        Cmd(Terminal),
        Separator,
        Cmd(Sort),
        Cmd(View),
        Cmd(FolderTree),
        Cmd(Preview),
        Separator,
        Cmd(SplitRight),
        Cmd(SplitBelow),
    ]
}

/// The row for a stored list. Empty is the built-in row. Unknown keys are skipped.
pub(crate) fn resolve(stored: &[String]) -> Vec<TitleItem> {
    if stored.is_empty() {
        return default_items();
    }
    let parsed = stored
        .iter()
        .filter_map(|key| TitleItem::parse(key))
        .collect();
    normalize(parsed)
}

/// What to write. Empty when `items` is the built-in row.
pub(crate) fn store_keys(items: &[TitleItem]) -> Vec<String> {
    let items = normalize(items.to_vec());
    if items == default_items() {
        Vec::new()
    } else {
        items.iter().map(|item| item.key().to_owned()).collect()
    }
}

/// `stored` as it should be kept: normalized, and empty when that is the built-in row.
pub(crate) fn canonical(stored: &[String]) -> Vec<String> {
    if stored.is_empty() {
        return Vec::new();
    }
    store_keys(&resolve(stored))
}

/// Drops duplicate commands (the first stays).
fn normalize(mut items: Vec<TitleItem>) -> Vec<TitleItem> {
    let mut seen = Vec::new();
    items.retain(|item| match item {
        TitleItem::Separator => true,
        TitleItem::Cmd(cmd) => {
            if seen.contains(cmd) {
                false
            } else {
                seen.push(*cmd);
                true
            }
        }
    });
    items
}

/// Commands the palette offers: anything not already on the row. Built-in buttons come first, in
/// the built-in order, then the rest. A separator is always offered.
pub(crate) fn palette(shown: &[TitleItem]) -> Vec<TitleCmd> {
    let mut out = Vec::new();
    for item in default_items() {
        if let TitleItem::Cmd(cmd) = item
            && !shown.contains(&TitleItem::Cmd(cmd))
        {
            out.push(cmd);
        }
    }
    for cmd in PALETTE {
        if !shown.contains(&TitleItem::Cmd(cmd)) {
            out.push(cmd);
        }
    }
    out
}

/// The row as it is drawn: no separator at either end, and a run of separators becomes one.
pub(crate) fn collapse(items: &[TitleItem]) -> Vec<TitleItem> {
    let mut out = Vec::new();
    for item in items {
        match item {
            TitleItem::Separator => {
                if out.is_empty() || matches!(out.last(), Some(TitleItem::Separator)) {
                    continue;
                }
                out.push(TitleItem::Separator);
            }
            TitleItem::Cmd(cmd) => out.push(TitleItem::Cmd(*cmd)),
        }
    }
    if matches!(out.last(), Some(TitleItem::Separator)) {
        out.pop();
    }
    out
}

/// Moves the item at `from` one step, or to an end. `None` when it cannot move that way.
/// The returned index is where it sits afterwards.
pub(crate) fn shift(items: &mut Vec<TitleItem>, from: usize, to: KeyMove) -> Option<usize> {
    let dest = crate::key_reorder::target(from, items.len(), to)?;
    let item = items.remove(from);
    items.insert(dest, item);
    Some(dest)
}

/// Moves the item at `from` to the slot `to` had before the move. `to == len` appends.
/// Dropping on a later card inserts before that card, the same index a new button uses.
pub(crate) fn move_to(items: &mut Vec<TitleItem>, from: usize, to: usize) -> bool {
    if from >= items.len() || to > items.len() {
        return false;
    }
    let item = items.remove(from);
    let dest = if from < to { to - 1 } else { to };
    if dest == from {
        items.insert(from, item);
        return false;
    }
    items.insert(dest, item);
    true
}

/// Takes the item at `index` off the row.
pub(crate) fn remove_at(items: &mut Vec<TitleItem>, index: usize) -> bool {
    if index >= items.len() {
        return false;
    }
    items.remove(index);
    true
}

/// Puts `cmd` at `at` (clamped to the end). A command already on the row is not added again.
pub(crate) fn insert_cmd(items: &mut Vec<TitleItem>, cmd: TitleCmd, at: usize) -> bool {
    if items.contains(&TitleItem::Cmd(cmd)) {
        return false;
    }
    let at = at.min(items.len());
    items.insert(at, TitleItem::Cmd(cmd));
    true
}

/// Puts a separator at `at` (clamped to the end). Any number of separators is allowed.
pub(crate) fn insert_sep(items: &mut Vec<TitleItem>, at: usize) {
    let at = at.min(items.len());
    items.insert(at, TitleItem::Separator);
}

/// The old pane bar (`pane_bar_order` resolved into its two segments, and `pane_bar_hidden`)
/// becomes the title menu. `peer` and `open` are dropped. `split` becomes the two split
/// buttons. Hidden keys stay off. The result is what to store (empty when it is the built-in
/// row).
pub(crate) fn migrate_pane_bar(
    actions: &[String],
    tools: &[String],
    hidden: &[String],
) -> Vec<String> {
    let hidden = |key: &str| hidden.iter().any(|k| k == key);
    let mut items = Vec::new();
    for key in actions {
        push_old(&mut items, key, hidden(key));
    }
    let tools_start = items.len();
    for key in tools {
        push_old(&mut items, key, hidden(key));
    }
    if tools_start > 0 && tools_start < items.len() {
        items.insert(tools_start, TitleItem::Separator);
    }
    store_keys(&items)
}

fn push_old(items: &mut Vec<TitleItem>, key: &str, hidden: bool) {
    if key == "peer" || key == "open" {
        return;
    }
    if key == "split" {
        if !hidden {
            items.push(TitleItem::Cmd(TitleCmd::SplitRight));
            items.push(TitleItem::Cmd(TitleCmd::SplitBelow));
        }
        return;
    }
    let Some(cmd) = TitleCmd::parse(key) else {
        return;
    };
    if hidden {
        return;
    }
    items.push(TitleItem::Cmd(cmd));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(items: &[TitleItem]) -> Vec<&str> {
        items.iter().map(|item| item.key()).collect()
    }

    #[test]
    fn the_admin_terminal_wears_the_whole_shield_not_its_blue_quarter() {
        // The whole shield as a one-color glyph; the blue quarter alone read as a bolt.
        assert_eq!(TitleCmd::TerminalAdmin.icon(), Icon::UacShield);
    }

    #[test]
    fn an_empty_list_is_the_built_in_row() {
        let row = resolve(&[]);
        assert_eq!(
            keys(&row),
            [
                "new_folder",
                "new_file",
                "|",
                "copy",
                "paste",
                "cut",
                "rename",
                "delete",
                "copy_path",
                "terminal",
                "|",
                "sort",
                "view",
                "folder_tree",
                "preview",
                "|",
                "split_right",
                "split_below",
            ]
        );
        assert!(store_keys(&row).is_empty());
    }

    #[test]
    fn a_button_can_be_removed_and_stays_off() {
        let mut row = resolve(&[]);
        let delete = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::Delete))
            .unwrap();
        assert!(remove_at(&mut row, delete));
        assert!(!row.contains(&TitleItem::Cmd(TitleCmd::Delete)));
        assert!(palette(&row).contains(&TitleCmd::Delete));

        let stored = [String::from("paste"), String::from("sort")];
        let row = resolve(&stored);
        assert!(row.contains(&TitleItem::Cmd(TitleCmd::Paste)));
        assert!(row.contains(&TitleItem::Cmd(TitleCmd::Sort)));
        assert!(!row.contains(&TitleItem::Cmd(TitleCmd::NewFolder)));
        assert!(!row.contains(&TitleItem::Cmd(TitleCmd::View)));
        assert!(palette(&row).contains(&TitleCmd::NewFolder));
    }

    #[test]
    fn reorder_is_what_gets_stored() {
        let mut row = resolve(&[]);
        let paste = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::Paste))
            .unwrap();
        assert!(move_to(&mut row, paste, 0));
        let stored = store_keys(&row);
        assert_eq!(stored.first().map(String::as_str), Some("paste"));
        assert_eq!(resolve(&stored), normalize(row));
    }

    #[test]
    fn a_drag_to_the_right_lands_before_the_card_it_was_dropped_on() {
        let mut row = resolve(&[]);
        let from = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::NewFolder))
            .unwrap();
        let onto = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::Paste))
            .unwrap();
        assert!(from < onto);
        assert!(move_to(&mut row, from, onto));
        let at = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::NewFolder))
            .unwrap();
        let paste = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::Paste))
            .unwrap();
        assert_eq!(at + 1, paste, "{:?}", keys(&row));
    }

    #[test]
    fn a_drag_to_the_end_appends() {
        let mut row = resolve(&[]);
        let end = row.len();
        assert!(move_to(&mut row, 0, end));
        assert_eq!(
            row.last().copied(),
            Some(TitleItem::Cmd(TitleCmd::NewFolder))
        );
    }

    #[test]
    fn the_palette_adds_and_removes() {
        let mut row = resolve(&[]);
        assert!(palette(&row).contains(&TitleCmd::Sync));
        assert!(
            !palette(&row).contains(&TitleCmd::Paste),
            "already on the row"
        );
        let end = row.len();
        assert!(insert_cmd(&mut row, TitleCmd::Sync, end));
        assert!(!palette(&row).contains(&TitleCmd::Sync));
        assert!(!insert_cmd(&mut row, TitleCmd::Sync, 0), "already on");
        let at = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::Sync))
            .unwrap();
        assert!(remove_at(&mut row, at));
        assert!(palette(&row).contains(&TitleCmd::Sync));
    }

    #[test]
    fn basket_watch_and_grouping_are_offered_by_the_palette() {
        // Not on the built-in row: the editor offers them, and stored keys bring them back.
        // A stored "new_text_file" from an older layout is skipped: New file covers it.
        let row = resolve(&[]);
        for cmd in [TitleCmd::Basket, TitleCmd::FolderWatch, TitleCmd::GroupBy] {
            assert!(!row.contains(&TitleItem::Cmd(cmd)));
            assert!(palette(&row).contains(&cmd), "{cmd:?}");
        }
        let row = resolve(&[
            String::from("basket"),
            String::from("folder_watch"),
            String::from("group_by"),
            String::from("new_text_file"),
        ]);
        assert_eq!(keys(&row), ["basket", "folder_watch", "group_by"]);
    }

    #[test]
    fn close_pane_is_not_a_toolbar_button() {
        // The × lives at the address bar's right end now: a stored "close_pane" from an
        // older layout is skipped, and the palette never offers it.
        let row = resolve(&[String::from("paste"), String::from("close_pane")]);
        assert_eq!(keys(&row), ["paste"]);
        assert!(
            palette(&row).iter().all(|cmd| cmd.key() != "close_pane"),
            "the editor must not offer Close pane"
        );
    }

    #[test]
    fn a_default_button_can_be_taken_off() {
        let mut row = resolve(&[]);
        let sort = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::Sort))
            .unwrap();
        assert!(remove_at(&mut row, sort));
        let again = resolve(&store_keys(&row));
        assert!(!again.contains(&TitleItem::Cmd(TitleCmd::Sort)));
        assert!(again.contains(&TitleItem::Cmd(TitleCmd::NewFile)));
    }

    #[test]
    fn reset_stores_nothing() {
        let mut row = resolve(&[String::from("undo")]);
        assert!(row.contains(&TitleItem::Cmd(TitleCmd::Undo)));
        row = default_items();
        assert!(store_keys(&row).is_empty());
        assert_eq!(resolve(&store_keys(&row)), default_items());
    }

    #[test]
    fn separators_collapse_at_the_ends_and_in_a_run() {
        let items = [
            TitleItem::Separator,
            TitleItem::Separator,
            TitleItem::Cmd(TitleCmd::Paste),
            TitleItem::Separator,
            TitleItem::Separator,
            TitleItem::Cmd(TitleCmd::Copy),
            TitleItem::Separator,
        ];
        assert_eq!(
            collapse(&items),
            [
                TitleItem::Cmd(TitleCmd::Paste),
                TitleItem::Separator,
                TitleItem::Cmd(TitleCmd::Copy),
            ]
        );
    }

    #[test]
    fn the_old_pane_bar_migrates_once() {
        // Order, a hidden optional, and the two keys the title bar dropped.
        let stored = migrate_pane_bar(
            &[
                "paste".into(),
                "new_folder".into(),
                "peer".into(),
                "open".into(),
                "cut".into(),
                "copy".into(),
                "rename".into(),
                "delete".into(),
            ],
            &[
                "sort".into(),
                "view".into(),
                "sync".into(),
                "compare".into(),
                "preview".into(),
                "split".into(),
            ],
            &["sort".into(), "cut".into(), "peer".into()],
        );
        let row = resolve(&stored);
        assert!(
            !row.iter()
                .any(|item| matches!(item, TitleItem::Cmd(cmd) if {
                    cmd.key() == "peer" || cmd.key() == "open" || cmd.key() == "split"
                }))
        );
        assert!(
            !row.contains(&TitleItem::Cmd(TitleCmd::Cut)),
            "a hidden button stays off"
        );
        assert!(
            !row.contains(&TitleItem::Cmd(TitleCmd::Sort)),
            "hidden stays off"
        );
        assert!(row.contains(&TitleItem::Cmd(TitleCmd::SplitRight)));
        assert!(row.contains(&TitleItem::Cmd(TitleCmd::SplitBelow)));
        assert!(
            !row.contains(&TitleItem::Cmd(TitleCmd::NewFile)),
            "the old bar had no New file button"
        );
        let right = row
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::SplitRight))
            .unwrap();
        assert_eq!(row[right + 1], TitleItem::Cmd(TitleCmd::SplitBelow));
    }

    #[test]
    fn a_hand_edit_drops_duplicates_and_unknown_keys() {
        let row = resolve(&[
            "delete".into(),
            "delete".into(),
            "bogus".into(),
            "paste".into(),
        ]);
        assert_eq!(
            row.iter()
                .filter(|item| **item == TitleItem::Cmd(TitleCmd::Delete))
                .count(),
            1
        );
        assert!(row.contains(&TitleItem::Cmd(TitleCmd::Paste)));
        assert!(!row.contains(&TitleItem::Cmd(TitleCmd::NewFolder)));
    }
}
