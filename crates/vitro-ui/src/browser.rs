use crate::icons;
use crate::state::{DragGhost, DraggedFile, SearchScope, VitroApp};
use gpui::{
    Context, ExternalPaths, FontWeight, ImageSource, IntoElement, MouseButton, ObjectFit, div, img,
    prelude::*, px, uniform_list,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use vitro_core::{
    FileEntry, FileKind, FilterChip, FolderIconOverride, ListDensity, SortDirection, SortField,
    ViewMode,
};

pub fn render_browser_pane(app: &mut VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let global_search = app.is_global_search_active();
    let display_entries = if global_search {
        app.global_search_results.clone()
    } else {
        app.filtered_display_entries()
    };
    let total_entries = display_entries.len();
    let current_dir = app.current_dir();
    let view_mode = app.view_mode;
    let breadcrumbs = build_breadcrumbs(&current_dir);

    let filter_chips = vec![
        FilterChip::Images,
        FilterChip::Pdfs,
        FilterChip::ThisWeek,
        FilterChip::Models3D,
        FilterChip::Media,
    ];

    let filter_t = app.filter_bar_anim.value();
    let rename_t = app.rename_bar_anim.value();
    let rename_buf = app.rename_buffer.clone();
    let has_active_filters = !app.active_filters.is_empty();
    let path_just_copied = app.is_dir_path_recently_copied();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(t.content_bg)
        .overflow_hidden()
        .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
            this.accept_external_drop(paths.paths(), cx);
        }))
        // Compact single-line path breadcrumb + actions bar
        .child(
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .h(px(36.0))
                .px(px(12.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_1()
                        .min_w_0()
                        .gap(px(4.0))
                        .overflow_hidden()
                        .child(
                            div()
                                .id("btn-up-dir")
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .size(px(22.0))
                                .rounded(px(5.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.go_parent(cx);
                                }))
                                .child(icons::icon(icons::ARROW_UP, 12.5, t.text_secondary)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .flex_1()
                                .min_w_0()
                                .gap(px(2.0))
                                .overflow_hidden()
                                .children(breadcrumbs.into_iter().enumerate().map(
                                    |(idx, (label, path, is_last))| {
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(2.0))
                                            .when(idx > 0, |el| {
                                                el.child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(t.text_muted)
                                                        .child("/"),
                                                )
                                            })
                                            .child(
                                                div()
                                                    .id(("crumb", idx))
                                                    .px(px(4.0))
                                                    .py(px(2.0))
                                                    .rounded(px(4.0))
                                                    .hover(move |s| s.bg(t.pill_hover_bg))
                                                    .text_xs()
                                                    .whitespace_nowrap()
                                                    .font_weight(if is_last {
                                                        FontWeight::MEDIUM
                                                    } else {
                                                        FontWeight::NORMAL
                                                    })
                                                    .text_color(if is_last {
                                                        t.text_primary
                                                    } else {
                                                        t.text_muted
                                                    })
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.navigate_to(path.clone(), cx);
                                                    }))
                                                    .child(label),
                                            )
                                    },
                                )),
                        )
                        .child(
                            div()
                                .id("btn-copy-cur-dir")
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .size(px(22.0))
                                .rounded(px(5.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.copy_current_dir_path(cx);
                                }))
                                .child(icons::icon(
                                    if path_just_copied {
                                        icons::CHECK
                                    } else {
                                        icons::COPY
                                    },
                                    12.5,
                                    if path_just_copied {
                                        t.folder_color
                                    } else {
                                        t.text_muted
                                    },
                                )),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_muted)
                                .child(format!("{total_entries}")),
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
                                .id("btn-new-folder-bar")
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .px(px(7.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.create_new_folder(cx);
                                }))
                                .child(icons::icon(icons::FOLDER_PLUS, 13.0, t.text_secondary))
                                .child("New"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .rounded(px(5.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .child(
                                    div()
                                        .id("btn-sort-cycle")
                                        .px(px(7.0))
                                        .py(px(3.0))
                                        .rounded_l(px(5.0))
                                        .hover(move |s| s.bg(t.pill_hover_bg))
                                        .text_xs()
                                        .whitespace_nowrap()
                                        .text_color(t.text_secondary)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let next = match this.sort_field {
                                                SortField::Name => SortField::Modified,
                                                SortField::Modified => SortField::Size,
                                                SortField::Size => SortField::Kind,
                                                SortField::Kind => SortField::Name,
                                            };
                                            this.set_sort_field(next, cx);
                                        }))
                                        .child(sort_field_label(app.sort_field)),
                                )
                                .child(div().w(px(1.0)).h(px(12.0)).bg(t.border_subtle))
                                .child(
                                    div()
                                        .id("btn-sort-dir")
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .px(px(5.0))
                                        .py(px(3.0))
                                        .rounded_r(px(5.0))
                                        .hover(move |s| s.bg(t.pill_hover_bg))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_sort_direction(cx);
                                        }))
                                        .child(icons::icon(
                                            if app.sort_direction == SortDirection::Ascending {
                                                icons::ARROW_UP
                                            } else {
                                                icons::ARROW_DOWN
                                            },
                                            11.0,
                                            t.text_secondary,
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .id("btn-toggle-filters")
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .px(px(7.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .bg(if !app.filters_collapsed || has_active_filters {
                                    t.accent_soft
                                } else {
                                    gpui::rgba(0x00000000)
                                })
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(if !app.filters_collapsed || has_active_filters {
                                    t.text_primary
                                } else {
                                    t.text_secondary
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_filters(cx);
                                }))
                                .child(icons::icon(icons::SLIDERS, 12.0, t.text_secondary))
                                .child(if has_active_filters {
                                    format!("Filter ({})", app.active_filters.len())
                                } else {
                                    "Filter".to_string()
                                }),
                        ),
                ),
        )
        // Smoothly animated collapsible filter chip bar
        .when(filter_t > 0.005, |el| {
            el.child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .w_full()
                    .h(px(34.0 * filter_t))
                    .overflow_hidden()
                    .opacity(filter_t)
                    .border_b_1()
                    .border_color(t.border_subtle)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .w_full()
                            .h(px(34.0))
                            .px(px(12.0))
                            .gap(px(5.0))
                            .children(filter_chips.into_iter().enumerate().map(|(idx, chip)| {
                                let active = app.active_filters.contains(&chip);
                                let label = chip.label();
                                div()
                                    .id(("filter-chip", idx))
                                    .flex_shrink_0()
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .bg(if active { t.pill_active_bg } else { t.pill_bg })
                                    .hover(move |s| {
                                        s.bg(if active {
                                            t.pill_active_bg
                                        } else {
                                            t.pill_hover_bg
                                        })
                                    })
                                    .border_1()
                                    .border_color(if active {
                                        t.pill_active_bg
                                    } else {
                                        t.border_subtle
                                    })
                                    .text_xs()
                                    .whitespace_nowrap()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(if active {
                                        t.text_on_accent
                                    } else {
                                        t.text_secondary
                                    })
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toggle_filter(chip.clone(), cx);
                                        if this.is_global_search_active() {
                                            this.search_cache.clear();
                                            this.run_hybrid_search(cx);
                                        }
                                    }))
                                    .child(label)
                            }))
                            .when(has_active_filters, |row| {
                                row.child(
                                    div()
                                        .id("btn-reset-filters")
                                        .px(px(7.0))
                                        .py(px(3.0))
                                        .rounded(px(5.0))
                                        .hover(move |s| s.bg(t.pill_hover_bg))
                                        .text_xs()
                                        .text_color(t.text_muted)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.clear_filters(cx);
                                        }))
                                        .child("Clear"),
                                )
                            }),
                    ),
            )
        })
        // Smoothly animated inline rename bar
        .when(rename_t > 0.005, |el| {
            el.child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .w_full()
                    .h(px(34.0 * rename_t))
                    .overflow_hidden()
                    .opacity(rename_t)
                    .bg(t.pill_bg)
                    .border_b_1()
                    .border_color(t.border_specular)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .w_full()
                            .h(px(34.0))
                            .px(px(12.0))
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .whitespace_nowrap()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text_primary)
                                    .child(format!("Rename: {rename_buf}|")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_shrink_0()
                                    .gap(px(5.0))
                                    .child(
                                        div()
                                            .id("btn-rename-apply")
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded(px(5.0))
                                            .bg(t.pill_active_bg)
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(t.text_on_accent)
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.commit_rename(cx);
                                            }))
                                            .child("Save"),
                                    )
                                    .child(
                                        div()
                                            .id("btn-rename-cancel")
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded(px(5.0))
                                            .bg(t.card_bg)
                                            .border_1()
                                            .border_color(t.border_subtle)
                                            .text_xs()
                                            .text_color(t.text_secondary)
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.cancel_rename(cx);
                                            }))
                                            .child("Cancel"),
                                    ),
                            ),
                    ),
            )
        })
        // Main virtualized content area (global Spotlight search or active directory view)
        .child(if global_search {
            render_global_search_results(app, display_entries, cx).into_any_element()
        } else {
            render_view_body(app, display_entries, view_mode, cx)
        })
}

