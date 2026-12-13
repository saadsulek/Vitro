use crate::icons;
use crate::state::{SettingsSection, VitroApp};
use crate::theme::VitroTheme;
use gpui::{
    Context, FontWeight, ImageSource, IntoElement, MouseButton, ObjectFit, div, img, prelude::*,
    px, rgba,
};
use vitro_core::{
    FolderIconOverride, ListDensity, SearchScopeSetting, ShortcutAction, ShortcutCategory,
    StartupLocation, ThemeMode, ViewMode, format_bytes, format_shortcut_display,
};

pub fn render_settings_modal(
    app: &mut VitroApp,
    anim_t: f32,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let active_section = app.settings_section;
    let body_content = match active_section {
        SettingsSection::Appearance => render_appearance_section(app, cx).into_any_element(),
        SettingsSection::Browsing => render_browsing_section(app, cx).into_any_element(),
        SettingsSection::Search => render_search_section(app, cx).into_any_element(),
        SettingsSection::Shortcuts => render_shortcuts_section(app, cx).into_any_element(),
        SettingsSection::FoldersAndStorage => render_folders_section(app, cx).into_any_element(),
    };

    let nav_items: [(SettingsSection, &'static str); 5] = [
        (SettingsSection::Appearance, "Appearance"),
        (SettingsSection::Browsing, "Browsing"),
        (SettingsSection::Search, "Search"),
        (SettingsSection::Shortcuts, "Shortcuts"),
        (SettingsSection::FoldersAndStorage, "Folders & Storage"),
    ];

    let t_clamped = anim_t.clamp(0.0, 1.0);
    let slide_y = (1.0 - t_clamped) * 12.0;

    div()
        .id("settings-modal-backdrop")
        .absolute()
        .inset_0()
        .occlude()
        .bg(t.modal_backdrop)
        .opacity(t_clamped)
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.set_settings_open(false, cx);
            }),
        )
        .on_mouse_down(MouseButton::Right, |_, _, cx| {
            cx.stop_propagation();
        })
        .child(
            div()
                .id("settings-modal-dialog")
                .mt(px(slide_y))
                .flex()
                .flex_col()
                .w(px(660.0))
                .h(px(480.0))
                .rounded(px(12.0))
                .bg(t.modal_bg)
                .border_1()
                .border_color(t.border_specular)
                .shadow_lg()
                .overflow_hidden()
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_mouse_down(MouseButton::Right, |_, _, cx| {
                    cx.stop_propagation();
                })
                // Modal Header
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .justify_between()
                        .h(px(44.0))
                        .px(px(16.0))
                        .border_b_1()
                        .border_color(t.border_subtle)
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child("Settings"),
                        )
                        .child(
                            div()
                                .id("btn-close-settings")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(24.0))
                                .rounded(px(6.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_settings_open(false, cx);
                                }))
                                .child(icons::icon(icons::CLOSE, 12.0, t.text_muted)),
                        ),
                )
                // Modal Body: Left Nav + Right Content
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .overflow_hidden()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_shrink_0()
                                .w(px(162.0))
                                .h_full()
                                .bg(t.sidebar_bg)
                                .border_r_1()
                                .border_color(t.border_subtle)
                                .p(px(8.0))
                                .gap(px(2.0))
                                .children(nav_items.into_iter().enumerate().map(
                                    |(idx, (sec, label))| {
                                        let active = active_section == sec;
                                        div()
                                            .id(("settings-nav", idx))
                                            .flex()
                                            .items_center()
                                            .px(px(10.0))
                                            .py(px(7.0))
                                            .rounded(px(6.0))
                                            .bg(if active {
                                                t.accent_soft
                                            } else {
                                                rgba(0x00000000)
                                            })
                                            .hover(move |s| {
                                                s.bg(if active {
                                                    t.accent_soft
                                                } else {
                                                    t.pill_hover_bg
                                                })
                                            })
                                            .text_xs()
                                            .font_weight(if active {
                                                FontWeight::MEDIUM
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(if active {
                                                t.text_primary
                                            } else {
                                                t.text_secondary
                                            })
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.recording_shortcut = None;
                                                this.settings_section = sec;
                                                cx.notify();
                                            }))
                                            .child(label)
                                    },
                                )),
                        )
                        .child(
                            div()
                                .id("settings-content-scroll")
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_h_0()
                                .min_w_0()
                                .h_full()
                                .p(px(18.0))
                                .gap(px(18.0))
                                .overflow_y_scroll()
                                .child(body_content),
                        ),
                ),
        )
}

