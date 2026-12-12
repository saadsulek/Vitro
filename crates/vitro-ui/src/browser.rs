use crate::state::{ContextMenuState, VitroApp};
use gpui::{
    Context, ExternalPaths, FontWeight, ImageSource, IntoElement, MouseButton, ObjectFit, Render,
    Window, div, img, prelude::*, px, uniform_list,
};

#[derive(Clone)]
struct DraggedFile {
    path: PathBuf,
    label: String,
}

struct DragGhost {
    label: String,
}

impl Render for DragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(999.0))
            .bg(gpui::rgba(0x1D4ED8EE))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(gpui::rgba(0xFFFFFFFF))
            .shadow_md()
            .child(self.label.clone())
    }
}
use std::path::PathBuf;
use std::sync::Arc;
use vitro_core::{FileEntry, FileKind, FilterChip, SortDirection, SortField, ViewMode};

pub fn render_browser_pane(app: &mut VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let display_entries = app.filtered_display_entries();
    let total_entries = display_entries.len();
    let dir_display = app.current_dir().display().to_string();
    let view_mode = app.view_mode;

    let filter_chips = vec![
        FilterChip::Images,
        FilterChip::Pdfs,
        FilterChip::ThisWeek,
        FilterChip::Models3D,
        FilterChip::Tag("Design".into()),
    ];

    let search_hits = app.search_hits.clone();
    let show_search_hits = !app.search_query.is_empty() && !search_hits.is_empty();
    let renaming_active = app.renaming_path.is_some();
    let rename_buf = app.rename_buffer.clone();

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
        // Path breadcrumb + sort + filter toggle header (fixed single-line height, never wraps)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .h(px(40.0))
                .px(px(14.0))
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
                        .gap(px(8.0))
                        .overflow_hidden()
                        .child(
                            div()
                                .id("btn-up-dir")
                                .flex_shrink_0()
                                .px(px(7.0))
                                .py(px(3.0))
                                .rounded(px(6.0))
                                .bg(t.pill_bg)
                                .text_xs()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.go_parent(cx);
                                }))
                                .child("↑"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_xs()
                                .whitespace_nowrap()
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(dir_display),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_muted)
                                .child(format!("({total_entries})")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id("btn-new-folder-bar")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(6.0))
                                .bg(t.pill_bg)
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.create_new_folder(cx);
                                }))
                                .child("+ Folder"),
                        )
                        .child(
                            div()
                                .id("btn-sort-cycle")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(6.0))
                                .bg(t.pill_bg)
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.sort_field = match this.sort_field {
                                        SortField::Name => SortField::Modified,
                                        SortField::Modified => SortField::Size,
                                        SortField::Size => SortField::Kind,
                                        SortField::Kind => SortField::Name,
                                    };
                                    this.reload_active_directory(cx);
                                }))
                                .child(format!(
                                    "Sort: {:?} {}",
                                    app.sort_field,
                                    if app.sort_direction == SortDirection::Ascending {
                                        "↑"
                                    } else {
                                        "↓"
                                    }
                                )),
                        )
                        .child(
                            div()
                                .id("btn-toggle-filters")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(6.0))
                                .bg(if app.filters_collapsed {
                                    t.pill_bg
                                } else {
                                    t.accent_soft
                                })
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_primary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.filters_collapsed = !this.filters_collapsed;
                                    cx.notify();
                                }))
                                .child("Filters"),
                        ),
                ),
        )
        // Collapsible filter chip bar (single crisp row)
        .when(!app.filters_collapsed, |el| {
            el.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .flex_wrap()
                    .px(px(14.0))
                    .py(px(7.0))
                    .gap(px(6.0))
                    .border_b_1()
                    .border_color(t.border_subtle)
                    .children(filter_chips.into_iter().enumerate().map(|(idx, chip)| {
                        let active = app.active_filters.contains(&chip);
                        let label = chip.label();
                        div()
                            .id(("filter-chip", idx))
                            .flex_shrink_0()
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded(px(999.0))
                            .bg(if active { t.pill_active_bg } else { t.pill_bg })
                            .border_1()
                            .border_color(if active {
                                t.border_selected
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
                            }))
                            .child(label)
                    }))
                    .when(!app.active_filters.is_empty(), |row| {
                        row.child(
                            div()
                                .id("btn-reset-filters")
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(999.0))
                                .text_xs()
                                .text_color(t.accent)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_filters(cx);
                                }))
                                .child("Reset"),
                        )
                    }),
            )
        })
        // Inline rename bar when active
        .when(renaming_active, |el| {
            el.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(14.0))
                    .py(px(7.0))
                    .bg(t.accent_soft)
                    .border_b_1()
                    .border_color(t.border_selected)
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_primary)
                            .child(format!("Rename: {rename_buf}|")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id("btn-rename-apply")
                                    .px(px(9.0))
                                    .py(px(3.0))
                                    .rounded(px(6.0))
                                    .bg(t.pill_active_bg)
                                    .text_xs()
                                    .text_color(t.text_on_accent)
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.commit_rename(cx);
                                    }))
                                    .child("Apply (Enter)"),
                            )
                            .child(
                                div()
                                    .id("btn-rename-cancel")
                                    .px(px(9.0))
                                    .py(px(3.0))
                                    .rounded(px(6.0))
                                    .bg(t.pill_bg)
                                    .text_xs()
                                    .text_color(t.text_secondary)
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.renaming_path = None;
                                        this.rename_buffer.clear();
                                        cx.notify();
                                    }))
                                    .child("Cancel (Esc)"),
                            ),
                    ),
            )
        })
        // Global SQLite FTS5 search hits strip (when query matches indexed workspace items)
        .when(show_search_hits, |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .px(px(14.0))
                    .py(px(8.0))
                    .gap(px(5.0))
                    .bg(t.accent_soft)
                    .border_b_1()
                    .border_color(t.border_subtle)
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.accent)
                            .child(format!(
                                "Vitro FTS5 Index Matches ({})",
                                search_hits.len()
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(6.0))
                            .children(search_hits.into_iter().take(6).enumerate().map(
                                |(idx, hit)| {
                                    let hit_path = hit.path.clone();
                                    div()
                                        .id(("fts-hit", idx))
                                        .px(px(9.0))
                                        .py(px(4.0))
                                        .rounded(px(8.0))
                                        .bg(t.card_bg)
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .text_xs()
                                        .text_color(t.text_primary)
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.navigate_to(hit_path.clone(), cx);
                                        }))
                                        .child(format!(
                                            "{} [{}]",
                                            hit.name,
                                            hit.kind.badge_label()
                                        ))
                                },
                            )),
                    ),
            )
        })
        // Main virtualized content area
        .child(render_view_body(app, display_entries, view_mode, cx))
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
            .gap(px(8.0))
            .p(px(28.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_primary)
                    .child("No matching items in this folder"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(t.text_muted)
                    .child("Try clearing active filters, switching folders, or creating a new folder (Cmd+Shift+N)."),
            )
            .into_any_element();
    }

    match mode {
        ViewMode::List => render_virtualized_list(app, entries, cx).into_any_element(),
        ViewMode::Column => render_miller_columns(app, entries, cx).into_any_element(),
        ViewMode::Gallery => render_gallery_flow(app, entries, cx).into_any_element(),
        ViewMode::Grid => render_virtualized_grid(app, entries, 4, cx).into_any_element(),
        ViewMode::Split => render_virtualized_grid(app, entries, 3, cx).into_any_element(),
    }
}

