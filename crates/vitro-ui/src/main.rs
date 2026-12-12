mod browser;
mod header;
mod inspector;
mod sidebar;
mod state;
mod status_bar;
mod theme;

use crate::state::{
    CloseTab, CopySelected, DuplicateSelected, FocusSearch, NavigateBack, NavigateForward,
    NavigateParent, NewFolder, NewTab, OpenSelected, PasteClipboard, QuickLookSelected, QuitApp,
    SelectNext, SelectPrev, StartRename, ToggleAppearance, ToggleFilters, ToggleHiddenFiles,
    ToggleSidebar, TrashSelected, ViewColumn, ViewGallery, ViewGrid, ViewList, ViewSplit, VitroApp,
};
use gpui::{
    App, Bounds, Context, FontWeight, InteractiveElement, IntoElement, KeyBinding, KeyDownEvent,
    Menu, MenuItem, ParentElement, Render, Styled, TitlebarOptions, Window,
    WindowBackgroundAppearance, WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};
use gpui_platform::application;
use vitro_core::ViewMode;

impl Render for VitroApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.attach_glass_if_needed(window);
        let t = self.theme;
        let show_inspector = self.view_mode == ViewMode::Split;
        let ctx_menu = self.context_menu.clone();

        div()
            .id("vitro-root")
            .track_focus(&self.focus_handle)
            .font_family(".SystemUIFont")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(t.window_wash)
            .text_color(t.text_primary)
            // Bind action handlers (zero animation on high-frequency keyboard shortcuts)
            .on_action(cx.listener(|_, _: &QuitApp, _, cx| cx.quit()))
            .on_action(cx.listener(|this, _: &NewTab, _, cx| this.open_new_tab(cx)))
            .on_action(cx.listener(|this, _: &CloseTab, _, cx| {
                let idx = this.tabs.active_index();
                this.close_tab(idx, cx);
            }))
            .on_action(cx.listener(|this, _: &NavigateBack, _, cx| this.go_back(cx)))
            .on_action(cx.listener(|this, _: &NavigateForward, _, cx| this.go_forward(cx)))
            .on_action(cx.listener(|this, _: &NavigateParent, _, cx| this.go_parent(cx)))
            .on_action(cx.listener(|this, _: &FocusSearch, _, cx| {
                this.search_focused = true;
                this.renaming_path = None;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.sidebar_collapsed = !this.sidebar_collapsed;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleFilters, _, cx| {
                this.filters_collapsed = !this.filters_collapsed;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleHiddenFiles, _, cx| {
                this.show_hidden = !this.show_hidden;
                this.reload_active_directory(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleAppearance, _, cx| {
                this.toggle_appearance(cx);
            }))
            .on_action(cx.listener(|this, _: &QuickLookSelected, _, cx| {
                if !this.search_focused && this.renaming_path.is_none() {
                    this.quick_look_selected(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CopySelected, _, cx| {
                this.copy_selected_files(cx);
            }))
            .on_action(cx.listener(|this, _: &PasteClipboard, _, cx| {
                this.paste_from_clipboard(cx);
            }))
            .on_action(cx.listener(|this, _: &DuplicateSelected, _, cx| {
                this.duplicate_selected(cx);
            }))
            .on_action(cx.listener(|this, _: &StartRename, _, cx| {
                this.start_rename_selected(cx);
            }))
            .on_action(cx.listener(|this, _: &TrashSelected, _, cx| {
                this.trash_selected(cx);
            }))
            .on_action(cx.listener(|this, _: &NewFolder, _, cx| {
                this.create_new_folder(cx);
            }))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| {
                if !this.search_focused && this.renaming_path.is_none() {
                    this.select_offset(1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| {
                if !this.search_focused && this.renaming_path.is_none() {
                    this.select_offset(-1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenSelected, _, cx| {
                if this.renaming_path.is_some() {
                    this.commit_rename(cx);
                } else if this.search_focused {
                    this.run_hybrid_search(cx);
                } else {
                    this.open_selected(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ViewGrid, _, cx| {
                this.view_mode = ViewMode::Grid;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ViewList, _, cx| {
                this.view_mode = ViewMode::List;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ViewColumn, _, cx| {
                this.view_mode = ViewMode::Column;
                this.reload_active_directory(cx);
            }))
            .on_action(cx.listener(|this, _: &ViewGallery, _, cx| {
                this.view_mode = ViewMode::Gallery;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ViewSplit, _, cx| {
                this.view_mode = ViewMode::Split;
                cx.notify();
            }))
            // Direct typing handler for Ask Vitro search pill & inline rename
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                let key = ev.keystroke.key.as_str();
                if key == "escape" {
                    this.context_menu = None;
                    this.search_focused = false;
                    this.renaming_path = None;
                    this.rename_buffer.clear();
                    cx.notify();
                    return;
                }

                if this.renaming_path.is_some() {
                    match key {
                        "backspace" => {
                            this.rename_buffer.pop();
                            cx.notify();
                        }
                        "enter" => this.commit_rename(cx),
                        _ => {
                            if !ev.keystroke.modifiers.platform
                                && !ev.keystroke.modifiers.control
                                && let Some(ch) = &ev.keystroke.key_char
                            {
                                this.rename_buffer.push_str(ch);
                                cx.notify();
                            }
                        }
                    }
                    return;
                }

                if this.search_focused {
                    match key {
                        "backspace" => {
                            this.search_query.pop();
                            this.run_hybrid_search(cx);
                        }
                        "enter" => this.run_hybrid_search(cx),
                        _ => {
                            if !ev.keystroke.modifiers.platform
                                && !ev.keystroke.modifiers.control
                                && let Some(ch) = &ev.keystroke.key_char
                            {
                                this.search_query.push_str(ch);
                                this.run_hybrid_search(cx);
                            }
                        }
                    }
                }
            }))
            // Unified Header + Ask Vitro Search Pill
            .child(header::render_header(self, cx))
            // Main Body: Sidebar + Virtualized Browser + Right Visual Canvas Inspector
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .when(!self.sidebar_collapsed, |el| {
                        el.child(sidebar::render_sidebar(self, cx))
                    })
                    .child(browser::render_browser_pane(self, cx))
                    .when(show_inspector, |el| {
                        el.child(inspector::render_inspector_pane(self, cx))
                    }),
            )
            // Bottom Live Status Bar
            .child(status_bar::render_status_bar(self, cx))
            // Native-styled floating Context Menu overlay
            .when_some(ctx_menu, |root, menu| {
                let x = f32::from(menu.position.x).clamp(16.0, 980.0);
                let y = f32::from(menu.position.y).clamp(48.0, 520.0);
                root.child(
                    div()
                        .id("vitro-context-menu")
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px(196.0))
                        .p(px(5.0))
                        .rounded(px(11.0))
                        .bg(t.card_bg)
                        .border_1()
                        .border_color(t.border_specular)
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(ctx_item("ctx-open", "Open", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.open_selected(cx);
                        })))
                        .child(ctx_item("ctx-ql", "Quick Look (Space)", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.quick_look_selected(cx);
                        })))
                        .child(div().h(px(1.0)).my(px(2.0)).bg(t.border_subtle))
                        .child(ctx_item("ctx-copy", "Copy (Cmd+C)", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.copy_selected_files(cx);
                        })))
                        .child(ctx_item("ctx-path", "Copy Path", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.copy_selected_path(cx);
                        })))
                        .child(ctx_item("ctx-dup", "Duplicate (Cmd+D)", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.duplicate_selected(cx);
                        })))
                        .child(ctx_item("ctx-rename", "Rename", t, cx.listener(|this, _, _, cx| {
                            this.start_rename_selected(cx);
                        })))
                        .child(ctx_item("ctx-zip", "Compress to ZIP", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.compress_selected(cx);
                        })))
                        .child(ctx_item("ctx-reveal", "Reveal in Finder", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.reveal_selected_in_finder();
                            cx.notify();
                        })))
                        .child(div().h(px(1.0)).my(px(2.0)).bg(t.border_subtle))
                        .child(
                            div()
                                .id("ctx-trash")
                                .px(px(10.0))
                                .py(px(5.0))
                                .rounded(px(7.0))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.danger)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.context_menu = None;
                                    this.trash_selected(cx);
                                }))
                                .child("Move to Trash (Cmd+⌫)"),
                        ),
                )
            })
    }
}