fn render_appearance_section(app: &VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let s = &app.settings_store.settings;
    let active_theme = s.theme_mode;
    let active_density = s.density;
    let show_status_bar = s.show_status_bar;
    let reduce_motion = s.reduce_motion;

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .gap(px(18.0))
        // Theme cards
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(8.0))
                .child(section_heading("Theme", "System follows macOS (Dark uses Grey, Light uses White).", t))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .w_full()
                        .gap(px(8.0))
                        .children(ThemeMode::ALL.into_iter().enumerate().map(|(idx, mode)| {
                            let active = active_theme == mode;
                            let (left_swatch, right_swatch) = match mode {
                                ThemeMode::System => (rgba(0x1C1C1EFF), rgba(0xFFFFFFFF)),
                                ThemeMode::Grey => (rgba(0x1C1C1EFF), rgba(0x2C2C2EFF)),
                                ThemeMode::Black => (rgba(0x0A0A0AFF), rgba(0x161616FF)),
                                ThemeMode::White => (rgba(0xFFFFFFFF), rgba(0xEBEBECFF)),
                            };
                            div()
                                .id(("theme-card", idx))
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .p(px(8.0))
                                .gap(px(7.0))
                                .rounded(px(8.0))
                                .bg(if active { t.card_selected_bg } else { t.card_bg })
                                .hover(move |st| {
                                    st.bg(if active {
                                        t.card_selected_bg
                                    } else {
                                        t.card_hover_bg
                                    })
                                })
                                .border_1()
                                .border_color(if active {
                                    t.border_selected
                                } else {
                                    t.border_subtle
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.set_theme_mode(mode, window, cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .w_full()
                                        .h(px(34.0))
                                        .rounded(px(5.0))
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .overflow_hidden()
                                        .child(div().flex_1().h_full().bg(left_swatch))
                                        .child(div().flex_1().h_full().bg(right_swatch)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(if active {
                                            t.text_primary
                                        } else {
                                            t.text_secondary
                                        })
                                        .child(mode.label()),
                                )
                        })),
                ),
        )
        .child(div().flex_shrink_0().h(px(1.0)).w_full().bg(t.border_subtle))
        // Row density
        .child(
            setting_row(
                "Row Density",
                "Adjust spacing in list rows and grid cards.",
                t,
                div()
                    .flex()
                    .flex_row()
                    .p(px(2.0))
                    .rounded(px(6.0))
                    .bg(t.pill_bg)
                    .border_1()
                    .border_color(t.border_subtle)
                    .gap(px(2.0))
                    .children(ListDensity::ALL.into_iter().enumerate().map(|(idx, d)| {
                        let active = active_density == d;
                        div()
                            .id(("density-opt", idx))
                            .px(px(9.0))
                            .py(px(3.0))
                            .rounded(px(4.0))
                            .bg(if active {
                                t.pill_active_bg
                            } else {
                                rgba(0x00000000)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active {
                                t.text_on_accent
                            } else {
                                t.text_secondary
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_density(d, cx);
                            }))
                            .child(d.label())
                    })),
            ),
        )
        // Status bar visibility
        .child(setting_row(
            "Status Bar",
            "Show item count and free disk space at the bottom.",
            t,
            toggle_switch(
                "toggle-status-bar",
                show_status_bar,
                t,
                cx.listener(|this, _, _, cx| {
                    this.settings_store.settings.show_status_bar =
                        !this.settings_store.settings.show_status_bar;
                    let _ = this.settings_store.save();
                    cx.notify();
                }),
            ),
        ))
        // Reduce Motion toggle
        .child(setting_row(
            "Reduce Motion",
            "Minimize tab, sidebar, panel, and modal animations.",
            t,
            toggle_switch(
                "toggle-reduce-motion",
                reduce_motion,
                t,
                cx.listener(|this, _, _, cx| {
                    this.settings_store.settings.reduce_motion =
                        !this.settings_store.settings.reduce_motion;
                    let _ = this.settings_store.save();
                    cx.notify();
                }),
            ),
        ))
}

