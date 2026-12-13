use gpui::{
    Action, App, KeyBinding, KeyBindingContextPredicate, Menu, MenuItem, actions,
};
use std::rc::Rc;
use vitro_core::{AppSettings, ShortcutAction};

actions!(
    vitro,
    [
        QuitApp,
        OpenSettings,
        NewTab,
        CloseTab,
        NextTab,
        PrevTab,
        NavigateBack,
        NavigateForward,
        NavigateParent,
        GoHome,
        GoDesktop,
        GoDocuments,
        GoDownloads,
        RefreshDirectory,
        FocusSearch,
        ToggleSidebar,
        ToggleInspector,
        ToggleFilters,
        ToggleHiddenFiles,
        TogglePinFolder,
        ToggleAppearance,
        QuickLookSelected,
        CopySelected,
        CopyCurrentDirPath,
        PasteClipboard,
        DuplicateSelected,
        CompressSelected,
        RevealInFinder,
        StartRename,
        TrashSelected,
        NewFolder,
        SelectNext,
        SelectPrev,
        SelectRowNext,
        SelectRowPrev,
        SelectFirst,
        SelectLast,
        SelectAll,
        OpenSelected,
        ViewGrid,
        ViewList,
        ViewColumn,
        ViewGallery,
        ViewSplit,
    ]
);

pub fn action_for(shortcut: ShortcutAction) -> Box<dyn Action> {
    match shortcut {
        ShortcutAction::NavigateBack => Box::new(NavigateBack),
        ShortcutAction::NavigateForward => Box::new(NavigateForward),
        ShortcutAction::NavigateParent => Box::new(NavigateParent),
        ShortcutAction::OpenSelected => Box::new(OpenSelected),
        ShortcutAction::GoHome => Box::new(GoHome),
        ShortcutAction::GoDesktop => Box::new(GoDesktop),
        ShortcutAction::GoDocuments => Box::new(GoDocuments),
        ShortcutAction::GoDownloads => Box::new(GoDownloads),
        ShortcutAction::RefreshDirectory => Box::new(RefreshDirectory),

        ShortcutAction::SelectRowNext => Box::new(SelectRowNext),
        ShortcutAction::SelectRowPrev => Box::new(SelectRowPrev),
        ShortcutAction::SelectNext => Box::new(SelectNext),
        ShortcutAction::SelectPrev => Box::new(SelectPrev),
        ShortcutAction::SelectFirst => Box::new(SelectFirst),
        ShortcutAction::SelectLast => Box::new(SelectLast),
        ShortcutAction::SelectAll => Box::new(SelectAll),
        ShortcutAction::NewTab => Box::new(NewTab),
        ShortcutAction::CloseTab => Box::new(CloseTab),
        ShortcutAction::NextTab => Box::new(NextTab),
        ShortcutAction::PrevTab => Box::new(PrevTab),

        ShortcutAction::QuickLookSelected => Box::new(QuickLookSelected),
        ShortcutAction::NewFolder => Box::new(NewFolder),
        ShortcutAction::StartRename => Box::new(StartRename),
        ShortcutAction::CopySelected => Box::new(CopySelected),
        ShortcutAction::CopyCurrentDirPath => Box::new(CopyCurrentDirPath),
        ShortcutAction::PasteClipboard => Box::new(PasteClipboard),
        ShortcutAction::DuplicateSelected => Box::new(DuplicateSelected),
        ShortcutAction::CompressSelected => Box::new(CompressSelected),
        ShortcutAction::RevealInFinder => Box::new(RevealInFinder),
        ShortcutAction::TrashSelected => Box::new(TrashSelected),

        ShortcutAction::FocusSearch => Box::new(FocusSearch),
        ShortcutAction::ViewGrid => Box::new(ViewGrid),
        ShortcutAction::ViewList => Box::new(ViewList),
        ShortcutAction::ViewColumn => Box::new(ViewColumn),
        ShortcutAction::ViewGallery => Box::new(ViewGallery),
        ShortcutAction::ToggleSidebar => Box::new(ToggleSidebar),
        ShortcutAction::ToggleInspector => Box::new(ToggleInspector),
        ShortcutAction::ToggleFilters => Box::new(ToggleFilters),
        ShortcutAction::ToggleHiddenFiles => Box::new(ToggleHiddenFiles),
        ShortcutAction::TogglePinFolder => Box::new(TogglePinFolder),
        ShortcutAction::ToggleAppearance => Box::new(ToggleAppearance),
        ShortcutAction::OpenSettings => Box::new(OpenSettings),
    }
}