/// Fast, full-width virtualized global Spotlight search results view (files & folders across Mac).
fn render_global_search_results(
    app: &VitroApp,
    entries: Vec<FileEntry>,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let count = entries.len();
    let loading = app.search_loading;
    let entries_arc = Arc::new(entries);
    let scroll_handle = app.list_scroll.clone();
    let entity = cx.entity().clone();
    let home_dir = std::env::var_os("HOME").map(PathBuf::from);

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .w_full()
                .px(px(14.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .text_xs()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_secondary)
                                .child(if loading && count == 0 {
                                    "Searching Mac…".to_string()
                                } else if loading {
                                    format!("{count} results · updating…")
                                } else if count == 1 {
                                    "1 result across Mac".to_string()
                                } else {
                                    format!("{count} results across Mac")
                                }),
                        ),
                )
                .child(
                    div()
                        .id("btn-switch-local-scope")
                        .px(px(7.0))
                        .py(px(2.0))
                        .rounded(px(4.0))
                        .hover(move |s| s.bg(t.pill_hover_bg))
                        .text_color(t.text_muted)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_search_scope(SearchScope::CurrentFolder, cx);
                        }))
                        .child("Filter this folder only"),
                ),
        )
        .child(if count == 0 && !loading {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap(px(4.0))
                .p(px(28.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_secondary)
                        .child("No matching files or folders"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child("Try another keyword, extension (ext:pdf), or kind (kind:folder)"),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .px(px(6.0))
                .py(px(4.0))
                .child(
                    uniform_list("vitro-global-search-list", count, move |range, _window, cx| {
                        let entries_arc = Arc::clone(&entries_arc);
                        let home_dir = home_dir.clone();
                        let mut rows = Vec::with_capacity(range.len());

                        entity.update(cx, |app, cx| {
                            let t = app.theme;
                            for idx in range {
                                let entry = &entries_arc[idx];
                                let selected = app.selected_paths.contains(&entry.path);
                                let path = entry.path.clone();
                                let path_right = entry.path.clone();
                                let is_dir = entry.is_dir;
                                let is_app = entry.extension == "app";
                                let parent_label = format_compact_parent(
                                    entry.path.parent(),
                                    home_dir.as_deref(),
                                );
                                let drag_payload = make_drag_payload(entry, t);

                                rows.push(
                                    div()
                                        .id(("gsearch-row", idx))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .w_full()
                                        .h(px(42.0))
                                        .px(px(8.0))
                                        .gap(px(10.0))
                                        .rounded(px(6.0))
                                        .bg(if selected {
                                            t.card_selected_bg
                                        } else {
                                            gpui::rgba(0x00000000)
                                        })
                                        .hover(move |s| {
                                            s.bg(if selected {
                                                t.card_selected_bg
                                            } else {
                                                t.pill_hover_bg
                                            })
                                        })
                                        .cursor_pointer()
                                        .on_drag(drag_payload, |drag, _, _, cx| {
                                            cx.new(|_| DragGhost {
                                                label: drag.label.clone(),
                                                bg: drag.bg,
                                                fg: drag.fg,
                                            })
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(
                                                move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                                    if ev.click_count >= 2 {
                                                        if is_dir && !is_app {
                                                            this.navigate_to(path.clone(), cx);
                                                        } else {
                                                            this.select_path(
                                                                path.clone(),
                                                                false,
                                                                cx,
                                                            );
                                                            this.open_selected(cx);
                                                        }
                                                    } else {
                                                        this.select_path(path.clone(), false, cx);
                                                    }
                                                },
                                            ),
                                        )
                                        .on_mouse_down(
                                            MouseButton::Right,
                                            cx.listener(
                                                move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                                    this.select_for_context_menu(
                                                        path_right.clone(),
                                                        cx,
                                                    );
                                                    this.open_context_menu(ev.position, cx);
                                                },
                                            ),
                                        )
                                        .child(render_entry_icon(app, entry, 20.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .min_w_0()
                                                        .text_xs()
                                                        .whitespace_nowrap()
                                                        .truncate()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(t.text_primary)
                                                        .child(entry.name.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .min_w_0()
                                                        .text_xs()
                                                        .whitespace_nowrap()
                                                        .truncate()
                                                        .text_color(t.text_muted)
                                                        .child(parent_label),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .w(px(100.0))
                                                .flex_shrink_0()
                                                .text_xs()
                                                .whitespace_nowrap()
                                                .truncate()
                                                .text_color(t.text_secondary)
                                                .child(icons::entry_type_label(entry)),
                                        )
                                        .child(
                                            div()
                                                .w(px(68.0))
                                                .flex_shrink_0()
                                                .text_xs()
                                                .whitespace_nowrap()
                                                .text_color(t.text_muted)
                                                .child(entry.subtitle()),
                                        ),
                                );
                            }
                        });
                        rows
                    })
                    .track_scroll(&scroll_handle)
                    .w_full()
                    .h_full(),
                )
                .into_any_element()
        })
}

fn render_view_body(
    app: &mut VitroApp,
    entries: Vec<FileEntry>,
    mode: ViewMode,
    cx: &mut Context<VitroApp>,
) -> gpui::AnyElement {
    let t = app.theme;

    if entries.is_empty() {
        return div()
            .flex()
            .flex_col()
            .flex_1()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .p(px(28.0))
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text_secondary)
                    .child("Empty folder"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(t.text_muted)
                    .child("No items match the current view"),
            )
            .into_any_element();
    }

    match mode {
        ViewMode::List => render_virtualized_list(app, entries, cx).into_any_element(),
        ViewMode::Column => render_miller_columns(app, entries, cx).into_any_element(),
        ViewMode::Gallery => render_gallery_flow(app, entries, cx).into_any_element(),
        ViewMode::Grid | ViewMode::Split => {
            let cols = app.grid_columns();
            render_virtualized_grid(app, entries, cols, cx).into_any_element()
        }
    }
}

/// True viewport-virtualized Grid card browser backed by GPUI `uniform_list`.
fn render_virtualized_grid(
    app: &mut VitroApp,
    entries: Vec<FileEntry>,
    cols: usize,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let row_count = entries.len().div_ceil(cols);
    let entries_arc = Arc::new(entries);
    let scroll_handle = app.list_scroll.clone();
    let entity = cx.entity().clone();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .p(px(12.0))
        .child(
            uniform_list("vitro-grid-virtual", row_count, move |range, _window, cx| {
                let entries_arc = Arc::clone(&entries_arc);
                let mut rows = Vec::with_capacity(range.len());

                entity.update(cx, |app, cx| {
                    for row_idx in range {
                        let start = row_idx * cols;
                        let end = (start + cols).min(entries_arc.len());
                        let mut row_div = div()
                            .flex()
                            .flex_row()
                            .w_full()
                            .gap(px(10.0))
                            .pb(px(10.0));

                        for col_idx in 0..cols {
                            let idx = start + col_idx;
                            if idx < end {
                                let entry = &entries_arc[idx];
                                row_div = row_div.child(render_grid_card(app, entry, idx, cx));
                            } else {
                                row_div = row_div.child(div().flex_1().min_w_0());
                            }
                        }
                        rows.push(row_div);
                    }
                });

                rows
            })
            .track_scroll(&scroll_handle)
            .w_full()
            .h_full(),
        )
}

fn render_grid_card(
    app: &mut VitroApp,
    entry: &FileEntry,
    idx: usize,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let selected = app.selected_paths.contains(&entry.path);
    let path = entry.path.clone();
    let path_right = entry.path.clone();
    let is_dir = entry.is_dir;
    let is_pkg = icons::is_package_entry(entry);
    let is_app = entry.extension == "app";
    let wants_ql_thumb = !is_dir
        && matches!(
            entry.kind,
            FileKind::Image
                | FileKind::Pdf
                | FileKind::Video
                | FileKind::Presentation
                | FileKind::Document
                | FileKind::Model3D
        );
    let thumb = if wants_ql_thumb {
        app.ensure_thumbnail(&entry.path, cx)
    } else {
        None
    };

    let card_bg = if selected {
        t.card_selected_bg
    } else {
        t.card_bg
    };
    let border = if selected {
        t.border_selected
    } else {
        t.border_subtle
    };

    let custom_override = if is_dir {
        app.folder_icon_override(&entry.path)
    } else {
        None
    };

    let preview_area = if is_dir && (!is_pkg || custom_override.is_some()) {
        let visual = match custom_override {
            Some(FolderIconOverride::ImageFile(img_path)) => {
                if let Some(rimg) = app.load_custom_folder_image(&img_path) {
                    img(ImageSource::Render(rimg))
                        .size(px(52.0))
                        .rounded(px(8.0))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    icons::folder_icon_large(48.0, 40.0, t.folder_color).into_any_element()
                }
            }
            Some(FolderIconOverride::Preset(id)) => {
                if let Some(bytes) = icons::preset_icon_bytes(&id) {
                    icons::icon(bytes, 42.0, t.folder_color).into_any_element()
                } else {
                    icons::folder_icon_large(48.0, 40.0, t.folder_color).into_any_element()
                }
            }
            None => icons::folder_icon_large(48.0, 40.0, t.folder_color).into_any_element(),
        };
        div()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(88.0))
            .rounded(px(8.0))
            .bg(t.canvas_bg)
            .child(visual)
            .into_any_element()
    } else if let Some(render_img) = thumb {
        div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(88.0))
            .rounded(px(8.0))
            .bg(t.canvas_bg)
            .overflow_hidden()
            .child(
                img(ImageSource::Render(render_img))
                    .w_full()
                    .h_full()
                    .object_fit(ObjectFit::Contain),
            )
            .into_any_element()
    } else {
        let icon_el = render_entry_icon(app, entry, 44.0);
        div()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(88.0))
            .rounded(px(8.0))
            .bg(t.canvas_bg)
            .child(icon_el)
            .into_any_element()
    };

    let drag_payload = make_drag_payload(entry, t);
    let drop_folder_target = entry.path.clone();

    let card_h = match app.settings_store.settings.density {
        ListDensity::Compact => 146.0,
        ListDensity::Comfortable => 160.0,
    };

    div()
        .id(("grid-card", idx))
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h(px(card_h))
        .p(px(8.0))
        .gap(px(7.0))
        .rounded(px(10.0))
        .bg(card_bg)
        .hover(move |s| s.bg(if selected { card_bg } else { t.card_hover_bg }))
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .on_drag(drag_payload, |drag, _, _, cx| {
            cx.new(|_| DragGhost {
                label: drag.label.clone(),
                bg: drag.bg,
                fg: drag.fg,
            })
        })
        .when(is_dir, |card| {
            card.on_drop(cx.listener(move |this, dragged: &DraggedFile, _, cx| {
                this.drop_move_into_folder(&dragged.path, &drop_folder_target, cx);
            }))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                if ev.click_count >= 2 {
                    if is_dir && !is_app {
                        this.navigate_to(path.clone(), cx);
                    } else {
                        this.select_path(path.clone(), false, cx);
                        this.open_selected(cx);
                    }
                } else {
                    let additive = ev.modifiers.platform || ev.modifiers.shift;
                    this.select_path(path.clone(), additive, cx);
                }
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                this.select_for_context_menu(path_right.clone(), cx);
                this.open_context_menu(ev.position, cx);
            }),
        )
        .child(preview_area)
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .w_full()
                .gap(px(1.0))
                .overflow_hidden()
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_xs()
                        .whitespace_nowrap()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_primary)
                        .child(entry.name.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(4.0))
                        .child(
                            div()
                                .min_w_0()
                                .whitespace_nowrap()
                                .truncate()
                                .text_xs()
                                .text_color(t.text_muted)
                                .child(entry.subtitle()),
                        )
                        .when(!entry.tags.is_empty(), |row| {
                            row.child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap(px(3.0))
                                    .children(entry.tags.iter().take(3).map(|tag| {
                                        div()
                                            .size(px(5.0))
                                            .rounded(px(999.0))
                                            .bg(t.tag_color(tag.color))
                                    })),
                            )
                        }),
                ),
        )
}

