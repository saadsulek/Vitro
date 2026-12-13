use crate::icons;
use crate::state::{ActivePreview, VitroApp};
use crate::theme::VitroTheme;
use gpui::{
    Context, FontWeight, ImageSource, IntoElement, MouseButton, MouseMoveEvent, ObjectFit,
    ScrollEvent, div, img, prelude::*, px,
};
use vitro_core::{FileEntry, FileKind, FolderIconOverride, StatusTag};
use vitro_macos::media::format_clock;
use vitro_preview::{DocxBlock, MarkdownBlock, PreviewPayload, ShadingMode};

pub fn render_inspector_pane(
    app: &mut VitroApp,
    width: f32,
    open_progress: f32,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let selected = app.selected_entry().cloned();
    let visible_w = (width * open_progress).max(0.0);

    div()
        .flex()
        .flex_shrink_0()
        .w(px(visible_w))
        .h_full()
        .overflow_hidden()
        .when(open_progress < 0.999, |el| {
            el.opacity(0.35 + 0.65 * open_progress)
        })
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w(px(width))
                .h_full()
                .bg(t.inspector_bg)
                .overflow_hidden()
        // Compact header bar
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
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_secondary)
                        .child("Quick View"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .when(selected.is_some(), |el| {
                            el.child(
                                div()
                                    .id("btn-ql-header")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(22.0))
                                    .rounded(px(5.0))
                                    .hover(move |s| s.bg(t.pill_hover_bg))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.quick_look_selected(cx);
                                    }))
                                    .child(icons::icon(icons::EYE, 13.0, t.text_secondary)),
                            )
                        })
                        .child(
                            div()
                                .id("btn-close-inspector")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(22.0))
                                .rounded(px(5.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_inspector(cx);
                                }))
                                .child(icons::icon(icons::CLOSE, 11.5, t.text_muted)),
                        ),
                ),
        )
        .child(match selected {
            None => div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .p(px(20.0))
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_secondary)
                        .child("No selection"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child("Select a file to preview"),
                )
                .into_any_element(),
            Some(entry) => render_selected_inspector(app, entry, cx).into_any_element(),
        }),
        )
}

