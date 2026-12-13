use crate::icons;
use crate::state::{SearchScope, VitroApp};
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};
use vitro_core::ViewMode;

pub fn render_header(app: &VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let active_tab_idx = app.tabs.active_index();
    let can_back = app.tabs.active().can_go_back();
    let can_fwd = app.tabs.active().can_go_forward();
    let tabs_snapshot: Vec<(usize, vitro_core::TabId, String)> = app
        .tabs
        .tabs()
        .iter()
        .enumerate()
        .map(|(i, tab)| (i, tab.id, tab.title.clone()))
        .collect();
    let tab_count = tabs_snapshot.len();

    // Interleave active tabs with any closing ghost tabs at their original slots for smooth shrink-out.
    enum VisualTab {
        Live {
            idx: usize,
            id: vitro_core::TabId,
            title: String,
            open_t: f32,
        },
        Closing {
            id: vitro_core::TabId,
            title: String,
            close_t: f32,
        },
    }
    let mut visual_tabs: Vec<VisualTab> = Vec::with_capacity(tab_count + app.closing_tabs.len());
    let mut closing_by_slot: Vec<(usize, vitro_core::TabId, String, f32)> = app
        .closing_tabs
        .iter()
        .map(|c| (c.insert_index, c.id, c.title.clone(), c.tween.value()))
        .collect();
    closing_by_slot.sort_by_key(|c| c.0);
    let mut ci = 0usize;
    for (idx, id, title) in tabs_snapshot {
        while ci < closing_by_slot.len() && closing_by_slot[ci].0 <= idx {
            let (_, cid, ref ctitle, ct) = closing_by_slot[ci];
            visual_tabs.push(VisualTab::Closing {
                id: cid,
                title: ctitle.clone(),
                close_t: ct,
            });
            ci += 1;
        }
        let open_t = app
            .tab_open_anims
            .get(&id)
            .map(|tw| tw.value())
            .unwrap_or(1.0);
        visual_tabs.push(VisualTab::Live {
            idx,
            id,
            title,
            open_t,
        });
    }
    while ci < closing_by_slot.len() {
        let (_, cid, ref ctitle, ct) = closing_by_slot[ci];
        visual_tabs.push(VisualTab::Closing {
            id: cid,
            title: ctitle.clone(),
            close_t: ct,
        });
        ci += 1;
    }
    let current_is_pinned = app.workspaces.is_pinned(&app.current_dir());

    let search_placeholder = app.search_query.is_empty();
    let search_text = if search_placeholder {
        if app.search_scope == SearchScope::Everywhere {
            "Search Mac…".to_string()
        } else {
            "Filter folder…".to_string()
        }
    } else {
        app.search_query.clone()
    };
    let is_global_scope = app.search_scope == SearchScope::Everywhere;

    let view_modes: [(ViewMode, &'static [u8]); 4] = [
        (ViewMode::Grid, icons::VIEW_GRID),
        (ViewMode::List, icons::VIEW_LIST),
        (ViewMode::Column, icons::VIEW_COLUMNS),
        (ViewMode::Gallery, icons::VIEW_GALLERY),
    ];
    let effective_mode = if app.view_mode == ViewMode::Split {
        ViewMode::Grid
    } else {
        app.view_mode
    };

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .bg(t.header_bg)
        .border_b_1()
        .border_color(t.border_subtle)
        // Row 1: Traffic-light clearance, sidebar toggle, back/fwd, tabs, view modes, inspector, theme
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .h(px(42.0))
                .pl(px(78.0))
                .pr(px(12.0))
                .gap(px(8.0))
                // Left navigation controls
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(5.0))
                        .child(
                            div()
                                .id("btn-sidebar-toggle")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(26.0))
                                .rounded(px(6.0))
                                .bg(if !app.sidebar_collapsed {
                                    t.pill_bg
                                } else {
                                    gpui::rgba(0x00000000)
                                })
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_sidebar(cx);
                                }))
                                .child(icons::icon(
                                    icons::SIDEBAR,
                                    14.0,
                                    if !app.sidebar_collapsed {
                                        t.text_primary
                                    } else {
                                        t.text_muted
                                    },
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(1.0))
                                .child(
                                    div()
                                        .id("btn-nav-back")
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(px(24.0))
                                        .rounded(px(6.0))
                                        .hover(move |s| s.bg(t.pill_hover_bg))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.go_back(cx);
                                        }))
                                        .child(icons::icon(
                                            icons::CHEVRON_LEFT,
                                            14.0,
                                            if can_back {
                                                t.text_primary
                                            } else {
                                                t.text_muted
                                            },
                                        )),
                                )
                                .child(
                                    div()
                                        .id("btn-nav-fwd")
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(px(24.0))
                                        .rounded(px(6.0))
                                        .hover(move |s| s.bg(t.pill_hover_bg))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.go_forward(cx);
                                        }))
                                        .child(icons::icon(
                                            icons::CHEVRON_RIGHT,
                                            14.0,
                                            if can_fwd {
                                                t.text_primary
                                            } else {
                                                t.text_muted
                                            },
                                        )),
                                ),
                        ),
                )
                // Center multi-tab folder strip
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_1()
                        .min_w_0()
                        .gap(px(4.0))
                        .overflow_hidden()
                        .children(visual_tabs.into_iter().map(|vtab| match vtab {
                            VisualTab::Live {
                                idx,
                                id,
                                title,
                                open_t,
                            } => {
                                let is_active = idx == active_tab_idx;
                                let animating = open_t < 0.999;
                                div()
                                    .id(("tab-item", id as usize))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .flex_shrink_0()
                                    .max_w(px((170.0 * open_t).max(0.0)))
                                    .gap(px(6.0 * open_t))
                                    .px(px(10.0 * open_t))
                                    .py(px(4.0))
                                    .rounded(px(6.0))
                                    .overflow_hidden()
                                    .when(animating, |el| el.opacity(open_t))
                                    .bg(if is_active {
                                        t.pill_bg
                                    } else {
                                        gpui::rgba(0x00000000)
                                    })
                                    .hover(move |s| {
                                        s.bg(if is_active {
                                            t.pill_bg
                                        } else {
                                            t.pill_hover_bg
                                        })
                                    })
                                    .border_1()
                                    .border_color(if is_active {
                                        t.border_subtle
                                    } else {
                                        gpui::rgba(0x00000000)
                                    })
                                    .text_xs()
                                    .font_weight(if is_active {
                                        FontWeight::MEDIUM
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if is_active {
                                        t.text_primary
                                    } else {
                                        t.text_secondary
                                    })
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.switch_tab(idx, cx);
                                    }))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .whitespace_nowrap()
                                            .truncate()
                                            .child(title),
                                    )
                                    .when(tab_count > 1, |el| {
                                        el.child(
                                            div()
                                                .id(("tab-close", id as usize))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .flex_shrink_0()
                                                .size(px(14.0))
                                                .rounded(px(4.0))
                                                .hover(move |s| s.bg(t.pill_hover_bg))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.close_tab(idx, cx);
                                                }))
                                                .child(icons::icon(icons::CLOSE, 10.0, t.text_muted)),
                                        )
                                    })
                                    .into_any_element()
                            }
                            VisualTab::Closing { id, title, close_t } => div()
                                .id(("tab-closing", id as usize))
                                .flex()
                                .flex_row()
                                .items_center()
                                .flex_shrink_0()
                                .max_w(px((140.0 * close_t).max(0.0)))
                                .px(px(10.0 * close_t))
                                .py(px(4.0))
                                .rounded(px(6.0))
                                .overflow_hidden()
                                .opacity(close_t)
                                .bg(t.pill_bg)
                                .text_xs()
                                .text_color(t.text_muted)
                                .child(
                                    div()
                                        .min_w_0()
                                        .whitespace_nowrap()
                                        .truncate()
                                        .child(title),
                                )
                                .into_any_element(),
                        }))
                        .child(
                            div()
                                .id("btn-new-tab")
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .size(px(24.0))
                                .rounded(px(6.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_new_tab(cx);
                                }))
                                .child(icons::icon(icons::PLUS, 13.0, t.text_secondary)),
                        ),
                )
                // Right view-mode switcher + Quick View toggle + monochrome Light/Dark toggle
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(6.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .p(px(2.0))
                                .rounded(px(7.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .gap(px(2.0))
                                .children(view_modes.into_iter().map(|(mode, icon_bytes)| {
                                    let active = effective_mode == mode;
                                    div()
                                        .id(("view-mode", mode as usize))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(px(24.0))
                                        .rounded(px(5.0))
                                        .bg(if active {
                                            t.pill_active_bg
                                        } else {
                                            gpui::rgba(0x00000000)
                                        })
                                        .hover(move |s| {
                                            s.bg(if active {
                                                t.pill_active_bg
                                            } else {
                                                t.pill_hover_bg
                                            })
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_view_mode(mode, cx);
                                        }))
                                        .child(icons::icon(
                                            icon_bytes,
                                            13.0,
                                            if active {
                                                t.text_on_accent
                                            } else {
                                                t.text_secondary
                                            },
                                        ))
                                })),
                        )
                        .child(
                            div()
                                .id("btn-inspector-toggle")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(26.0))
                                .rounded(px(6.0))
                                .bg(if app.inspector_open {
                                    t.pill_active_bg
                                } else {
                                    t.pill_bg
                                })
                                .border_1()
                                .border_color(t.border_subtle)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_inspector(cx);
                                }))
                                .child(icons::icon(
                                    icons::INSPECTOR,
                                    14.0,
                                    if app.inspector_open {
                                        t.text_on_accent
                                    } else {
                                        t.text_secondary
                                    },
                                )),
                        )
                        .child(
                            div()
                                .id("btn-theme-toggle")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(26.0))
                                .rounded(px(6.0))
                                .bg(t.pill_bg)
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .border_1()
                                .border_color(t.border_subtle)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_appearance(window, cx);
                                }))
                                .child(icons::icon(
                                    if t.dark { icons::SUN } else { icons::MOON },
                                    13.5,
                                    t.text_secondary,
                                )),
                        )
                        .child(
                            div()
                                .id("btn-open-settings")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(26.0))
                                .rounded(px(6.0))
                                .bg(if app.settings_open {
                                    t.pill_active_bg
                                } else {
                                    t.pill_bg
                                })
                                .hover(move |s| {
                                    s.bg(if app.settings_open {
                                        t.pill_active_bg
                                    } else {
                                        t.pill_hover_bg
                                    })
                                })
                                .border_1()
                                .border_color(t.border_subtle)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_settings(cx);
                                }))
                                .child(icons::icon(
                                    icons::SETTINGS,
                                    13.5,
                                    if app.settings_open {
                                        t.text_on_accent
                                    } else {
                                        t.text_secondary
                                    },
                                )),
                        ),
                ),
        )
        // Row 2: Minimal search input + compact Pin folder button
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .h(px(38.0))
                .px(px(12.0))
                .gap(px(8.0))
                .child(
                    div()
                        .id("ask-vitro-pill")
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_1()
                        .min_w_0()
                        .h(px(28.0))
                        .px(px(10.0))
                        .gap(px(7.0))
                        .rounded(px(7.0))
                        .bg(t.input_bg)
                        .border_1()
                        .border_color(if app.search_focused {
                            t.border_selected
                        } else {
                            t.border_subtle
                        })
                        .cursor_text()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.search_focused = true;
                            this.renaming_path = None;
                            cx.notify();
                        }))
                        .child(icons::icon(icons::SEARCH, 13.0, t.text_muted))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_xs()
                                .whitespace_nowrap()
                                .truncate()
                                .text_color(if search_placeholder {
                                    t.text_muted
                                } else {
                                    t.text_primary
                                })
                                .child(if app.search_focused && !search_placeholder {
                                    format!("{search_text}|")
                                } else {
                                    search_text
                                }),
                        )
                        .when(!app.search_query.is_empty(), |el| {
                            el.child(
                                div()
                                    .id("btn-clear-search")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_shrink_0()
                                    .size(px(18.0))
                                    .rounded(px(4.0))
                                    .hover(move |s| s.bg(t.pill_hover_bg))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.search_query.clear();
                                        this.search_hits.clear();
                                        this.global_search_results.clear();
                                        this.search_loading = false;
                                        this.search_focused = false;
                                        this.search_epoch = this.search_epoch.wrapping_add(1);
                                        cx.notify();
                                    }))
                                    .child(icons::icon(icons::CLOSE, 11.0, t.text_secondary)),
                            )
                        })
                        .child(
                            div()
                                .id("btn-search-scope")
                                .flex_shrink_0()
                                .px(px(6.0))
                                .py(px(1.5))
                                .rounded(px(4.0))
                                .bg(t.pill_bg)
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    let next = if this.search_scope == SearchScope::Everywhere {
                                        SearchScope::CurrentFolder
                                    } else {
                                        SearchScope::Everywhere
                                    };
                                    this.set_search_scope(next, cx);
                                }))
                                .child(if is_global_scope { "Everywhere" } else { "Folder" }),
                        ),
                )
                .child(
                    div()
                        .id("btn-pin-folder")
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(5.0))
                        .h(px(28.0))
                        .px(px(10.0))
                        .rounded(px(7.0))
                        .bg(if current_is_pinned {
                            t.accent_soft
                        } else {
                            t.pill_bg
                        })
                        .hover(move |s| s.bg(t.pill_hover_bg))
                        .border_1()
                        .border_color(if current_is_pinned {
                            t.border_specular
                        } else {
                            t.border_subtle
                        })
                        .text_xs()
                        .whitespace_nowrap()
                        .text_color(if current_is_pinned {
                            t.text_primary
                        } else {
                            t.text_secondary
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_pin_current_folder(cx);
                        }))
                        .child(icons::icon(
                            icons::PIN,
                            12.0,
                            if current_is_pinned {
                                t.text_primary
                            } else {
                                t.text_muted
                            },
                        ))
                        .child(if current_is_pinned { "Pinned" } else { "Pin" }),
                ),
        )
}