/// True viewport-virtualized List view via GPUI `uniform_list` with exact full-width column alignment.
fn render_virtualized_list(
    app: &mut VitroApp,
    entries: Vec<FileEntry>,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let count = entries.len();
    let entries_arc = Arc::new(entries);
    let scroll_handle = app.list_scroll.clone();
    let entity = cx.entity().clone();
    let sort_field = app.sort_field;
    let sort_dir = app.sort_direction;

    let col_indicator = |field: SortField| -> &'static str {
        if sort_field == field {
            if sort_dir == SortDirection::Ascending {
                " ↑"
            } else {
                " ↓"
            }
        } else {
            ""
        }
    };

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .h_full()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .w_full()
                .px(px(14.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text_muted)
                .child(
                    div()
                        .id("col-sort-name")
                        .flex_1()
                        .min_w_0()
                        .pr(px(12.0))
                        .cursor_pointer()
                        .text_color(if sort_field == SortField::Name {
                            t.text_primary
                        } else {
                            t.text_muted
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.click_sort_column(SortField::Name, cx);
                        }))
                        .child(format!("Name{}", col_indicator(SortField::Name))),
                )
                .child(
                    div()
                        .id("col-sort-kind")
                        .w(px(104.0))
                        .flex_shrink_0()
                        .cursor_pointer()
                        .text_color(if sort_field == SortField::Kind {
                            t.text_primary
                        } else {
                            t.text_muted
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.click_sort_column(SortField::Kind, cx);
                        }))
                        .child(format!("Kind{}", col_indicator(SortField::Kind))),
                )
                .child(
                    div()
                        .id("col-sort-size")
                        .w(px(76.0))
                        .flex_shrink_0()
                        .cursor_pointer()
                        .text_color(if sort_field == SortField::Size {
                            t.text_primary
                        } else {
                            t.text_muted
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.click_sort_column(SortField::Size, cx);
                        }))
                        .child(format!("Size{}", col_indicator(SortField::Size))),
                )
                .child(
                    div()
                        .id("col-sort-modified")
                        .w(px(122.0))
                        .flex_shrink_0()
                        .cursor_pointer()
                        .text_color(if sort_field == SortField::Modified {
                            t.text_primary
                        } else {
                            t.text_muted
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.click_sort_column(SortField::Modified, cx);
                        }))
                        .child(format!("Modified{}", col_indicator(SortField::Modified))),
                ),
        )
        .child(
            div().flex_1().min_h_0().w_full().px(px(6.0)).py(px(4.0)).child(
                uniform_list("vitro-list-virtual", count, move |range, _window, cx| {
                    let entries_arc = Arc::clone(&entries_arc);
                    let mut rows = Vec::with_capacity(range.len());

                    entity.update(cx, |app, cx| {
                        let t = app.theme;
                        let row_h = match app.settings_store.settings.density {
                            ListDensity::Compact => 30.0,
                            ListDensity::Comfortable => 36.0,
                        };
                        for idx in range {
                            let entry = &entries_arc[idx];
                            let selected = app.selected_paths.contains(&entry.path);
                            let path = entry.path.clone();
                            let path_right = entry.path.clone();
                            let drop_folder_target = entry.path.clone();
                            let is_dir = entry.is_dir;
                            let is_app = entry.extension == "app";
                            let modified_str = entry
                                .modified
                                .map(|m| m.format("%Y-%m-%d %H:%M").to_string())
                                .unwrap_or_else(|| "—".into());
                            let drag_payload = make_drag_payload(entry, t);

                            rows.push(
                                div()
                                    .id(("list-row", idx))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .w_full()
                                    .h(px(row_h))
                                    .px(px(8.0))
                                    .rounded(px(6.0))
                                    .bg(if selected {
                                        t.card_selected_bg
                                    } else {
                                        gpui::rgba(0x00000000)
                                    })
                                    .hover(move |s| {
                                        s.bg(if selected {
                                            t.card_selected_bg
                                        } else {
                                            t.pill_hover_bg
                                        })
                                    })
                                    .cursor_pointer()
                                    .on_drag(drag_payload, |drag, _, _, cx| {
                                        cx.new(|_| DragGhost {
                                            label: drag.label.clone(),
                                            bg: drag.bg,
                                            fg: drag.fg,
                                        })
                                    })
                                    .when(is_dir, |row| {
                                        row.on_drop(cx.listener(
                                            move |this, dragged: &DraggedFile, _, cx| {
                                                this.drop_move_into_folder(
                                                    &dragged.path,
                                                    &drop_folder_target,
                                                    cx,
                                                );
                                            },
                                        ))
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                            if ev.click_count >= 2 {
                                                if is_dir && !is_app {
                                                    this.navigate_to(path.clone(), cx);
                                                } else {
                                                    this.select_path(path.clone(), false, cx);
                                                    this.open_selected(cx);
                                                }
                                            } else {
                                                let additive =
                                                    ev.modifiers.platform || ev.modifiers.shift;
                                                this.select_path(path.clone(), additive, cx);
                                            }
                                        }),
                                    )
                                    .on_mouse_down(
                                        MouseButton::Right,
                                        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                            this.select_for_context_menu(path_right.clone(), cx);
                                            this.open_context_menu(ev.position, cx);
                                        }),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(8.0))
                                            .pr(px(12.0))
                                            .overflow_hidden()
                                            .child(render_entry_icon(app, entry, 18.0))
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .whitespace_nowrap()
                                                    .truncate()
                                                    .text_xs()
                                                    .font_weight(FontWeight::NORMAL)
                                                    .text_color(t.text_primary)
                                                    .child(entry.name.clone()),
                                            )
                                            .children(entry.tags.iter().take(3).map(|tag| {
                                                div()
                                                    .flex_shrink_0()
                                                    .size(px(5.0))
                                                    .rounded(px(999.0))
                                                    .bg(t.tag_color(tag.color))
                                            })),
                                    )
                                    .child(
                                        div()
                                            .w(px(104.0))
                                            .flex_shrink_0()
                                            .pr(px(8.0))
                                            .text_xs()
                                            .whitespace_nowrap()
                                            .truncate()
                                            .text_color(t.text_secondary)
                                            .child(icons::entry_type_label(entry)),
                                    )
                                    .child(
                                        div()
                                            .w(px(76.0))
                                            .flex_shrink_0()
                                            .pr(px(8.0))
                                            .text_xs()
                                            .whitespace_nowrap()
                                            .text_color(t.text_muted)
                                            .child(entry.subtitle()),
                                    )
                                    .child(
                                        div()
                                            .w(px(122.0))
                                            .flex_shrink_0()
                                            .text_xs()
                                            .whitespace_nowrap()
                                            .text_color(t.text_muted)
                                            .child(modified_str),
                                    ),
                            );
                        }
                    });
                    rows
                })
                .track_scroll(&scroll_handle)
                .w_full()
                .h_full(),
            ),
        )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColumnRole {
    Parent,
    Current,
    Contents,
}