/// True viewport-virtualized Grid / Split card browser backed by GPUI `uniform_list`.
/// Only instantiates card views and schedules `QLThumbnailGenerator` work for visible rows.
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
    let wants_ql_thumb = matches!(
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

    let preview_area = if is_dir {
        // Layered deck-stack aesthetic for folders
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(94.0))
            .rounded(px(10.0))
            .bg(t.kind_badge_bg(FileKind::Folder))
            .border_1()
            .border_color(t.border_subtle)
            .gap(px(4.0))
            .child(
                div()
                    .w(px(54.0))
                    .h(px(6.0))
                    .rounded(px(4.0))
                    .bg(t.border_specular),
            )
            .child(
                div()
                    .w(px(68.0))
                    .h(px(40.0))
                    .rounded(px(8.0))
                    .bg(t.card_bg)
                    .border_1()
                    .border_color(t.border_specular)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(t.kind_badge_fg(FileKind::Folder))
                    .child("FOLDER"),
            )
            .into_any_element()
    } else if let Some(render_img) = thumb {
        div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(94.0))
            .rounded(px(10.0))
            .bg(t.canvas_bg)
            .overflow_hidden()
            .child(
                img(ImageSource::Render(render_img))
                    .w_full()
                    .h_full()
                    .object_fit(ObjectFit::Contain),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(5.0))
                    .right(px(5.0))
                    .px(px(6.0))
                    .py(px(1.0))
                    .rounded(px(5.0))
                    .bg(t.header_bg)
                    .border_1()
                    .border_color(t.border_subtle)
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.kind_badge_fg(entry.kind))
                    .child(entry.kind.badge_label()),
            )
            .into_any_element()
    } else {
        // Skeleton / typed badge placeholder while QLThumbnailGenerator finishes asynchronously
        div()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(94.0))
            .rounded(px(10.0))
            .bg(t.kind_badge_bg(entry.kind))
            .border_1()
            .border_color(t.border_subtle)
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(t.kind_badge_fg(entry.kind))
                    .child(entry.kind.badge_label()),
            )
            .into_any_element()
    };

    let drag_payload = DraggedFile {
        path: entry.path.clone(),
        label: truncate_name(&entry.name, 22),
    };
    let drop_folder_target = entry.path.clone();

    div()
        .id(("grid-card", idx))
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h(px(158.0))
        .p(px(9.0))
        .gap(px(7.0))
        .rounded(px(14.0))
        .bg(card_bg)
        .hover(move |s| s.bg(if selected { card_bg } else { t.card_hover_bg }))
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .on_drag(drag_payload, |drag, _, _, cx| {
            cx.new(|_| DragGhost {
                label: drag.label.clone(),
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
                    if is_dir {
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
                this.select_path(path_right.clone(), false, cx);
                this.context_menu = Some(ContextMenuState {
                    position: ev.position,
                });
                cx.notify();
            }),
        )
        .child(preview_area)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .overflow_hidden()
                .child(
                    div()
                        .text_xs()
                        .whitespace_nowrap()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(truncate_name(&entry.name, 22)),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_muted)
                                .child(entry.subtitle()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(3.0))
                                .children(entry.tags.iter().take(3).map(|tag| {
                                    div()
                                        .size(px(6.0))
                                        .rounded(px(999.0))
                                        .bg(t.tag_color(tag.color))
                                })),
                        ),
                ),
        )
}

