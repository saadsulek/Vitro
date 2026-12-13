mod anim;
mod browser;
mod header;
mod icon_picker_modal;
mod icons;
mod inspector;
mod keymap;
mod settings_modal;
mod sidebar;
mod state;
mod status_bar;
mod theme;

use crate::keymap::{
    CloseTab, CompressSelected, CopyCurrentDirPath, CopySelected, DuplicateSelected, FocusSearch,
    GoDesktop, GoDocuments, GoDownloads, GoHome, NavigateBack, NavigateForward, NavigateParent,
    NewFolder, NewTab, NextTab, OpenSelected, OpenSettings, PasteClipboard, PrevTab,
    QuickLookSelected, QuitApp, RefreshDirectory, RevealInFinder, SelectAll, SelectFirst,
    SelectLast, SelectNext, SelectPrev, SelectRowNext, SelectRowPrev, StartRename,
    ToggleAppearance, ToggleFilters, ToggleHiddenFiles, ToggleInspector, TogglePinFolder,
    ToggleSidebar, TrashSelected, ViewColumn, ViewGallery, ViewGrid, ViewList, ViewSplit,
};
use crate::state::{ActiveResize, VitroApp};
use gpui::{
    App, Bounds, Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseMoveEvent, ParentElement, Render, Styled, TitlebarOptions, Window,
    WindowBackgroundAppearance, WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};
use gpui_platform::application;
use vitro_core::{SettingsStore, StartupLocation, ViewMode};