fn ctx_item(
    id: &'static str,
    label: &'static str,
    t: crate::theme::VitroTheme,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(7.0))
        .text_xs()
        .text_color(t.text_primary)
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}

fn register_keybindings(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", QuitApp, None),
        KeyBinding::new("cmd-t", NewTab, None),
        KeyBinding::new("cmd-w", CloseTab, None),
        KeyBinding::new("cmd-[", NavigateBack, None),
        KeyBinding::new("cmd-]", NavigateForward, None),
        KeyBinding::new("cmd-up", NavigateParent, None),
        KeyBinding::new("cmd-f", FocusSearch, None),
        KeyBinding::new("cmd-alt-s", ToggleSidebar, None),
        KeyBinding::new("cmd-shift-.", ToggleHiddenFiles, None),
        KeyBinding::new("space", QuickLookSelected, None),
        KeyBinding::new("cmd-c", CopySelected, None),
        KeyBinding::new("cmd-v", PasteClipboard, None),
        KeyBinding::new("cmd-d", DuplicateSelected, None),
        KeyBinding::new("f2", StartRename, None),
        KeyBinding::new("cmd-backspace", TrashSelected, None),
        KeyBinding::new("cmd-shift-n", NewFolder, None),
        KeyBinding::new("down", SelectNext, None),
        KeyBinding::new("right", SelectNext, None),
        KeyBinding::new("up", SelectPrev, None),
        KeyBinding::new("left", SelectPrev, None),
        KeyBinding::new("enter", OpenSelected, None),
        KeyBinding::new("cmd-1", ViewGrid, None),
        KeyBinding::new("cmd-2", ViewList, None),
        KeyBinding::new("cmd-3", ViewColumn, None),
        KeyBinding::new("cmd-4", ViewGallery, None),
        KeyBinding::new("cmd-5", ViewSplit, None),
    ]);
}