/// True viewport-virtualized List view via GPUI `uniform_list`.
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

    div()
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .child(
            div()
                .flex()
                .flex_row()
                .px(px(14.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child(div().flex_1().child("Name"))
                .child(div().w(px(95.0)).child("Kind"))
                .child(div().w(px(85.0)).child("Size"))
                .child(div().w(px(110.0)).child("Modified")),
        )
        .child(
            div().flex_1().min_h_0().w_full().px(px(8.0)).py(px(4.0)).child(
                uniform_list("vitro-list-virtual", count, move |range, _window, cx| {
                    let entries_arc = Arc::clone(&entries_arc);
                    let mut rows = Vec::with_capacity(range.len());

                    entity.update(cx, |app, cx| {
                        let t = app.theme;
                        for idx in range {
                            let entry = &entries_arc[idx];
                            let selected = app.selected_paths.contains(&entry.path);
                            let path = entry.path.clone();
                            let path_right = entry.path.clone();
                            let is_dir = entry.is_dir;
                            let modified_str = entry
                                .modified
                                .map(|m| m.format("%Y-%m-%d %H:%M").to_string())
                                .unwrap_or_else(|| "—".into());

                            rows.push(
                                div()
                                    .id(("list-row", idx))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .h(px(30.0))
                                    .px(px(8.0))
                                    .rounded(px(7.0))
                                    .bg(if selected {
                                        t.card_selected_bg
                                    } else {
                                        gpui::rgba(0x00000000)
                                    })
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                            if ev.click_count >= 2 && is_dir {
                                                this.navigate_to(path.clone(), cx);
                                            } else {
                                                this.select_path(
                                                    path.clone(),
                                                    ev.modifiers.platform,
                                                    cx,
                                                );
                                            }
                                        }),
                                    )
                                    .on_mouse_down(
                                        MouseButton::Right,
                                        cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                            this.select_path(path_right.clone(), false, cx);
                                            this.context_menu = Some(ContextMenuState {
                                                position: ev.position,
                                            });
                                            cx.notify();
                                        }),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .flex_1()
                                            .gap(px(7.0))
                                            .overflow_hidden()
                                            .child(
                                                div()
                                                    .px(px(5.0))
                                                    .py(px(1.0))
                                                    .rounded(px(4.0))
                                                    .bg(t.kind_badge_bg(entry.kind))
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(t.kind_badge_fg(entry.kind))
                                                    .child(entry.kind.badge_label()),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(t.text_primary)
                                                    .child(truncate_name(&entry.name, 42)),
                                            )
                                            .children(entry.tags.iter().take(3).map(|tag| {
                                                div()
                                                    .size(px(6.0))
                                                    .rounded(px(999.0))
                                                    .bg(t.tag_color(tag.color))
                                            })),
                                    )
                                    .child(
                                        div()
                                            .w(px(95.0))
                                            .text_xs()
                                            .text_color(t.text_secondary)
                                            .child(entry.kind.display_name()),
                                    )
                                    .child(
                                        div()
                                            .w(px(85.0))
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .child(entry.subtitle()),
                                    )
                                    .child(
                                        div()
                                            .w(px(110.0))
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .child(modified_str),
                                    ),
                            );
                        }
                    });
                    rows
                })
                .track_scroll(&scroll_handle)
                .h_full(),
            ),
        )
}