/// Validate that a keybinding spec string can be loaded cleanly by GPUI.
pub fn validate_binding_spec(spec: &str, cx: &App) -> bool {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return true;
    }
    KeyBinding::load(trimmed, Box::new(QuitApp), None, false, None, cx).is_ok()
}

/// Clear and re-apply all keyboard shortcuts from `settings` into GPUI's live keymap
/// and refresh native macOS application menus so menu shortcut glyphs stay synced.
pub fn apply_keybindings(settings: &AppSettings, cx: &mut App) {
    cx.clear_key_bindings();

    let active_pred = KeyBindingContextPredicate::parse("Active").ok().map(Rc::new);
    let browser_pred = KeyBindingContextPredicate::parse("Browser").ok().map(Rc::new);

    let mut bindings = Vec::with_capacity(ShortcutAction::ALL.len() + 2);
    // Cmd+Q is always bound globally so the user can never lock themselves out of quitting.
    bindings.push(KeyBinding::new("cmd-q", QuitApp, None));

    for shortcut in ShortcutAction::ALL {
        let spec = settings.binding_for(shortcut).trim();
        if spec.is_empty() {
            continue;
        }
        let predicate = if shortcut.is_browser_only() {
            browser_pred.clone()
        } else {
            active_pred.clone()
        };
        if let Ok(kb) = KeyBinding::load(spec, action_for(shortcut), predicate, false, None, cx) {
            bindings.push(kb);
        }
    }

    cx.bind_keys(bindings);
    register_menus(cx);
}

pub fn register_menus(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: "Vitro".into(),
            items: vec![
                MenuItem::action("Settings…", OpenSettings),
                MenuItem::Separator,
                MenuItem::action("Quit Vitro", QuitApp),
            ],
            disabled: false,
        },
        Menu {
            name: "File".into(),
            items: vec![
                MenuItem::action("New Tab", NewTab),
                MenuItem::action("Close Tab", CloseTab),
                MenuItem::action("Next Tab", NextTab),
                MenuItem::action("Previous Tab", PrevTab),
                MenuItem::Separator,
                MenuItem::action("New Folder", NewFolder),
                MenuItem::action("Duplicate", DuplicateSelected),
                MenuItem::action("Rename", StartRename),
                MenuItem::action("Compress to ZIP", CompressSelected),
                MenuItem::action("Reveal in Finder", RevealInFinder),
                MenuItem::Separator,
                MenuItem::action("Quick Look", QuickLookSelected),
                MenuItem::action("Move to Trash", TrashSelected),
            ],
            disabled: false,
        },
        Menu {
            name: "Edit".into(),
            items: vec![
                MenuItem::action("Select All", SelectAll),
                MenuItem::Separator,
                MenuItem::action("Copy", CopySelected),
                MenuItem::action("Copy Folder Path", CopyCurrentDirPath),
                MenuItem::action("Paste", PasteClipboard),
                MenuItem::Separator,
                MenuItem::action("Search…", FocusSearch),
            ],
            disabled: false,
        },
        Menu {
            name: "Go".into(),
            items: vec![
                MenuItem::action("Back", NavigateBack),
                MenuItem::action("Forward", NavigateForward),
                MenuItem::action("Enclosing Folder", NavigateParent),
                MenuItem::Separator,
                MenuItem::action("Home", GoHome),
                MenuItem::action("Desktop", GoDesktop),
                MenuItem::action("Documents", GoDocuments),
                MenuItem::action("Downloads", GoDownloads),
                MenuItem::Separator,
                MenuItem::action("Refresh Folder", RefreshDirectory),
            ],
            disabled: false,
        },
        Menu {
            name: "View".into(),
            items: vec![
                MenuItem::action("Grid View", ViewGrid),
                MenuItem::action("List View", ViewList),
                MenuItem::action("Column View", ViewColumn),
                MenuItem::action("Gallery View", ViewGallery),
                MenuItem::Separator,
                MenuItem::action("Toggle Sidebar", ToggleSidebar),
                MenuItem::action("Toggle Quick View", ToggleInspector),
                MenuItem::action("Toggle Filter Bar", ToggleFilters),
                MenuItem::action("Show Hidden Files", ToggleHiddenFiles),
                MenuItem::action("Pin Current Folder", TogglePinFolder),
                MenuItem::action("Cycle Theme", ToggleAppearance),
            ],
            disabled: false,
        },
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_default_shortcuts_parse_in_gpui() {
        for action in ShortcutAction::ALL {
            let spec = action.default_binding();
            gpui::Keystroke::parse(spec).unwrap_or_else(|e| {
                panic!("default shortcut '{spec}' for {action:?} failed GPUI parse: {e}")
            });
        }
    }
}