fn render_selected_inspector(
    app: &mut VitroApp,
    entry: FileEntry,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let is_fav = app.workspaces.is_favorite(&entry.path);
    let takeaway = extract_takeaway(&app.preview, &entry);
    let timeline = app.active_timeline.clone();
    let preview_canvas = render_preview_canvas(app, &entry, cx);

    div()
        .id("inspector-scroll-body")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .p(px(12.0))
        .gap(px(12.0))
        .overflow_y_scroll()
        // 1. Compact multi-format preview canvas
        .child(preview_canvas)
        // 2. Title + compact metadata subtitle (flex_shrink_0 so it never clips vertically)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w_full()
                .gap(px(3.0))
                .min_w_0()
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_sm()
                        .whitespace_nowrap()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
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
                        .child(format!(
                            "{} · {}",
                            icons::entry_type_label(&entry),
                            entry.subtitle()
                        )),
                ),
        )
        // 3. Compact primary action row
        .child(
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap(px(5.0))
                .child(
                    div()
                        .id("btn-open-selected")
                        .flex()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .h(px(26.0))
                        .rounded(px(6.0))
                        .bg(t.pill_active_bg)
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_on_accent)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_selected(cx);
                        }))
                        .child("Open"),
                )
                .child(
                    div()
                        .id("btn-fav-heart")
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
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_favorite_selected(cx);
                        }))
                        .child(icons::icon(
                            if is_fav {
                                icons::HEART_FILLED
                            } else {
                                icons::HEART
                            },
                            12.5,
                            if is_fav { t.text_primary } else { t.icon_muted },
                        )),
                )
                .child(
                    div()
                        .id("btn-native-share")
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
                        .on_click(cx.listener(|this, ev: &gpui::ClickEvent, window, cx| {
                            let pos = ev.position();
                            this.share_selected(
                                window,
                                f32::from(pos.x) as f64,
                                f32::from(pos.y) as f64,
                                cx,
                            );
                        }))
                        .child(icons::icon(icons::SHARE, 12.5, t.text_secondary)),
                )
                .child(
                    div()
                        .id("btn-more-menu")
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
                        .on_click(cx.listener(|this, ev: &gpui::ClickEvent, _, cx| {
                            this.open_context_menu(ev.position(), cx);
                        }))
                        .child(icons::icon(icons::MORE, 13.0, t.text_secondary)),
                ),
        )
        // Hairline divider
        .child(div().flex_shrink_0().h(px(1.0)).w_full().bg(t.border_subtle))
        // 4. Compact Details key/value table
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(6.0))
                .child(
                    div()
                        .id("btn-toggle-takeaway")
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.takeaway_expanded = !this.takeaway_expanded;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_muted)
                                .child("Details"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_muted)
                                .child(if app.takeaway_expanded { "−" } else { "+" }),
                        ),
                )
                .when(app.takeaway_expanded, |card| {
                    card.children(takeaway.1.into_iter().map(|(k, v)| {
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .text_xs()
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(t.text_muted)
                                    .child(k),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .whitespace_nowrap()
                                    .truncate()
                                    .text_color(t.text_secondary)
                                    .child(v),
                            )
                    }))
                }),
        )
        // 5. Compact Finder Tags
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_muted)
                        .child("Tags"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_wrap()
                        .gap(px(5.0))
                        .children(StatusTag::ALL.into_iter().enumerate().map(|(idx, status)| {
                            let active = entry.has_tag(status.name());
                            let color = t.tag_color(status.color());
                            div()
                                .id(("status-pill", idx))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .px(px(7.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .bg(if active { t.accent_soft } else { t.pill_bg })
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .border_1()
                                .border_color(if active {
                                    t.border_specular
                                } else {
                                    t.border_subtle
                                })
                                .text_xs()
                                .text_color(if active {
                                    t.text_primary
                                } else {
                                    t.text_secondary
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_status_tag(status, cx);
                                }))
                                .child(div().size(px(6.0)).rounded(px(999.0)).bg(color))
                                .child(status.name())
                        })),
                ),
        )
        // 6. Contextual Quick Actions
        .child(render_quick_actions(app, &entry, t, cx))
        // 7. Compact Activity Timeline
        .when(!timeline.is_empty(), |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .gap(px(5.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_muted)
                            .child("Activity"),
                    )
                    .children(timeline.into_iter().take(3).map(|ev| {
                        let time_label = ev.formatted_time();
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .text_xs()
                            .child(
                                div()
                                    .min_w_0()
                                    .whitespace_nowrap()
                                    .truncate()
                                    .text_color(t.text_secondary)
                                    .child(ev.title),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(t.text_muted)
                                    .child(time_label),
                            )
                    })),
            )
        })
}