/// Miller-style multi-column view (Parent -> Current -> Selected Folder Children).
fn render_miller_columns(
    app: &VitroApp,
    current: Vec<FileEntry>,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let active_dir = app.current_dir();
    let parent_items = app.parent_entries.clone();
    let child_items = app.child_entries.clone();

    div()
        .flex()
        .flex_row()
        .flex_1()
        .h_full()
        .overflow_hidden()
        .child(render_column_pane(
            "Parent",
            parent_items,
            Some(active_dir),
            true,
            app,
            cx,
        ))
        .child(div().w(px(1.0)).h_full().bg(t.border_subtle))
        .child(render_column_pane(
            "Current",
            current,
            app.primary_selection.clone(),
            false,
            app,
            cx,
        ))
        .child(div().w(px(1.0)).h_full().bg(t.border_subtle))
        .child(render_column_pane(
            "Contents",
            child_items,
            None,
            false,
            app,
            cx,
        ))
}

fn render_column_pane(
    title: &'static str,
    items: Vec<FileEntry>,
    highlighted: Option<PathBuf>,
    navigate_on_single_click: bool,
    app: &VitroApp,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    div()
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .p(px(8.0))
        .gap(px(3.0))
        .overflow_hidden()
        .child(
            div()
                .px(px(6.0))
                .pb(px(4.0))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child(format!("{title} ({})", items.len())),
        )
        .children(items.into_iter().take(60).enumerate().map(move |(idx, entry)| {
            let active = highlighted.as_ref() == Some(&entry.path);
            let path = entry.path.clone();
            let is_dir = entry.is_dir;
            div()
                .id((title, idx))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(7.0))
                .bg(if active {
                    t.card_selected_bg
                } else {
                    gpui::rgba(0x00000000)
                })
                .text_xs()
                .text_color(if active {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if navigate_on_single_click && is_dir {
                        this.navigate_to(path.clone(), cx);
                    } else {
                        this.select_path(path.clone(), false, cx);
                    }
                }))
                .child(truncate_name(&entry.name, 22))
                .when(is_dir, |el| el.child(div().text_color(t.text_muted).child("›")))
        }))
}

/// Flow / Gallery mode: focused hero strip above a horizontal selection filmstrip.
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

    let hero_thumb = selected_entry
        .as_ref()
        .and_then(|e| if e.is_dir { None } else { app.ensure_thumbnail(&e.path, cx) });

    div()
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .p(px(16.0))
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .rounded(px(16.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .gap(px(10.0))
                .p(px(16.0))
                .child(if let Some(render_img) = hero_thumb {
                    img(ImageSource::Render(render_img))
                        .max_h(px(260.0))
                        .max_w(px(420.0))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    div()
                        .px(px(20.0))
                        .py(px(14.0))
                        .rounded(px(12.0))
                        .bg(t.card_bg)
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(t.accent)
                        .child(
                            selected_entry
                                .as_ref()
                                .map(|e| e.kind.badge_label())
                                .unwrap_or("ITEM"),
                        )
                        .into_any_element()
                })
                .when_some(selected_entry, |el, e| {
                    el.child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_primary)
                            .child(e.name),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .h(px(74.0))
                .gap(px(8.0))
                .overflow_hidden()
                .children(entries.into_iter().take(12).enumerate().map(|(idx, entry)| {
                    let active = app.primary_selection.as_ref() == Some(&entry.path);
                    let path = entry.path.clone();
                    div()
                        .id(("gallery-strip", idx))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .w(px(92.0))
                        .h_full()
                        .px(px(6.0))
                        .rounded(px(10.0))
                        .bg(if active {
                            t.card_selected_bg
                        } else {
                            t.card_bg
                        })
                        .border_1()
                        .border_color(if active {
                            t.border_selected
                        } else {
                            t.border_subtle
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_path(path.clone(), false, cx);
                        }))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(t.kind_badge_fg(entry.kind))
                                .child(entry.kind.badge_label()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_secondary)
                                .child(truncate_name(&entry.name, 11)),
                        )
                })),
        )
}

fn truncate_name(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let head: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    }
}