fn render_browsing_section(app: &VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let s = &app.settings_store.settings;
    let default_view = if s.default_view_mode == ViewMode::Split {
        ViewMode::Grid
    } else {
        s.default_view_mode
    };
    let startup_loc = s.startup_location;
    let inspector_default = s.inspector_open_by_default;
    let show_hidden = app.show_hidden;
    let folders_first = s.folders_first;

    let views = [
        ViewMode::Grid,
        ViewMode::List,
        ViewMode::Column,
        ViewMode::Gallery,
    ];

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .gap(px(16.0))
        .child(setting_row(
            "Default View",
            "Initial layout when Vitro launches.",
            t,
            div()
                .flex()
                .flex_row()
                .p(px(2.0))
                .rounded(px(6.0))
                .bg(t.pill_bg)
                .border_1()
                .border_color(t.border_subtle)
                .gap(px(2.0))
                .children(views.into_iter().enumerate().map(|(idx, mode)| {
                    let active = default_view == mode;
                    div()
                        .id(("def-view", idx))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(4.0))
                        .bg(if active {
                            t.pill_active_bg
                        } else {
                            rgba(0x00000000)
                        })
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if active {
                            t.text_on_accent
                        } else {
                            t.text_secondary
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.settings_store.settings.default_view_mode = mode;
                            let _ = this.settings_store.save();
                            this.set_view_mode(mode, cx);
                        }))
                        .child(mode.label())
                })),
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(7.0))
                .child(section_heading(
                    "Startup Folder",
                    "Folder opened in the first tab when Vitro starts.",
                    t,
                ))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(5.0))
                        .children(StartupLocation::ALL.into_iter().enumerate().map(|(idx, loc)| {
                            let active = startup_loc == loc;
                            div()
                                .id(("startup-loc", idx))
                                .px(px(9.0))
                                .py(px(4.0))
                                .rounded(px(6.0))
                                .bg(if active { t.pill_active_bg } else { t.pill_bg })
                                .border_1()
                                .border_color(if active {
                                    t.pill_active_bg
                                } else {
                                    t.border_subtle
                                })
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if active {
                                    t.text_on_accent
                                } else {
                                    t.text_secondary
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.settings_store.settings.startup_location = loc;
                                    let _ = this.settings_store.save();
                                    cx.notify();
                                }))
                                .child(loc.label())
                        })),
                ),
        )
        .child(div().flex_shrink_0().h(px(1.0)).w_full().bg(t.border_subtle))
        .child(setting_row(
            "Open Quick View by Default",
            "Show the right preview panel automatically on launch.",
            t,
            toggle_switch(
                "toggle-inspector-default",
                inspector_default,
                t,
                cx.listener(|this, _, _, cx| {
                    let next = !this.settings_store.settings.inspector_open_by_default;
                    this.settings_store.settings.inspector_open_by_default = next;
                    let _ = this.settings_store.save();
                    this.set_inspector_open(next, cx);
                }),
            ),
        ))
        .child(setting_row(
            "Show Hidden Files",
            "Display dotfiles and hidden directories (Cmd+Shift+.).",
            t,
            toggle_switch(
                "toggle-hidden-setting",
                show_hidden,
                t,
                cx.listener(|this, _, _, cx| {
                    this.toggle_hidden_files(cx);
                }),
            ),
        ))
        .child(setting_row(
            "Keep Folders Above Files",
            "Always group folders at the top when sorting.",
            t,
            toggle_switch(
                "toggle-folders-first",
                folders_first,
                t,
                cx.listener(|this, _, _, cx| {
                    this.settings_store.settings.folders_first =
                        !this.settings_store.settings.folders_first;
                    let _ = this.settings_store.save();
                    this.reload_active_directory(cx);
                }),
            ),
        ))
}