fn register_menus(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: "Vitro".into(),
            items: vec![
                MenuItem::action("Quit Vitro", QuitApp),
            ],
            disabled: false,
        },
        Menu {
            name: "File".into(),
            items: vec![
                MenuItem::action("New Tab", NewTab),
                MenuItem::action("Close Tab", CloseTab),
                MenuItem::Separator,
                MenuItem::action("New Folder", NewFolder),
                MenuItem::action("Duplicate", DuplicateSelected),
                MenuItem::action("Rename", StartRename),
                MenuItem::Separator,
                MenuItem::action("Quick Look", QuickLookSelected),
                MenuItem::action("Move to Trash", TrashSelected),
            ],
            disabled: false,
        },
        Menu {
            name: "Edit".into(),
            items: vec![
                MenuItem::action("Copy", CopySelected),
                MenuItem::action("Paste", PasteClipboard),
                MenuItem::Separator,
                MenuItem::action("Ask Vitro…", FocusSearch),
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
                MenuItem::action("Split Panel View", ViewSplit),
                MenuItem::Separator,
                MenuItem::action("Toggle Sidebar", ToggleSidebar),
                MenuItem::action("Toggle Filter Bar", ToggleFilters),
                MenuItem::action("Toggle Hidden Files", ToggleHiddenFiles),
                MenuItem::action("Toggle Light / Dark", ToggleAppearance),
            ],
            disabled: false,
        },
    ]);
}

fn main() {
    // Support `--self-test` (idle check) and `--profile-active` (live 3D + preview workload check).
    let self_test = std::env::args().any(|a| a == "--self-test");
    let profile_active = std::env::args().any(|a| a == "--profile-active");

    application().run(move |cx: &mut App| {
        register_keybindings(cx);
        register_menus(cx);

        let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Vitro".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(16.0), px(15.0))),
            }),
            window_background: WindowBackgroundAppearance::Transparent,
            focus: true,
            show: true,
            ..Default::default()
        };

        let root_slot: std::sync::Arc<std::sync::Mutex<Option<gpui::Entity<VitroApp>>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let root_slot_open = std::sync::Arc::clone(&root_slot);

        cx.open_window(options, move |window, cx| {
            let app = cx.new(|cx| VitroApp::new(window, cx));
            let focus = app.read(cx).focus_handle.clone();
            window.focus(&focus, cx);
            if let Ok(mut g) = root_slot_open.lock() {
                *g = Some(app.clone());
            }
            app
        })
        .detach_and_log_err(cx);

        cx.activate(true);

        if self_test || profile_active {
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(1200))
                    .await;

                if profile_active {
                    let fixture_dir = std::path::PathBuf::from("crates/vitro-preview/tests/fixtures");
                    let glb = fixture_dir.join("vitro_prism.glb");
                    if let Some(entity) = root_slot.lock().ok().and_then(|g| g.clone()) {
                        entity.update(cx, |app, cx| {
                            if glb.exists() {
                                app.navigate_to(glb, cx);
                            } else if let Some(first) = app.entries.first().cloned() {
                                app.select_path(first.path, false, cx);
                            }
                            app.search_query = "prism".to_string();
                            app.run_hybrid_search(cx);
                        });
                    }
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(1400))
                        .await;
                }

                let fp = vitro_macos::process_memory_footprint();
                let mode = if profile_active { "ACTIVE" } else { "IDLE" };
                println!(
                    "VITRO_SELF_TEST_OK mode={mode} phys_footprint_mb={:.2} resident_mb={:.2} liquid_glass={}",
                    fp.phys_footprint_bytes as f64 / (1024.0 * 1024.0),
                    fp.resident_bytes as f64 / (1024.0 * 1024.0),
                    vitro_macos::supports_liquid_glass()
                );
                cx.update(|cx| cx.quit());
            })
            .detach();
        }
    });
}