/// Miller-style multi-column view (Parent -> Current -> Selected Folder Children).
fn render_miller_columns(
    app: &mut VitroApp,
    current: Vec<FileEntry>,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let active_dir = app.current_dir();
    let parent_items = app.parent_entries.clone();
    let child_items = app.child_entries.clone();
    let primary_sel = app.primary_selection.clone();
    let parent_pane = render_column_pane(
        "Parent",
        parent_items,
        Some(active_dir),
        ColumnRole::Parent,
        app,
        cx,
    );
    let current_pane = render_column_pane(
        "Current",
        current,
        primary_sel,
        ColumnRole::Current,
        app,
        cx,
    );
    let contents_pane = render_column_pane(
        "Contents",
        child_items,
        None,
        ColumnRole::Contents,
        app,
        cx,
    );

    div()
        .flex()
        .flex_row()
        .flex_1()
        .min_h_0()
        .h_full()
        .overflow_hidden()
        .child(parent_pane)
        .child(div().w(px(1.0)).h_full().bg(t.border_subtle))
        .child(current_pane)
        .child(div().w(px(1.0)).h_full().bg(t.border_subtle))
        .child(contents_pane)
}

fn render_column_pane(
    title: &'static str,
    items: Vec<FileEntry>,
    highlighted: Option<PathBuf>,
    role: ColumnRole,
    app: &mut VitroApp,
    cx: &mut Context<VitroApp>,
) -> gpui::Div {
    let t = app.theme;
    let scroll_id = match role {
        ColumnRole::Parent => "col-scroll-parent",
        ColumnRole::Current => "col-scroll-current",
        ColumnRole::Contents => "col-scroll-contents",
    };
    let item_count = items.len();
    let rows: Vec<_> = items
        .into_iter()
        .enumerate()
        .map(|(idx, entry)| {
            let active = highlighted.as_ref() == Some(&entry.path);
            let path = entry.path.clone();
            let path_right = entry.path.clone();
            let is_dir = entry.is_dir;
            let is_pkg = icons::is_package_entry(&entry);
            let is_app = entry.extension == "app";
            let drag_payload = make_drag_payload(&entry, t);
            let icon_el = render_entry_icon(app, &entry, 16.0);

            div()
                .id((title, idx))
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .w_full()
                .gap(px(6.0))
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .bg(if active {
                    t.card_selected_bg
                } else {
                    gpui::rgba(0x00000000)
                })
                .hover(move |s| {
                    s.bg(if active {
                        t.card_selected_bg
                    } else {
                        t.pill_hover_bg
                    })
                })
                .text_xs()
                .text_color(if active {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .cursor_pointer()
                .on_drag(drag_payload, |drag, _, _, cx| {
                    cx.new(|_| DragGhost {
                        label: drag.label.clone(),
                        bg: drag.bg,
                        fg: drag.fg,
                    })
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| match role {
                        ColumnRole::Parent => {
                            this.navigate_to(path.clone(), cx);
                        }
                        ColumnRole::Current => {
                            if ev.click_count >= 2 {
                                if is_dir && !is_app {
                                    this.navigate_to(path.clone(), cx);
                                } else {
                                    this.select_path(path.clone(), false, cx);
                                    this.open_selected(cx);
                                }
                            } else {
                                this.select_path(path.clone(), false, cx);
                            }
                        }
                        ColumnRole::Contents => {
                            if is_dir && !is_app {
                                this.navigate_to(path.clone(), cx);
                            } else {
                                this.navigate_to(path.clone(), cx);
                                if ev.click_count >= 2 {
                                    this.open_selected(cx);
                                }
                            }
                        }
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                        this.select_for_context_menu(path_right.clone(), cx);
                        this.open_context_menu(ev.position, cx);
                    }),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_1()
                        .min_w_0()
                        .gap(px(7.0))
                        .child(icon_el)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .whitespace_nowrap()
                                .truncate()
                                .child(entry.name),
                        ),
                )
                .when(is_dir && !is_pkg, |el| {
                    el.child(icons::icon(icons::CHEVRON_RIGHT, 11.0, t.text_muted))
                })
        })
        .collect();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .h_full()
        .overflow_hidden()
        .child(
            div()
                .flex_shrink_0()
                .px(px(10.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text_muted)
                .child(format!("{title} ({item_count})")),
        )
        .child(
            div()
                .id(scroll_id)
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .p(px(6.0))
                .gap(px(2.0))
                .overflow_y_scroll()
                .children(rows),
        )
}

/// Flow / Gallery mode: focused hero strip above a scrollable horizontal filmstrip.
fn render_gallery_flow(
    app: &mut VitroApp,
    entries: Vec<FileEntry>,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let selected_entry = app
        .selected_entry()
        .cloned()
        .or_else(|| entries.first().cloned());

    let hero_thumb = selected_entry.as_ref().and_then(|e| {
        if e.is_dir {
            None
        } else {
            app.ensure_thumbnail(&e.path, cx)
        }
    });

    let hero_path = selected_entry
        .as_ref()
        .map(|e| (e.path.clone(), e.is_dir, e.extension == "app"));

    let hero_visual = if let Some(render_img) = hero_thumb {
        img(ImageSource::Render(render_img))
            .max_h(px(260.0))
            .max_w(px(420.0))
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    } else if let Some(entry) = selected_entry.as_ref() {
        let custom_override = if entry.is_dir {
            app.folder_icon_override(&entry.path)
        } else {
            None
        };
        if entry.is_dir && (!icons::is_package_entry(entry) || custom_override.is_some()) {
            match custom_override {
                Some(FolderIconOverride::ImageFile(img_path)) => {
                    if let Some(rimg) = app.load_custom_folder_image(&img_path) {
                        img(ImageSource::Render(rimg))
                            .size(px(72.0))
                            .rounded(px(10.0))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else {
                        icons::folder_icon_large(72.0, 60.0, t.folder_color).into_any_element()
                    }
                }
                Some(FolderIconOverride::Preset(id)) => {
                    if let Some(bytes) = icons::preset_icon_bytes(&id) {
                        icons::icon(bytes, 60.0, t.folder_color).into_any_element()
                    } else {
                        icons::folder_icon_large(72.0, 60.0, t.folder_color).into_any_element()
                    }
                }
                None => icons::folder_icon_large(72.0, 60.0, t.folder_color).into_any_element(),
            }
        } else {
            render_entry_icon(app, entry, 64.0)
        }
    } else {
        div().into_any_element()
    };

    let primary_sel = app.primary_selection.clone();
    let strip_items: Vec<_> = entries
        .into_iter()
        .enumerate()
        .map(|(idx, entry)| {
            let active = primary_sel.as_ref() == Some(&entry.path);
            let path = entry.path.clone();
            let path_right = entry.path.clone();
            let is_dir = entry.is_dir;
            let is_app = entry.extension == "app";
            let drag_payload = make_drag_payload(&entry, t);
            let item_icon = render_entry_icon(app, &entry, 24.0);
            div()
                .id(("gallery-strip", idx))
                .flex()
                .flex_col()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .gap(px(5.0))
                .w(px(90.0))
                .h_full()
                .px(px(6.0))
                .rounded(px(8.0))
                .bg(if active {
                    t.card_selected_bg
                } else {
                    t.card_bg
                })
                .hover(move |s| {
                    s.bg(if active {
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
                .on_drag(drag_payload, |drag, _, _, cx| {
                    cx.new(|_| DragGhost {
                        label: drag.label.clone(),
                        bg: drag.bg,
                        fg: drag.fg,
                    })
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                        if ev.click_count >= 2 {
                            if is_dir && !is_app {
                                this.navigate_to(path.clone(), cx);
                            } else {
                                this.select_path(path.clone(), false, cx);
                                this.open_selected(cx);
                            }
                        } else {
                            this.select_path(path.clone(), false, cx);
                        }
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                        this.select_for_context_menu(path_right.clone(), cx);
                        this.open_context_menu(ev.position, cx);
                    }),
                )
                .child(item_icon)
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_xs()
                        .whitespace_nowrap()
                        .truncate()
                        .text_color(if active {
                            t.text_primary
                        } else {
                            t.text_secondary
                        })
                        .child(entry.name),
                )
        })
        .collect();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .h_full()
        .p(px(14.0))
        .gap(px(12.0))
        .child(
            div()
                .id("gallery-hero")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .items_center()
                .justify_center()
                .rounded(px(10.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .gap(px(10.0))
                .p(px(16.0))
                .cursor_pointer()
                .when_some(hero_path, |el, (path, is_dir, is_app)| {
                    let path_right = path.clone();
                    el.on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                            if ev.click_count >= 2 {
                                if is_dir && !is_app {
                                    this.navigate_to(path.clone(), cx);
                                } else {
                                    this.open_selected(cx);
                                }
                            }
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                            this.select_for_context_menu(path_right.clone(), cx);
                            this.open_context_menu(ev.position, cx);
                        }),
                    )
                })
                .child(hero_visual)
                .when_some(selected_entry, |el, e| {
                    el.child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text_primary)
                                    .child(e.name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.text_muted)
                                    .child(format!(
                                        "{} · {}",
                                        icons::entry_type_label(&e),
                                        e.subtitle()
                                    )),
                            ),
                    )
                }),
        )
        .child(
            div()
                .id("gallery-filmstrip-scroll")
                .flex()
                .flex_row()
                .flex_shrink_0()
                .h(px(74.0))
                .gap(px(8.0))
                .overflow_x_scroll()
                .children(strip_items),
        )
}

/// Render custom folder icon overrides first, then native macOS Finder icons for files/packages,
/// or Vitro's minimalist vector folder icon for regular folders.
fn render_entry_icon(app: &mut VitroApp, entry: &FileEntry, size_px: f32) -> gpui::AnyElement {
    let t = app.theme;
    if entry.is_dir
        && let Some(ov) = app.folder_icon_override(&entry.path)
    {
        match ov {
            FolderIconOverride::ImageFile(img_path) => {
                if let Some(rimg) = app.load_custom_folder_image(&img_path) {
                    return img(ImageSource::Render(rimg))
                        .flex_shrink_0()
                        .size(px(size_px))
                        .rounded(px((size_px * 0.16).clamp(3.0, 8.0)))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element();
                }
            }
            FolderIconOverride::Preset(id) => {
                if let Some(bytes) = icons::preset_icon_bytes(&id) {
                    return icons::icon(bytes, size_px, t.folder_color).into_any_element();
                }
            }
        }
    }
    if let Some(rimg) = app.native_file_icon(entry) {
        return img(ImageSource::Render(rimg))
            .flex_shrink_0()
            .size(px(size_px))
            .object_fit(ObjectFit::Contain)
            .into_any_element();
    }
    icons::entry_icon(
        entry,
        size_px,
        if entry.is_dir {
            t.folder_color
        } else {
            t.icon_muted
        },
    )
    .into_any_element()
}

fn make_drag_payload(entry: &FileEntry, t: crate::theme::VitroTheme) -> DraggedFile {
    DraggedFile {
        path: entry.path.clone(),
        label: entry.name.clone(),
        is_dir: entry.is_dir,
        bg: t.pill_active_bg,
        fg: t.text_on_accent,
    }
}

fn sort_field_label(field: SortField) -> &'static str {
    match field {
        SortField::Name => "Name",
        SortField::Modified => "Date",
        SortField::Size => "Size",
        SortField::Kind => "Kind",
    }
}