fn render_search_section(app: &VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let s = &app.settings_store.settings;
    let default_scope = s.default_search_scope;
    let exclude_noise = s.exclude_build_cache_in_search;

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .gap(px(16.0))
        .child(setting_row(
            "Default Search Scope",
            "Search your entire Mac via Spotlight or filter the active folder.",
            t,
            div()
                .flex()
                .flex_row()
                .p(px(2.0))
                .rounded(px(6.0))
                .bg(t.pill_bg)
                .border_1()
                .border_color(t.border_subtle)
                .gap(px(2.0))
                .children(SearchScopeSetting::ALL.into_iter().enumerate().map(
                    |(idx, scope)| {
                        let active = default_scope == scope;
                        div()
                            .id(("search-scope-def", idx))
                            .px(px(9.0))
                            .py(px(3.0))
                            .rounded(px(4.0))
                            .bg(if active {
                                t.pill_active_bg
                            } else {
                                rgba(0x00000000)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active {
                                t.text_on_accent
                            } else {
                                t.text_secondary
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_default_search_scope(scope, cx);
                            }))
                            .child(scope.label())
                    },
                )),
        ))
        .child(setting_row(
            "Exclude Build & Cache Folders",
            "Skip node_modules, .git, target, DerivedData, and Caches in global search.",
            t,
            toggle_switch(
                "toggle-exclude-noise",
                exclude_noise,
                t,
                cx.listener(|this, _, _, cx| {
                    this.settings_store.settings.exclude_build_cache_in_search =
                        !this.settings_store.settings.exclude_build_cache_in_search;
                    let _ = this.settings_store.save();
                    this.search_cache.clear();
                    if this.is_global_search_active() {
                        this.run_hybrid_search(cx);
                    } else {
                        cx.notify();
                    }
                }),
            ),
        ))
}

fn render_shortcuts_section(app: &VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let recording = app.recording_shortcut;
    let has_overrides = !app.settings_store.settings.shortcut_overrides.is_empty();

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(section_heading(
                    "Keyboard Shortcuts",
                    "Click any shortcut and press a new key combination. Press Esc to cancel.",
                    t,
                ))
                .when(has_overrides, |el| {
                    el.child(
                        div()
                            .id("btn-reset-all-shortcuts")
                            .flex_shrink_0()
                            .px(px(9.0))
                            .py(px(4.0))
                            .rounded(px(6.0))
                            .bg(t.pill_bg)
                            .hover(move |s| s.bg(t.pill_hover_bg))
                            .border_1()
                            .border_color(t.border_subtle)
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_primary)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reset_all_shortcuts(cx);
                            }))
                            .child("Reset All"),
                    )
                }),
        )
        .children(ShortcutCategory::ALL.into_iter().map(|cat| {
            let actions: Vec<ShortcutAction> = ShortcutAction::in_category(cat).collect();
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w_full()
                .gap(px(5.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_muted)
                        .child(cat.label()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .w_full()
                        .rounded(px(8.0))
                        .bg(t.card_bg)
                        .border_1()
                        .border_color(t.border_subtle)
                        .overflow_hidden()
                        .children(actions.into_iter().enumerate().map(|(row_idx, action)| {
                            let is_recording = recording == Some(action);
                            let spec = app.settings_store.settings.binding_for(action).to_string();
                            let is_bound = !spec.is_empty();
                            let is_customized =
                                app.settings_store.settings.is_shortcut_customized(action);
                            let keycap_label = if is_recording {
                                "Press keys…".to_string()
                            } else {
                                format_shortcut_display(&spec)
                            };
                            let action_id = action as usize;

                            div()
                                .flex()
                                .flex_row()
                                .flex_shrink_0()
                                .items_center()
                                .justify_between()
                                .w_full()
                                .px(px(10.0))
                                .py(px(6.0))
                                .gap(px(8.0))
                                .when(row_idx > 0, |row| {
                                    row.border_t_1().border_color(t.border_subtle)
                                })
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .whitespace_nowrap()
                                                .truncate()
                                                .text_color(t.text_primary)
                                                .child(action.label()),
                                        )
                                        .when(is_customized, |row| {
                                            row.child(
                                                div()
                                                    .flex_shrink_0()
                                                    .size(px(5.0))
                                                    .rounded(px(999.0))
                                                    .bg(t.folder_color),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_shrink_0()
                                        .items_center()
                                        .gap(px(4.0))
                                        .child(
                                            div()
                                                .id(("sc-bind", action_id))
                                                .min_w(px(54.0))
                                                .px(px(8.0))
                                                .py(px(3.0))
                                                .rounded(px(5.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .bg(if is_recording {
                                                    t.pill_active_bg
                                                } else {
                                                    t.pill_bg
                                                })
                                                .hover(move |s| {
                                                    s.bg(if is_recording {
                                                        t.pill_active_bg
                                                    } else {
                                                        t.pill_hover_bg
                                                    })
                                                })
                                                .border_1()
                                                .border_color(if is_recording {
                                                    t.pill_active_bg
                                                } else if is_customized {
                                                    t.border_specular
                                                } else {
                                                    t.border_subtle
                                                })
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .whitespace_nowrap()
                                                .text_color(if is_recording {
                                                    t.text_on_accent
                                                } else if is_bound {
                                                    t.text_primary
                                                } else {
                                                    t.text_muted
                                                })
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    window.focus(&this.focus_handle, cx);
                                                    if this.recording_shortcut == Some(action) {
                                                        this.cancel_recording_shortcut(cx);
                                                    } else {
                                                        this.start_recording_shortcut(action, cx);
                                                    }
                                                }))
                                                .child(keycap_label),
                                        )
                                        .when(is_customized && !is_recording, |row| {
                                            row.child(
                                                div()
                                                    .id(("sc-reset", action_id))
                                                    .px(px(6.0))
                                                    .py(px(3.0))
                                                    .rounded(px(5.0))
                                                    .hover(move |s| s.bg(t.pill_hover_bg))
                                                    .text_xs()
                                                    .text_color(t.text_muted)
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.reset_shortcut(action, cx);
                                                    }))
                                                    .child("Reset"),
                                            )
                                        })
                                        .when(is_bound && !is_recording, |row| {
                                            row.child(
                                                div()
                                                    .id(("sc-unbind", action_id))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .size(px(20.0))
                                                    .rounded(px(5.0))
                                                    .hover(move |s| s.bg(t.pill_hover_bg))
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.unbind_shortcut(action, cx);
                                                    }))
                                                    .child(icons::icon(
                                                        icons::CLOSE,
                                                        10.0,
                                                        t.text_muted,
                                                    )),
                                            )
                                        }),
                                )
                        })),
                )
        }))
}

