use crate::state::VitroApp;
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};
use vitro_core::ViewMode;

pub fn render_header(app: &VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let active_tab_idx = app.tabs.active_index();
    let can_back = app.tabs.active().can_go_back();
    let can_fwd = app.tabs.active().can_go_forward();
    let tabs_snapshot: Vec<(usize, String, bool)> = app
        .tabs
        .tabs()
        .iter()
        .enumerate()
        .map(|(i, tab)| (i, tab.title.clone(), tab.is_shared))
        .collect();
    let tab_count = tabs_snapshot.len();

    let search_text = if app.search_query.is_empty() {
        "Ask Vitro... \"find presentations with blue graphics from last week\"".to_string()
    } else {
        app.search_query.clone()
    };
    let search_placeholder = app.search_query.is_empty();

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .bg(t.header_bg)
        .border_b_1()
        .border_color(t.border_subtle)
        // Row 1: Traffic-light safe chrome, sidebar toggle, nav history, multi-tab strip, view switchers
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .h(px(46.0))
                .pl(px(80.0))
                .pr(px(14.0))
                .gap(px(10.0))
                // Left navigation controls
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id("btn-sidebar-toggle")
                                .px(px(9.0))
                                .py(px(4.0))
                                .rounded(px(8.0))
                                .bg(if app.sidebar_collapsed {
                                    t.accent_soft
                                } else {
                                    t.pill_bg
                                })
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_primary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.sidebar_collapsed = !this.sidebar_collapsed;
                                    cx.notify();
                                }))
                                .child("◫"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .rounded(px(8.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .child(
                                    div()
                                        .id("btn-nav-back")
                                        .px(px(9.0))
                                        .py(px(4.0))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(if can_back {
                                            t.text_primary
                                        } else {
                                            t.text_muted
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.go_back(cx);
                                        }))
                                        .child("‹"),
                                )
                                .child(div().w(px(1.0)).h(px(14.0)).bg(t.border_subtle))
                                .child(
                                    div()
                                        .id("btn-nav-fwd")
                                        .px(px(9.0))
                                        .py(px(4.0))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(if can_fwd {
                                            t.text_primary
                                        } else {
                                            t.text_muted
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.go_forward(cx);
                                        }))
                                        .child("›"),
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
                        .gap(px(5.0))
                        .overflow_hidden()
                        .children(tabs_snapshot.into_iter().map(|(idx, title, is_shared)| {
                            let is_active = idx == active_tab_idx;
                            let label = if is_shared {
                                format!("{title} • Shared")
                            } else {
                                title
                            };
                            div()
                                .id(("tab-item", idx))
                                .flex()
                                .flex_row()
                                .items_center()
                                .flex_shrink_0()
                                .gap(px(6.0))
                                .px(px(11.0))
                                .py(px(5.0))
                                .rounded(px(999.0))
                                .bg(if is_active { t.card_bg } else { t.pill_bg })
                                .border_1()
                                .border_color(if is_active {
                                    t.border_specular
                                } else {
                                    t.border_subtle
                                })
                                .text_xs()
                                .whitespace_nowrap()
                                .font_weight(if is_active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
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
                                .child(label)
                                .when(tab_count > 1, |el| {
                                    el.child(
                                        div()
                                            .id(("tab-close", idx))
                                            .px(px(3.0))
                                            .rounded(px(999.0))
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.close_tab(idx, cx);
                                            }))
                                            .child("×"),
                                    )
                                })
                        }))
                        .child(
                            div()
                                .id("btn-new-tab")
                                .flex_shrink_0()
                                .px(px(9.0))
                                .py(px(4.0))
                                .rounded(px(999.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_new_tab(cx);
                                }))
                                .child("+"),
                        ),
                )
                // Right view-mode switchers + appearance toggle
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
                                .rounded(px(9.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .gap(px(2.0))
                                .children(ViewMode::ALL.into_iter().map(|mode| {
                                    let active = app.view_mode == mode;
                                    div()
                                        .id(("view-mode", mode as usize))
                                        .px(px(8.0))
                                        .py(px(3.0))
                                        .rounded(px(7.0))
                                        .bg(if active {
                                            t.pill_active_bg
                                        } else {
                                            gpui::rgba(0x00000000)
                                        })
                                        .text_xs()
                                        .whitespace_nowrap()
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(if active {
                                            t.text_on_accent
                                        } else {
                                            t.text_secondary
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.view_mode = mode;
                                            if mode == ViewMode::Column {
                                                this.reload_active_directory(cx);
                                            } else {
                                                cx.notify();
                                            }
                                        }))
                                        .child(mode.label())
                                })),
                        )
                        .child(
                            div()
                                .id("btn-theme-toggle")
                                .px(px(9.0))
                                .py(px(4.0))
                                .rounded(px(8.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_appearance(cx);
                                }))
                                .child(if t.dark { "Light" } else { "Dark" }),
                        ),
                ),
        )
        // Row 2: Hybrid "Ask Vitro..." command & natural-language search bar + workspace actions
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .h(px(44.0))
                .px(px(14.0))
                .gap(px(10.0))
                .child(
                    div()
                        .id("ask-vitro-pill")
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_1()
                        .min_w_0()
                        .h(px(32.0))
                        .px(px(12.0))
                        .gap(px(8.0))
                        .rounded(px(999.0))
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
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(t.accent)
                                .child("⌘"),
                        )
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
                                    .flex_shrink_0()
                                    .px(px(7.0))
                                    .py(px(2.0))
                                    .rounded(px(999.0))
                                    .bg(t.pill_bg)
                                    .text_xs()
                                    .whitespace_nowrap()
                                    .text_color(t.text_secondary)
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.search_query.clear();
                                        this.search_hits.clear();
                                        cx.notify();
                                    }))
                                    .child("Clear"),
                            )
                        })
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_muted)
                                .child(format!(
                                    "{} indexed",
                                    app.search_index
                                        .as_ref()
                                        .map(|i| i.indexed_count())
                                        .unwrap_or(0)
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("btn-connect-drive")
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(999.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .whitespace_nowrap()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.connect_drive(cx);
                                }))
                                .child("Connect Drive"),
                        )
                        .child(
                            div()
                                .id("btn-new-workspace")
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(999.0))
                                .bg(t.pill_active_bg)
                                .text_xs()
                                .whitespace_nowrap()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_on_accent)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.pin_current_as_workspace(cx);
                                }))
                                .child("+ New Workspace"),
                        ),
                ),
        )
}