fn format_compact_parent(parent: Option<&Path>, home: Option<&Path>) -> String {
    let Some(p) = parent else {
        return "/".to_string();
    };
    if let Some(h) = home
        && let Ok(rel) = p.strip_prefix(h)
    {
        if rel.as_os_str().is_empty() {
            return "~".to_string();
        }
        return format!("~/{}", rel.display());
    }
    p.display().to_string()
}

/// Build clickable breadcrumb path components, keeping up to the last 4 segments so deep paths fit cleanly.
fn build_breadcrumbs(dir: &Path) -> Vec<(String, PathBuf, bool)> {
    let mut parts: Vec<(String, PathBuf)> = Vec::new();
    let mut acc = PathBuf::new();
    for comp in dir.components() {
        acc.push(comp.as_os_str());
        let label = match comp {
            std::path::Component::RootDir => "/".to_string(),
            _ => comp.as_os_str().to_string_lossy().into_owned(),
        };
        parts.push((label, acc.clone()));
    }
    if parts.is_empty() {
        return vec![("/".to_string(), PathBuf::from("/"), true)];
    }
    let start = parts.len().saturating_sub(4);
    let tail = &parts[start..];
    let last_idx = tail.len().saturating_sub(1);
    tail.iter()
        .enumerate()
        .map(|(i, (label, path))| (label.clone(), path.clone(), i == last_idx))
        .collect()
}