fn render_folders_section(app: &mut VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let mut custom_icons: Vec<(std::path::PathBuf, FolderIconOverride)> = app
        .settings_store
        .settings
        .custom_folder_icons
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    custom_icons.sort_by(|a, b| a.0.cmp(&b.0));

    let pinned = app.workspaces.projects.clone();
    let cache_bytes = app.thumbnail_cache.current_bytes() + app.file_icon_cache.current_bytes();

    let custom_rows: Vec<_> = custom_icons
        .into_iter()
        .enumerate()
        .map(|(idx, (folder_path, ov))| {
            let folder_name = vitro_core::tabs::title_for_path(&folder_path);
            let folder_for_edit = folder_path.clone();
            let folder_for_reset = folder_path.clone();
            let subtitle = match &ov {
                FolderIconOverride::Preset(id) => format!("Preset · {}", icons::preset_label(id)),
                FolderIconOverride::ImageFile(_) => "Custom image".to_string(),
            };
            let icon_el = match &ov {
                FolderIconOverride::Preset(id) => {
                    let bytes = icons::preset_icon_bytes(id).unwrap_or(icons::FOLDER_SMALL);
                    icons::icon(bytes, 16.0, t.folder_color).into_any_element()
                }
                FolderIconOverride::ImageFile(img_path) => {
                    if let Some(rimg) = app.load_custom_folder_image(img_path) {
                        img(ImageSource::Render(rimg))
                            .size(px(18.0))
                            .rounded(px(3.0))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else {
                        icons::icon(icons::FOLDER_SMALL, 16.0, t.folder_color).into_any_element()
                    }
                }
            };
            div()
                .id(("settings-custom-icon", idx))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(7.0))
                .bg(t.card_bg)
                .border_1()
                .border_color(t.border_subtle)
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_1()
                        .min_w_0()
                        .gap(px(8.0))
                        .child(icon_el)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .whitespace_nowrap()
                                        .truncate()
                                        .text_color(t.text_primary)
                                        .child(folder_name),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .whitespace_nowrap()
                                        .truncate()
                                        .text_color(t.text_muted)
                                        .child(subtitle),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .id(("edit-custom-icon", idx))
                                .px(px(7.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .bg(t.pill_bg)
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .text_xs()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_settings_open(false, cx);
                                    this.open_icon_picker(folder_for_edit.clone(), cx);
                                }))
                                .child("Change"),
                        )
                        .child(
                            div()
                                .id(("del-custom-icon", idx))
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(22.0))
                                .rounded(px(5.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.reset_folder_icon(&folder_for_reset, cx);
                                }))
                                .child(icons::icon(icons::CLOSE, 11.0, t.text_muted)),
                        ),
                )
        })
        .collect();

    let has_custom_icons = !custom_rows.is_empty();
    let has_pinned = !pinned.is_empty();

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .gap(px(16.0))
        // Custom folder icons
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(section_heading(
                            "Custom Folder Icons",
                            "Right-click any folder or pick one below to assign a preset or image.",
                            t,
                        ))
                        .child(
                            div()
                                .id("btn-settings-add-folder-icon")
                                .flex_shrink_0()
                                .px(px(9.0))
                                .py(px(4.0))
                                .rounded(px(6.0))
                                .bg(t.pill_bg)
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.prompt_folder_for_custom_icon(cx);
                                }))
                                .child("Pick Folder…"),
                        ),
                )
                .when(!has_custom_icons, |el| {
                    el.child(
                        div()
                            .px(px(10.0))
                            .py(px(8.0))
                            .rounded(px(7.0))
                            .bg(t.card_bg)
                            .border_1()
                            .border_color(t.border_subtle)
                            .text_xs()
                            .text_color(t.text_muted)
                            .child("No custom folder icons yet."),
                    )
                })
                .children(custom_rows),
        )
        .child(div().flex_shrink_0().h(px(1.0)).w_full().bg(t.border_subtle))
        // Pinned sidebar folders
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(6.0))
                .child(section_heading(
                    "Pinned Sidebar Folders",
                    "Drag folders onto the left sidebar or use Pin to add them.",
                    t,
                ))
                .when(!has_pinned, |el| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(t.text_muted)
                            .child("No pinned folders."),
                    )
                })
                .children(pinned.into_iter().enumerate().map(|(idx, proj)| {
                    let proj_id = proj.id.clone();
                    div()
                        .id(("settings-pin", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(7.0))
                        .bg(t.card_bg)
                        .border_1()
                        .border_color(t.border_subtle)
                        .child(
                            div()
                                .min_w_0()
                                .text_xs()
                                .whitespace_nowrap()
                                .truncate()
                                .text_color(t.text_primary)
                                .child(proj.name),
                        )
                        .child(
                            div()
                                .id(("settings-unpin", idx))
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .text_xs()
                                .text_color(t.text_muted)
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.unpin_workspace(&proj_id, cx);
                                }))
                                .child("Unpin"),
                        )
                })),
        )
        .child(div().flex_shrink_0().h(px(1.0)).w_full().bg(t.border_subtle))
        // Cache & Reset actions
        .child(
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .child("Memory Caches"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_muted)
                                .child(format!("{} cached thumbnails & icons", format_bytes(cache_bytes as u64))),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id("btn-clear-caches")
                                .px(px(10.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(t.pill_bg)
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .text_color(t.text_primary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_all_caches(cx);
                                }))
                                .child("Clear Caches"),
                        )
                        .child(
                            div()
                                .id("btn-reset-settings")
                                .px(px(10.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(t.pill_bg)
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .text_color(t.danger)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.reset_all_settings(window, cx);
                                }))
                                .child("Reset All"),
                        ),
                ),
        )
}

fn section_heading(title: &'static str, subtitle: &'static str, t: VitroTheme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap(px(2.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(title),
        )
        .child(
            div()
                .text_xs()
                .text_color(t.text_muted)
                .child(subtitle),
        )
}

fn setting_row(
    title: &'static str,
    subtitle: &'static str,
    t: VitroTheme,
    control: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .w_full()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(2.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child(subtitle),
                ),
        )
        .child(div().flex_shrink_0().child(control))
}

fn toggle_switch(
    id: &'static str,
    on: bool,
    t: VitroTheme,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .w(px(36.0))
        .h(px(20.0))
        .p(px(2.0))
        .rounded(px(999.0))
        .bg(if on { t.pill_active_bg } else { t.pill_bg })
        .border_1()
        .border_color(if on {
            t.pill_active_bg
        } else {
            t.border_specular
        })
        .justify_end()
        .when(!on, |el| el.justify_start())
        .cursor_pointer()
        .on_click(on_click)
        .child(
            div()
                .size(px(14.0))
                .rounded(px(999.0))
                .bg(if on {
                    t.text_on_accent
                } else {
                    t.text_muted
                }),
        )
}