impl Render for VitroApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_window_theme(window);
        self.tick_animations(window);

        let t = self.theme;
        let show_status_bar = self.settings_store.settings.show_status_bar;
        let sidebar_t = self.sidebar_open_anim.value();
        let sidebar_w = self.sidebar_width_anim.value();
        let inspector_t = self.inspector_open_anim.value();
        let inspector_w = self.inspector_width_anim.value();
        let settings_t = self.settings_modal_anim.value();
        let icon_picker_t = self.icon_picker_anim.value();
        let icon_picker_folder = self
            .icon_picker_target
            .clone()
            .or_else(|| self.icon_picker_last_folder.clone());
        let ctx_menu = self.context_menu.clone();
        let ctx_t = self.context_menu_anim.value();
        let active_resize = self.active_resize;
        let viewport = window.viewport_size();
        let viewport_w = f32::from(viewport.width);
        let key_ctx = if self.recording_shortcut.is_some() {
            "Recording"
        } else if self.is_text_input_active() {
            "Active TextInput"
        } else {
            "Active Browser"
        };

        div()
            .id("vitro-root")
            .key_context(key_ctx)
            .track_focus(&self.focus_handle)
            .font_family(".SystemUIFont")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(t.window_wash)
            .text_color(t.text_primary)
            .when(active_resize.is_some(), |el| el.cursor_col_resize())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if !this.focus_handle.is_focused(window) {
                        window.focus(&this.focus_handle, cx);
                    }
                }),
            )
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                if this.active_resize.is_some() {
                    if ev.pressed_button != Some(MouseButton::Left) {
                        this.finish_resize(cx);
                    } else {
                        this.update_resize_drag(f32::from(ev.position.x), viewport_w, cx);
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.orbit_dragging = false;
                    this.last_drag_pos = None;
                    this.finish_resize(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.orbit_dragging = false;
                    this.last_drag_pos = None;
                    this.finish_resize(cx);
                }),
            )
            // Global & browser action handlers
            .on_action(cx.listener(|_, _: &QuitApp, _, cx| cx.quit()))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| {
                this.toggle_settings(cx);
            }))
            .on_action(cx.listener(|this, _: &NewTab, _, cx| this.open_new_tab(cx)))
            .on_action(cx.listener(|this, _: &CloseTab, _, cx| {
                let idx = this.tabs.active_index();
                this.close_tab(idx, cx);
            }))
            .on_action(cx.listener(|this, _: &NextTab, _, cx| this.next_tab(cx)))
            .on_action(cx.listener(|this, _: &PrevTab, _, cx| this.prev_tab(cx)))
            .on_action(cx.listener(|this, _: &NavigateBack, _, cx| this.go_back(cx)))
            .on_action(cx.listener(|this, _: &NavigateForward, _, cx| this.go_forward(cx)))
            .on_action(cx.listener(|this, _: &NavigateParent, _, cx| this.go_parent(cx)))
            .on_action(cx.listener(|this, _: &GoHome, _, cx| {
                this.go_to_place(StartupLocation::Home, cx);
            }))
            .on_action(cx.listener(|this, _: &GoDesktop, _, cx| {
                this.go_to_place(StartupLocation::Desktop, cx);
            }))
            .on_action(cx.listener(|this, _: &GoDocuments, _, cx| {
                this.go_to_place(StartupLocation::Documents, cx);
            }))
            .on_action(cx.listener(|this, _: &GoDownloads, _, cx| {
                this.go_to_place(StartupLocation::Downloads, cx);
            }))
            .on_action(cx.listener(|this, _: &RefreshDirectory, _, cx| {
                this.refresh_directory(cx);
            }))
            .on_action(cx.listener(|this, _: &FocusSearch, _, cx| {
                if !this.settings_open && this.icon_picker_target.is_none() {
                    this.search_focused = true;
                    this.cancel_rename(cx);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.toggle_sidebar(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleInspector, _, cx| {
                this.toggle_inspector(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleFilters, _, cx| {
                this.toggle_filters(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleHiddenFiles, _, cx| {
                this.toggle_hidden_files(cx);
            }))
            .on_action(cx.listener(|this, _: &TogglePinFolder, _, cx| {
                this.toggle_pin_current_folder(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleAppearance, window, cx| {
                this.toggle_appearance(window, cx);
            }))
            .on_action(cx.listener(|this, _: &QuickLookSelected, _, cx| {
                if !this.is_text_input_active() {
                    this.quick_look_selected(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CopySelected, _, cx| {
                this.copy_selected_files(cx);
            }))
            .on_action(cx.listener(|this, _: &CopyCurrentDirPath, _, cx| {
                this.copy_current_dir_path(cx);
            }))
            .on_action(cx.listener(|this, _: &PasteClipboard, _, cx| {
                this.paste_from_clipboard(cx);
            }))
            .on_action(cx.listener(|this, _: &DuplicateSelected, _, cx| {
                this.duplicate_selected(cx);
            }))
            .on_action(cx.listener(|this, _: &CompressSelected, _, cx| {
                this.compress_selected(cx);
            }))
            .on_action(cx.listener(|this, _: &RevealInFinder, _, cx| {
                this.reveal_selected_in_finder();
                cx.notify();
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
                if !this.is_text_input_active() {
                    this.select_horizontal(1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| {
                if !this.is_text_input_active() {
                    this.select_horizontal(-1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectRowNext, _, cx| {
                if !this.is_text_input_active() {
                    this.select_row_offset(1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectRowPrev, _, cx| {
                if !this.is_text_input_active() {
                    this.select_row_offset(-1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectFirst, _, cx| {
                if !this.is_text_input_active() {
                    this.select_first(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectLast, _, cx| {
                if !this.is_text_input_active() {
                    this.select_last(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectAll, _, cx| {
                if !this.is_text_input_active() {
                    this.select_all(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenSelected, _, cx| {
                if this.settings_open || this.icon_picker_target.is_some() {
                    return;
                }
                if this.renaming_path.is_some() {
                    this.commit_rename(cx);
                } else if this.search_focused {
                    if this.selected_entry().is_some() {
                        this.open_selected(cx);
                    } else {
                        this.run_hybrid_search(cx);
                    }
                } else {
                    this.open_selected(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ViewGrid, _, cx| {
                this.set_view_mode(ViewMode::Grid, cx);
            }))
            .on_action(cx.listener(|this, _: &ViewList, _, cx| {
                this.set_view_mode(ViewMode::List, cx);
            }))
            .on_action(cx.listener(|this, _: &ViewColumn, _, cx| {
                this.set_view_mode(ViewMode::Column, cx);
            }))
            .on_action(cx.listener(|this, _: &ViewGallery, _, cx| {
                this.set_view_mode(ViewMode::Gallery, cx);
            }))
            .on_action(cx.listener(|this, _: &ViewSplit, _, cx| {
                this.set_view_mode(ViewMode::Split, cx);
            }))
            // Direct typing handler: shortcut recorder, inline rename, search input + arrows, & Finder type-ahead
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                let key = ev.keystroke.key.as_str();

                // 1. Live shortcut recording in Settings -> Shortcuts captures any key combination cleanly.
                if this.recording_shortcut.is_some() {
                    if key == "escape"
                        && !ev.keystroke.modifiers.platform
                        && !ev.keystroke.modifiers.control
                        && !ev.keystroke.modifiers.alt
                    {
                        this.cancel_recording_shortcut(cx);
                    } else {
                        this.record_shortcut_keystroke(&ev.keystroke, cx);
                    }
                    return;
                }

                if key == "escape" {
                    if this.icon_picker_target.is_some() {
                        this.close_icon_picker(cx);
                    }
                    if this.settings_open {
                        this.set_settings_open(false, cx);
                    }
                    this.context_menu = None;
                    this.search_focused = false;
                    this.cancel_rename(cx);
                    cx.notify();
                    return;
                }

                if this.settings_open || this.icon_picker_target.is_some() {
                    return;
                }

                if this.renaming_path.is_some() {
                    match key {
                        "backspace" => {
                            if ev.keystroke.modifiers.platform {
                                this.rename_buffer.clear();
                            } else {
                                this.rename_buffer.pop();
                            }
                            cx.notify();
                        }
                        "space" => {
                            this.rename_buffer.push(' ');
                            cx.notify();
                        }
                        "enter" => this.commit_rename(cx),
                        _ => {
                            if !ev.keystroke.modifiers.platform
                                && !ev.keystroke.modifiers.control
                                && let Some(ch) = &ev.keystroke.key_char
                                && !ch.chars().any(|c| c.is_control())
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
                        "down" => this.select_search_offset(1, cx),
                        "up" => this.select_search_offset(-1, cx),
                        "backspace" => {
                            if ev.keystroke.modifiers.platform {
                                this.search_query.clear();
                            } else {
                                this.search_query.pop();
                            }
                            this.run_hybrid_search(cx);
                        }
                        "space" => {
                            this.search_query.push(' ');
                            this.run_hybrid_search(cx);
                        }
                        "enter" => {
                            if this.selected_entry().is_some() {
                                this.open_selected(cx);
                            } else {
                                this.run_hybrid_search(cx);
                            }
                        }
                        _ => {
                            if !ev.keystroke.modifiers.platform
                                && !ev.keystroke.modifiers.control
                                && let Some(ch) = &ev.keystroke.key_char
                                && !ch.chars().any(|c| c.is_control())
                            {
                                this.search_query.push_str(ch);
                                this.run_hybrid_search(cx);
                            }
                        }
                    }
                    return;
                }

                // Finder-style type-ahead quick jump while browsing files & folders.
                if !ev.keystroke.modifiers.platform
                    && !ev.keystroke.modifiers.control
                    && !ev.keystroke.modifiers.alt
                    && key != "space"
                    && let Some(ch) = &ev.keystroke.key_char
                    && !ch.is_empty()
                    && !ch.chars().any(|c| c.is_control())
                {
                    this.handle_typeahead_char(ch, cx);
                }
            }))
            // Minimal Header + Search Bar
            .child(header::render_header(self, cx))
            // Main Body: Smoothly animated & resizable Sidebar + Virtualized Browser + Quick View
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .when(sidebar_t > 0.005, |el| {
                        el.child(sidebar::render_sidebar(self, sidebar_w, sidebar_t, cx))
                            .child(render_resize_handle(
                                "sidebar-resize-handle",
                                active_resize == Some(ActiveResize::Sidebar),
                                sidebar_t,
                                t,
                                cx.listener(|this, ev: &gpui::MouseDownEvent, _, cx| {
                                    if ev.click_count >= 2 {
                                        this.reset_sidebar_width(cx);
                                    } else {
                                        this.start_resize(ActiveResize::Sidebar, cx);
                                    }
                                }),
                            ))
                    })
                    .child(browser::render_browser_pane(self, cx))
                    .when(inspector_t > 0.005, |el| {
                        el.child(render_resize_handle(
                            "inspector-resize-handle",
                            active_resize == Some(ActiveResize::Inspector),
                            inspector_t,
                            t,
                            cx.listener(|this, ev: &gpui::MouseDownEvent, _, cx| {
                                if ev.click_count >= 2 {
                                    this.reset_inspector_width(cx);
                                } else {
                                    this.start_resize(ActiveResize::Inspector, cx);
                                }
                            }),
                        ))
                        .child(inspector::render_inspector_pane(
                            self,
                            inspector_w,
                            inspector_t,
                            cx,
                        ))
                    }),
            )
            // Minimal Status Bar
            .when(show_status_bar, |root| {
                root.child(status_bar::render_status_bar(self, cx))
            })
            // Floating Context Menu + click-outside dismissal backdrop
            .when_some(ctx_menu, |root, menu| {
                let selected_is_dir = self.selected_entry().is_some_and(|e| e.is_dir);
                let selected_is_pinned = self
                    .selected_entry()
                    .is_some_and(|e| self.workspaces.is_pinned(&e.path));
                let vw = f32::from(viewport.width);
                let vh = f32::from(viewport.height);
                let menu_w = 192.0f32;
                // Exact compact menu height: 26px per item + 1px gap + 2 dividers + padding + safety margin
                let item_count = if selected_is_dir { 11 } else { 9 };
                let menu_h = (item_count as f32) * 27.0 + 30.0;
                let click_x = f32::from(menu.position.x);
                let click_y = f32::from(menu.position.y);
                let x = if click_x + menu_w > vw - 10.0 {
                    (click_x - menu_w).clamp(10.0, (vw - menu_w - 10.0).max(10.0))
                } else {
                    click_x.max(10.0)
                };
                // Flip upward when clicking near the bottom so the menu is never clipped
                let flipped_up = click_y + menu_h > vh - 10.0;
                let base_y = if flipped_up {
                    (click_y - menu_h).clamp(10.0, (vh - menu_h - 10.0).max(10.0))
                } else {
                    click_y.max(10.0)
                };
                let slide_dir = if flipped_up { 6.0 } else { -6.0 };
                let y = base_y + (1.0 - ctx_t) * slide_dir;

                let trash_label = if self.selected_paths.len() > 1 {
                    format!("Move {} Items to Trash", self.selected_paths.len())
                } else {
                    "Move to Trash".to_string()
                };

                root.child(
                    div()
                        .id("vitro-context-backdrop")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.close_context_menu(cx);
                            }),
                        )
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(|this, _, _, cx| {
                                this.close_context_menu(cx);
                            }),
                        ),
                )
                .child(
                    div()
                        .id("vitro-context-menu")
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px(menu_w))
                        .max_h(px((vh - 20.0).max(120.0)))
                        .overflow_y_scroll()
                        .opacity(ctx_t)
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_down(MouseButton::Right, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .p(px(4.0))
                        .rounded(px(8.0))
                        .bg(t.card_bg)
                        .border_1()
                        .border_color(t.border_specular)
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(ctx_item("ctx-open", "Open", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.open_selected(cx);
                        })))
                        .when(selected_is_dir, |menu_el| {
                            let label = if selected_is_pinned {
                                "Unpin from Sidebar"
                            } else {
                                "Pin to Sidebar"
                            };
                            menu_el
                                .child(ctx_item("ctx-pin", label, t, cx.listener(|this, _, _, cx| {
                                    this.context_menu = None;
                                    this.toggle_pin_selected_folder(cx);
                                })))
                                .child(ctx_item(
                                    "ctx-change-icon",
                                    "Change Icon…",
                                    t,
                                    cx.listener(|this, _, _, cx| {
                                        this.open_icon_picker_for_selected(cx);
                                    }),
                                ))
                        })
                        .child(ctx_item("ctx-ql", "Quick Look", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.quick_look_selected(cx);
                        })))
                        .child(div().h(px(1.0)).my(px(3.0)).bg(t.border_subtle))
                        .child(ctx_item("ctx-copy", "Copy", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.copy_selected_files(cx);
                        })))
                        .child(ctx_item("ctx-path", "Copy Path", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.copy_selected_path(cx);
                        })))
                        .child(ctx_item("ctx-dup", "Duplicate", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.duplicate_selected(cx);
                        })))
                        .child(ctx_item("ctx-rename", "Rename", t, cx.listener(|this, _, _, cx| {
                            this.start_rename_selected(cx);
                        })))
                        .child(ctx_item("ctx-zip", "Compress", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.compress_selected(cx);
                        })))
                        .child(ctx_item("ctx-reveal", "Reveal in Finder", t, cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.reveal_selected_in_finder();
                            cx.notify();
                        })))
                        .child(div().h(px(1.0)).my(px(3.0)).bg(t.border_subtle))
                        .child(
                            div()
                                .id("ctx-trash")
                                .flex()
                                .items_center()
                                .flex_shrink_0()
                                .w_full()
                                .h(px(26.0))
                                .px(px(9.0))
                                .rounded(px(5.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.danger)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.context_menu = None;
                                    this.trash_selected(cx);
                                }))
                                .child(trash_label),
                        ),
                )
            })
            // Centered Settings Modal overlay (smooth open & close animation)
            .when(settings_t > 0.005, |root| {
                root.child(settings_modal::render_settings_modal(self, settings_t, cx))
            })
            // Centered Folder Icon Picker Modal overlay (smooth open & close animation)
            .when(icon_picker_t > 0.005, |root| {
                if let Some(folder) = icon_picker_folder {
                    root.child(icon_picker_modal::render_icon_picker_modal(
                        self,
                        folder,
                        icon_picker_t,
                        cx,
                    ))
                } else {
                    root
                }
            })
    }
}

fn render_resize_handle(
    id: &'static str,
    dragging: bool,
    open_progress: f32,
    t: crate::theme::VitroTheme,
    on_down: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(px((5.0 * open_progress).max(0.0)))
        .h_full()
        .overflow_hidden()
        .opacity(open_progress.clamp(0.0, 1.0))
        .bg(t.content_bg)
        .cursor_col_resize()
        .hover(move |s| s.bg(t.accent_soft))
        .on_mouse_down(MouseButton::Left, on_down)
        .child(
            div()
                .w(px(if dragging { 2.0 } else { 1.0 }))
                .h_full()
                .bg(if dragging {
                    t.border_selected
                } else {
                    t.border_subtle
                }),
        )
}

fn ctx_item(
    id: &'static str,
    label: &'static str,
    t: crate::theme::VitroTheme,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .flex_shrink_0()
        .w_full()
        .h(px(26.0))
        .px(px(9.0))
        .rounded(px(5.0))
        .hover(move |s| s.bg(t.pill_hover_bg))
        .text_xs()
        .text_color(t.text_primary)
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}

fn main() {
    let self_test = std::env::args().any(|a| a == "--self-test");
    let profile_active = std::env::args().any(|a| a == "--profile-active");

    application().run(move |cx: &mut App| {
        vitro_macos::apply_bundle_app_icon();
        let initial_settings = SettingsStore::load_default();
        keymap::apply_keybindings(&initial_settings.settings, cx);

        let bounds = Bounds::centered(None, size(px(1200.0), px(760.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Vitro".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(14.0), px(14.0))),
            }),
            window_background: WindowBackgroundAppearance::Opaque,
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