fn render_preview_canvas(
    app: &mut VitroApp,
    entry: &FileEntry,
    cx: &mut Context<VitroApp>,
) -> gpui::AnyElement {
    let t = app.theme;
    let native_icon = app.native_file_icon(entry);

    if entry.is_dir {
        let custom = app.folder_icon_override(&entry.path);
        let visual = match custom {
            Some(FolderIconOverride::ImageFile(img_path)) => {
                if let Some(rimg) = app.load_custom_folder_image(&img_path) {
                    img(ImageSource::Render(rimg))
                        .size(px(58.0))
                        .rounded(px(10.0))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    icons::folder_icon_large(54.0, 45.0, t.folder_color).into_any_element()
                }
            }
            Some(FolderIconOverride::Preset(id)) => {
                if let Some(bytes) = icons::preset_icon_bytes(&id) {
                    icons::icon(bytes, 48.0, t.folder_color).into_any_element()
                } else {
                    icons::folder_icon_large(54.0, 45.0, t.folder_color).into_any_element()
                }
            }
            None => {
                if let Some(rimg) = native_icon {
                    img(ImageSource::Render(rimg))
                        .size(px(54.0))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else if icons::is_package_entry(entry) {
                    icons::entry_icon(entry, 46.0, t.icon_primary).into_any_element()
                } else {
                    icons::folder_icon_large(54.0, 45.0, t.folder_color).into_any_element()
                }
            }
        };
        return div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w_full()
            .h(px(148.0))
            .items_center()
            .justify_center()
            .rounded(px(10.0))
            .bg(t.canvas_bg)
            .border_1()
            .border_color(t.border_subtle)
            .gap(px(8.0))
            .child(visual)
            .child(
                div()
                    .text_xs()
                    .text_color(t.text_muted)
                    .child(entry.subtitle()),
            )
            .into_any_element();
    }

    match &app.preview {
        ActivePreview::Empty | ActivePreview::Loading => div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(156.0))
            .rounded(px(10.0))
            .bg(t.canvas_bg)
            .border_1()
            .border_color(t.border_subtle)
            .text_xs()
            .text_color(t.text_muted)
            .child("Loading preview…")
            .into_any_element(),

        ActivePreview::Error { message, .. } => div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(148.0))
            .p(px(12.0))
            .gap(px(6.0))
            .rounded(px(10.0))
            .bg(t.canvas_bg)
            .border_1()
            .border_color(t.border_subtle)
            .child(if let Some(rimg) = native_icon {
                img(ImageSource::Render(rimg))
                    .size(px(48.0))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else {
                icons::entry_icon(entry, 30.0, t.icon_muted).into_any_element()
            })
            .child(
                div()
                    .text_xs()
                    .text_color(t.text_muted)
                    .child(message.clone()),
            )
            .into_any_element(),

        ActivePreview::Loaded {
            payload,
            render_image,
            video_frame,
            video_duration_secs,
            video_current_secs,
            video_playing,
            ..
        } => match payload.as_ref() {
            PreviewPayload::Pdf {
                page_index,
                page_count,
                zoom,
                ..
            } => {
                let p_idx = *page_index;
                let p_cnt = *page_count;
                let cur_zoom = *zoom;
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .w_full()
                    .h(px(196.0))
                    .rounded(px(10.0))
                    .bg(t.canvas_bg)
                    .border_1()
                    .border_color(t.border_subtle)
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .items_center()
                            .justify_center()
                            .p(px(6.0))
                            .overflow_hidden()
                            .when_some(render_image.clone(), |el, rimg| {
                                el.child(
                                    img(ImageSource::Render(rimg))
                                        .w_full()
                                        .h_full()
                                        .object_fit(ObjectFit::Contain),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px(px(8.0))
                            .py(px(4.0))
                            .bg(t.header_bg)
                            .border_t_1()
                            .border_color(t.border_subtle)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(small_btn("pdf-prev", "‹", t, cx.listener(move |this, _, _, cx| {
                                        this.update_pdf_view(p_idx.saturating_sub(1), cur_zoom, cx);
                                    })))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.text_secondary)
                                            .child(format!("{}/{}", p_idx + 1, p_cnt)),
                                    )
                                    .child(small_btn("pdf-next", "›", t, cx.listener(move |this, _, _, cx| {
                                        this.update_pdf_view((p_idx + 1).min(p_cnt.saturating_sub(1)), cur_zoom, cx);
                                    }))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(small_btn("pdf-zout", "−", t, cx.listener(move |this, _, _, cx| {
                                        this.update_pdf_view(p_idx, (cur_zoom - 0.25).max(0.5), cx);
                                    })))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .child(format!("{:.0}%", cur_zoom * 100.0)),
                                    )
                                    .child(small_btn("pdf-zin", "+", t, cx.listener(move |this, _, _, cx| {
                                        this.update_pdf_view(p_idx, (cur_zoom + 0.25).min(3.0), cx);
                                    }))),
                            ),
                    )
                    .into_any_element()
            }

            PreviewPayload::Mesh3D { mesh, shading, .. } => {
                let is_wire = *shading == ShadingMode::Wireframe;
                let stats_text = format!(
                    "{} · {} tris",
                    mesh.stats.format, mesh.stats.triangle_count
                );
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .w_full()
                    .h(px(196.0))
                    .rounded(px(10.0))
                    .bg(t.canvas_bg)
                    .border_1()
                    .border_color(t.border_subtle)
                    .overflow_hidden()
                    .child(
                        div()
                            .id("mesh-3d-viewport")
                            .relative()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .items_center()
                            .justify_center()
                            .overflow_hidden()
                            .cursor_grab()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, ev: &gpui::MouseDownEvent, _, _| {
                                    this.orbit_dragging = true;
                                    this.last_drag_pos = Some(ev.position);
                                }),
                            )
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|this, _, _, _| {
                                    this.orbit_dragging = false;
                                    this.last_drag_pos = None;
                                }),
                            )
                            .on_mouse_up_out(
                                MouseButton::Left,
                                cx.listener(|this, _, _, _| {
                                    this.orbit_dragging = false;
                                    this.last_drag_pos = None;
                                }),
                            )
                            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                                if !this.orbit_dragging {
                                    return;
                                }
                                if ev.pressed_button != Some(MouseButton::Left) {
                                    this.orbit_dragging = false;
                                    this.last_drag_pos = None;
                                    return;
                                }
                                if let Some(prev) = this.last_drag_pos {
                                    let dx = f32::from(ev.position.x - prev.x);
                                    let dy = f32::from(ev.position.y - prev.y);
                                    this.last_drag_pos = Some(ev.position);
                                    let shift = ev.modifiers.shift;
                                    this.update_3d_viewport(
                                        |cam, _| {
                                            if shift {
                                                cam.pan(-dx * 0.004, dy * 0.004);
                                            } else {
                                                cam.orbit(-dx * 0.012, dy * 0.012);
                                            }
                                        },
                                        cx,
                                    );
                                }
                            }))
                            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| {
                                let delta_y = match ev.delta {
                                    gpui::ScrollDelta::Lines(p) => p.y,
                                    gpui::ScrollDelta::Pixels(p) => f32::from(p.y) * 0.04,
                                };
                                let factor = if delta_y > 0.0 { 0.9 } else { 1.11 };
                                this.update_3d_viewport(|cam, _| cam.zoom(factor), cx);
                            }))
                            .when_some(render_image.clone(), |el, rimg| {
                                el.child(
                                    img(ImageSource::Render(rimg))
                                        .w_full()
                                        .h_full()
                                        .object_fit(ObjectFit::Contain),
                                )
                            })
                            .child(
                                div()
                                    .absolute()
                                    .top(px(6.0))
                                    .left(px(6.0))
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .rounded(px(4.0))
                                    .bg(t.header_bg)
                                    .text_xs()
                                    .text_color(t.text_secondary)
                                    .child(stats_text),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px(px(8.0))
                            .py(px(4.0))
                            .bg(t.header_bg)
                            .border_t_1()
                            .border_color(t.border_subtle)
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.text_muted)
                                    .child("Drag orbit"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(4.0))
                                    .child(small_btn(
                                        "3d-mode",
                                        if is_wire { "Solid" } else { "Wire" },
                                        t,
                                        cx.listener(|this, _, _, cx| {
                                            this.update_3d_viewport(
                                                |_, mode| {
                                                    *mode = match *mode {
                                                        ShadingMode::Matcap => {
                                                            ShadingMode::Wireframe
                                                        }
                                                        ShadingMode::Wireframe => {
                                                            ShadingMode::Matcap
                                                        }
                                                    };
                                                },
                                                cx,
                                            );
                                        }),
                                    ))
                                    .child(small_btn(
                                        "3d-reset",
                                        "Reset",
                                        t,
                                        cx.listener(|this, _, _, cx| {
                                            this.update_3d_viewport(
                                                |cam, _| *cam = Default::default(),
                                                cx,
                                            );
                                        }),
                                    )),
                            ),
                    )
                    .into_any_element()
            }

            PreviewPayload::Image { .. } => div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(176.0))
                .p(px(6.0))
                .rounded(px(10.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .overflow_hidden()
                .when_some(render_image.clone(), |el, rimg| {
                    el.child(
                        img(ImageSource::Render(rimg))
                            .w_full()
                            .h_full()
                            .object_fit(ObjectFit::Contain),
                    )
                })
                .into_any_element(),

            PreviewPayload::Video { waveform, .. } => {
                let dur = *video_duration_secs;
                let cur = *video_current_secs;
                let playing = *video_playing;
                let progress = if dur > 0.01 {
                    (cur / dur).clamp(0.0, 1.0) as f32
                } else {
                    0.0
                };
                let peaks = waveform
                    .as_ref()
                    .map(|w| downsample_peaks(&w.peaks, 40))
                    .unwrap_or_else(|| vec![0.18; 40]);

                render_media_canvas(
                    video_frame.clone(),
                    playing,
                    cur,
                    dur,
                    progress,
                    peaks,
                    t,
                    cx,
                )
                .into_any_element()
            }

            PreviewPayload::Audio { waveform, .. } => {
                let dur = if *video_duration_secs > 0.0 {
                    *video_duration_secs
                } else {
                    waveform.duration_secs
                };
                let cur = *video_current_secs;
                let playing = *video_playing;
                let progress = if dur > 0.01 {
                    (cur / dur).clamp(0.0, 1.0) as f32
                } else {
                    0.0
                };
                let peaks = downsample_peaks(&waveform.peaks, 40);

                render_media_canvas(None, playing, cur, dur, progress, peaks, t, cx)
                    .into_any_element()
            }

            PreviewPayload::Docx { document, .. } => div()
                .id("docx-preview-scroll")
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w_full()
                .h(px(176.0))
                .p(px(10.0))
                .gap(px(6.0))
                .rounded(px(10.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .overflow_y_scroll()
                .when_some(render_image.clone(), |el, rimg| {
                    el.child(
                        img(ImageSource::Render(rimg))
                            .max_h(px(72.0))
                            .object_fit(ObjectFit::Contain),
                    )
                })
                .children(document.blocks.iter().take(60).map(|blk| match blk {
                    DocxBlock::Heading { level, text } => div()
                        .text_xs()
                        .font_weight(if *level == 1 {
                            FontWeight::BOLD
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(t.text_primary)
                        .child(text.clone())
                        .into_any_element(),
                    DocxBlock::Paragraph(text) => div()
                        .text_xs()
                        .text_color(t.text_secondary)
                        .child(text.clone())
                        .into_any_element(),
                    DocxBlock::Table(rows) => div()
                        .flex()
                        .flex_col()
                        .rounded(px(5.0))
                        .border_1()
                        .border_color(t.border_subtle)
                        .children(rows.iter().take(6).map(|r| {
                            div()
                                .flex()
                                .flex_row()
                                .border_b_1()
                                .border_color(t.border_subtle)
                                .children(r.iter().take(4).map(|cell| {
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .px(px(5.0))
                                        .py(px(2.0))
                                        .text_xs()
                                        .truncate()
                                        .text_color(t.text_primary)
                                        .child(cell.clone())
                                }))
                        }))
                        .into_any_element(),
                }))
                .into_any_element(),

            PreviewPayload::Markdown { blocks, .. } => div()
                .id("md-preview-scroll")
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w_full()
                .h(px(176.0))
                .p(px(10.0))
                .gap(px(5.0))
                .rounded(px(10.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .overflow_y_scroll()
                .children(blocks.iter().take(80).map(|blk| match blk {
                    MarkdownBlock::Heading { level, text } => div()
                        .text_xs()
                        .font_weight(if *level == 1 {
                            FontWeight::BOLD
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(t.text_primary)
                        .child(text.clone())
                        .into_any_element(),
                    MarkdownBlock::Paragraph(text) => div()
                        .text_xs()
                        .text_color(t.text_secondary)
                        .child(text.clone())
                        .into_any_element(),
                    MarkdownBlock::ListItem(text) => div()
                        .text_xs()
                        .text_color(t.text_secondary)
                        .child(format!("• {text}"))
                        .into_any_element(),
                    MarkdownBlock::Quote(text) => div()
                        .pl(px(7.0))
                        .border_l_2()
                        .border_color(t.border_specular)
                        .text_xs()
                        .text_color(t.text_muted)
                        .child(text.clone())
                        .into_any_element(),
                    MarkdownBlock::CodeBlock { code, .. } => div()
                        .p(px(6.0))
                        .rounded(px(5.0))
                        .bg(t.card_bg)
                        .font_family("Menlo")
                        .text_xs()
                        .text_color(t.text_primary)
                        .child(code.clone())
                        .into_any_element(),
                }))
                .into_any_element(),

            PreviewPayload::Code { preview, .. } => div()
                .id("code-preview-scroll")
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w_full()
                .h(px(176.0))
                .p(px(8.0))
                .gap(px(1.0))
                .rounded(px(10.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .font_family("Menlo")
                .overflow_y_scroll()
                .children(preview.lines.iter().take(120).map(|line| {
                    div()
                        .flex()
                        .flex_row()
                        .min_h(px(14.0))
                        .gap(px(6.0))
                        .text_xs()
                        .child(
                            div()
                                .flex_shrink_0()
                                .w(px(22.0))
                                .text_color(t.text_muted)
                                .child(format!("{:>3}", line.line_number)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .children(line.spans.iter().map(|sp| {
                                    div()
                                        .whitespace_nowrap()
                                        .text_color(VitroTheme::rgb_to_hsla(
                                            sp.rgb.0, sp.rgb.1, sp.rgb.2,
                                        ))
                                        .child(sp.text.clone())
                                })),
                        )
                }))
                .into_any_element(),

            PreviewPayload::QuickLookFallback { reason, .. } => div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(152.0))
                .p(px(12.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .child(if let Some(rimg) = native_icon {
                    img(ImageSource::Render(rimg))
                        .size(px(48.0))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    icons::entry_icon(entry, 30.0, t.icon_muted).into_any_element()
                })
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child(reason.clone()),
                )
                .child(
                    div()
                        .id("btn-open-ql-fallback")
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(px(6.0))
                        .bg(t.pill_active_bg)
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_on_accent)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.quick_look_selected(cx);
                        }))
                        .child("Quick Look"),
                )
                .into_any_element(),
        },
    }
}

/// Resample waveform peaks evenly across the full clip into `target_bars` bars
/// so no tail portion of the audio is truncated.
fn downsample_peaks(peaks: &[f32], target_bars: usize) -> Vec<f32> {
    if peaks.is_empty() || target_bars == 0 {
        return vec![0.14; target_bars];
    }
    let n = peaks.len();
    if n <= target_bars {
        return peaks.to_vec();
    }
    let mut out = Vec::with_capacity(target_bars);
    for i in 0..target_bars {
        let start = (i * n) / target_bars;
        let end = (((i + 1) * n) / target_bars).max(start + 1).min(n);
        let peak = peaks[start..end]
            .iter()
            .copied()
            .fold(0.0f32, f32::max);
        out.push(peak);
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn render_media_canvas(
    video_frame: Option<std::sync::Arc<gpui::RenderImage>>,
    playing: bool,
    current_secs: f64,
    duration_secs: f64,
    progress: f32,
    peaks: Vec<f32>,
    t: VitroTheme,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let elapsed = format_clock(current_secs);
    let remaining = format!("-{}", format_clock((duration_secs - current_secs).max(0.0)));
    let bar_count = peaks.len().max(1);

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .rounded(px(10.0))
        .bg(t.canvas_bg)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .when_some(video_frame, |el, frame| {
            el.child(
                div()
                    .w_full()
                    .h(px(124.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(gpui::rgba(0x000000FF))
                    .child(
                        img(ImageSource::Render(frame))
                            .w_full()
                            .h_full()
                            .object_fit(ObjectFit::Contain),
                    ),
            )
        })
        // Playback controls & progress bar
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .px(px(8.0))
                .py(px(6.0))
                .child(small_btn(
                    "media-play-toggle",
                    if playing { "Pause" } else { "Play" },
                    t,
                    cx.listener(|this, _, _, cx| {
                        this.toggle_media_playback(cx);
                    }),
                ))
                .child(div().text_xs().text_color(t.text_secondary).child(elapsed))
                .child(
                    div()
                        .flex_1()
                        .h(px(4.0))
                        .rounded(px(999.0))
                        .bg(t.pill_bg)
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(gpui::relative(progress))
                                .bg(t.text_primary),
                        ),
                )
                .child(div().text_xs().text_color(t.text_muted).child(remaining)),
        )
        // Full-duration downsampled waveform scrubber
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .h(px(38.0))
                .px(px(8.0))
                .pb(px(6.0))
                .gap(px(2.0))
                .children(peaks.into_iter().enumerate().map(move |(idx, peak)| {
                    let frac = idx as f32 / bar_count as f32;
                    let played = frac <= progress;
                    let h = (peak * 28.0).clamp(3.0, 28.0);
                    div()
                        .id(("wf-bar", idx))
                        .flex_1()
                        .h(px(h))
                        .rounded(px(1.5))
                        .bg(if played { t.text_primary } else { t.text_muted })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.seek_media_fraction(frac, cx);
                        }))
                })),
        )
}

fn render_quick_actions(
    app: &VitroApp,
    entry: &FileEntry,
    t: VitroTheme,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let mut actions: Vec<(&'static str, &'static str)> = Vec::new();
    if entry.is_dir {
        let pinned = app.workspaces.is_pinned(&entry.path);
        actions.push(("qa-pin", if pinned { "Unpin" } else { "Pin to Sidebar" }));
        actions.push(("qa-icon", "Change Icon"));
    }
    match entry.kind {
        FileKind::Video => {
            actions.push(("qa-stills", "Extract Still"));
            actions.push(("qa-compress", "Compress"));
        }
        FileKind::Model3D => {
            actions.push(("qa-optmesh", "Optimize"));
            actions.push(("qa-compress", "Compress"));
        }
        FileKind::Document | FileKind::Markdown | FileKind::Code => {
            actions.push(("qa-exportpdf", "Export PDF"));
            actions.push(("qa-compress", "Compress"));
        }
        FileKind::Image => {
            actions.push(("qa-compress", "Compress"));
            actions.push(("qa-dup", "Duplicate"));
        }
        _ => {
            actions.push(("qa-compress", "Compress"));
        }
    }
    actions.push(("qa-copypath", "Copy Path"));
    actions.push(("qa-reveal", "Finder"));

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text_muted)
                .child("Actions"),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(5.0))
                .children(actions.into_iter().map(|(id, label)| {
                    div()
                        .id(id)
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(6.0))
                        .bg(t.pill_bg)
                        .hover(move |s| s.bg(t.pill_hover_bg))
                        .border_1()
                        .border_color(t.border_subtle)
                        .text_xs()
                        .text_color(t.text_primary)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| match id {
                            "qa-pin" => this.toggle_pin_selected_folder(cx),
                            "qa-icon" => this.open_icon_picker_for_selected(cx),
                            "qa-stills" => this.extract_still_selected(cx),
                            "qa-exportpdf" => this.export_pdf_selected(cx),
                            "qa-compress" => this.compress_selected(cx),
                            "qa-dup" => this.duplicate_selected(cx),
                            "qa-copypath" => this.copy_selected_path(cx),
                            "qa-reveal" => {
                                this.reveal_selected_in_finder();
                                cx.notify();
                            }
                            "qa-optmesh" => this.optimize_mesh_selected(cx),
                            _ => {}
                        }))
                        .child(label)
                })),
        )
}

fn small_btn(
    id: &'static str,
    label: &'static str,
    t: VitroTheme,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(5.0))
        .bg(t.pill_bg)
        .hover(move |s| s.bg(t.pill_hover_bg))
        .border_1()
        .border_color(t.border_subtle)
        .text_xs()
        .text_color(t.text_primary)
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}

fn extract_takeaway(preview: &ActivePreview, entry: &FileEntry) -> (String, Vec<(String, String)>) {
    if let ActivePreview::Loaded { payload, .. } = preview {
        let tk = match payload.as_ref() {
            PreviewPayload::Pdf { takeaway, .. }
            | PreviewPayload::Docx { takeaway, .. }
            | PreviewPayload::Markdown { takeaway, .. }
            | PreviewPayload::Code { takeaway, .. }
            | PreviewPayload::Mesh3D { takeaway, .. }
            | PreviewPayload::Image { takeaway, .. }
            | PreviewPayload::Audio { takeaway, .. }
            | PreviewPayload::Video { takeaway, .. }
            | PreviewPayload::QuickLookFallback { takeaway, .. } => takeaway,
        };
        return (tk.headline.clone(), tk.metrics.clone());
    }
    let type_label = icons::entry_type_label(entry);
    (
        format!("{type_label} · {}", entry.subtitle()),
        vec![
            ("Kind".into(), type_label.into()),
            ("Size".into(), entry.subtitle()),
        ],
    )
}
