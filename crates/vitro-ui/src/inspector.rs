use crate::state::{ActivePreview, VitroApp};
use crate::theme::VitroTheme;
use gpui::{
    Context, FontWeight, ImageSource, IntoElement, MouseButton, MouseMoveEvent, ObjectFit,
    ScrollEvent, div, img, prelude::*, px,
};
use vitro_core::{FileEntry, FileKind, StatusTag};
use vitro_macos::media::format_clock;
use vitro_preview::{DocxBlock, MarkdownBlock, PreviewPayload, ShadingMode};

pub fn render_inspector_pane(app: &VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let selected = app.selected_entry().cloned();

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(px(396.0))
        .h_full()
        .bg(t.inspector_bg)
        .border_l_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        // Top bar: Visual Canvas title + collaborator/share badges + Quick Look button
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
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child("Visual Canvas & Inspector"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(999.0))
                                .bg(t.accent_soft)
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.accent)
                                .child("Local"),
                        )
                        .child(
                            div()
                                .id("btn-ql-header")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(7.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.quick_look_selected(cx);
                                }))
                                .child("Quick Look"),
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
                .p(px(24.0))
                .gap(px(6.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child("Select a file to inspect"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child("PDF, DOCX, Markdown, Code, 3D Meshes, Video & Audio render natively inline."),
                )
                .into_any_element(),
            Some(entry) => render_selected_inspector(app, entry, cx).into_any_element(),
        })
}

fn render_selected_inspector(
    app: &VitroApp,
    entry: FileEntry,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let is_fav = app.workspaces.is_favorite(&entry.path);
    let takeaway = extract_takeaway(&app.preview, &entry);
    let timeline = app.active_timeline.clone();

    div()
        .id("inspector-scroll-body")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .p(px(14.0))
        .gap(px(12.0))
        .overflow_y_scroll()
        // 1. Multi-format Interactive Preview Canvas
        .child(render_preview_canvas(app, &entry, cx))
        // 2. Title + Favorite + Native NSSharingServicePicker + Context Menu
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .overflow_hidden()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(t.text_primary)
                                .child(entry.name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_muted)
                                .child(format!(
                                    "{} • {}",
                                    entry.kind.display_name(),
                                    entry.subtitle()
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id("btn-fav-heart")
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(8.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .text_color(if is_fav { t.danger } else { t.text_secondary })
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_favorite_selected(cx);
                                }))
                                .child(if is_fav { "♥" } else { "♡" }),
                        )
                        .child(
                            div()
                                .id("btn-native-share")
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(8.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .text_color(t.text_primary)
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
                                .child("Share"),
                        )
                        .child(
                            div()
                                .id("btn-more-menu")
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(8.0))
                                .bg(t.pill_bg)
                                .border_1()
                                .border_color(t.border_subtle)
                                .text_xs()
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, ev: &gpui::ClickEvent, _, cx| {
                                    this.context_menu = Some(crate::state::ContextMenuState {
                                        position: ev.position(),
                                    });
                                    cx.notify();
                                }))
                                .child("⋯"),
                        ),
                ),
        )
        // 3. Color-coded Status Tag Pills synced with macOS Finder xattr tags
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .flex_wrap()
                .gap(px(6.0))
                .children(StatusTag::ALL.into_iter().enumerate().map(|(idx, status)| {
                    let active = entry.has_tag(status.name());
                    let color = t.tag_color(status.color());
                    div()
                        .id(("status-pill", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .px(px(9.0))
                        .py(px(4.0))
                        .rounded(px(999.0))
                        .bg(if active { t.accent_soft } else { t.pill_bg })
                        .border_1()
                        .border_color(if active { color } else { t.border_subtle })
                        .text_xs()
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if active {
                            t.text_primary
                        } else {
                            t.text_secondary
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_status_tag(status, cx);
                        }))
                        .child(div().size(px(7.0)).rounded(px(999.0)).bg(color))
                        .child(status.name())
                })),
        )
        // 4. Expandable Key Takeaway / Metadata Summary card
        .child(
            div()
                .flex()
                .flex_col()
                .p(px(10.0))
                .gap(px(7.0))
                .rounded(px(12.0))
                .bg(t.card_bg)
                .border_1()
                .border_color(t.border_subtle)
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
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child("Key Takeaway & Metadata"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_muted)
                                .child(if app.takeaway_expanded { "Hide" } else { "Show" }),
                        ),
                )
                .when(app.takeaway_expanded, |card| {
                    card.child(
                        div()
                            .text_xs()
                            .text_color(t.text_secondary)
                            .child(takeaway.0),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(6.0))
                            .children(takeaway.1.into_iter().map(|(k, v)| {
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(4.0))
                                    .px(px(7.0))
                                    .py(px(3.0))
                                    .rounded(px(6.0))
                                    .bg(t.pill_bg)
                                    .text_xs()
                                    .child(div().text_color(t.text_muted).child(format!("{k}:")))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child(v),
                                    )
                            })),
                    )
                }),
        )
        // 5. Contextual Quick Actions
        .child(render_quick_actions(&entry, t, cx))
        // 6. Activity / History Timeline
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .pt(px(2.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_muted)
                        .child("Activity & History"),
                )
                .children(timeline.into_iter().take(4).map(|ev| {
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(9.0))
                        .py(px(6.0))
                        .rounded(px(9.0))
                        .bg(t.pill_bg)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(1.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(t.text_primary)
                                        .child(ev.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.text_muted)
                                        .child(ev.detail.clone()),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_secondary)
                                .child(ev.formatted_time()),
                        )
                })),
        )
}

fn render_preview_canvas(
    app: &VitroApp,
    entry: &FileEntry,
    cx: &mut Context<VitroApp>,
) -> gpui::AnyElement {
    let t = app.theme;

    if entry.is_dir {
        return div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w_full()
            .h(px(180.0))
            .items_center()
            .justify_center()
            .rounded(px(14.0))
            .bg(t.canvas_bg)
            .border_1()
            .border_color(t.border_subtle)
            .gap(px(6.0))
            .child(
                div()
                    .px(px(14.0))
                    .py(px(8.0))
                    .rounded(px(10.0))
                    .bg(t.kind_badge_bg(FileKind::Folder))
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(t.kind_badge_fg(FileKind::Folder))
                    .child("FOLDER STACK"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(t.text_secondary)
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
            .h(px(230.0))
            .rounded(px(14.0))
            .bg(t.canvas_bg)
            .border_1()
            .border_color(t.border_subtle)
            .text_xs()
            .text_color(t.text_muted)
            .child("Rendering native preview…")
            .into_any_element(),

        ActivePreview::Error { message, .. } => div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(190.0))
            .p(px(14.0))
            .gap(px(8.0))
            .rounded(px(14.0))
            .bg(t.canvas_bg)
            .border_1()
            .border_color(t.border_subtle)
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_primary)
                    .child("Inline preview unavailable"),
            )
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
                    .h(px(280.0))
                    .rounded(px(14.0))
                    .bg(t.canvas_bg)
                    .border_1()
                    .border_color(t.border_subtle)
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .p(px(8.0))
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
                            .px(px(10.0))
                            .py(px(6.0))
                            .bg(t.header_bg)
                            .border_t_1()
                            .border_color(t.border_subtle)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(small_btn("pdf-prev", "‹", t, cx.listener(move |this, _, _, cx| {
                                        this.update_pdf_view(p_idx.saturating_sub(1), cur_zoom, cx);
                                    })))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.text_secondary)
                                            .child(format!("Page {} / {}", p_idx + 1, p_cnt)),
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
                                    .gap(px(5.0))
                                    .child(small_btn("pdf-zout", "-", t, cx.listener(move |this, _, _, cx| {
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
                    "{} • {} tris • {} verts",
                    mesh.stats.format, mesh.stats.triangle_count, mesh.stats.vertex_count
                );
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .w_full()
                    .h(px(280.0))
                    .rounded(px(14.0))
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
                            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                                if !this.orbit_dragging {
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
                                    .top(px(8.0))
                                    .left(px(8.0))
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(6.0))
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
                            .px(px(10.0))
                            .py(px(6.0))
                            .bg(t.header_bg)
                            .border_t_1()
                            .border_color(t.border_subtle)
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.text_muted)
                                    .child("Drag: Orbit • Shift+Drag: Pan • Scroll: Zoom"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(5.0))
                                    .child(small_btn(
                                        "3d-mode",
                                        if is_wire { "Matcap" } else { "Wireframe" },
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
                .items_center()
                .justify_center()
                .w_full()
                .h(px(260.0))
                .p(px(8.0))
                .rounded(px(14.0))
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
                    .map(|w| w.peaks.clone())
                    .unwrap_or_else(|| vec![0.18; 48]);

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

                render_media_canvas(
                    None,
                    playing,
                    cur,
                    dur,
                    progress,
                    waveform.peaks.clone(),
                    t,
                    cx,
                )
                .into_any_element()
            }

            PreviewPayload::Docx { document, .. } => div()
                .id("docx-preview-scroll")
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w_full()
                .h(px(240.0))
                .p(px(12.0))
                .gap(px(7.0))
                .rounded(px(14.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .overflow_y_scroll()
                .when_some(render_image.clone(), |el, rimg| {
                    el.child(
                        img(ImageSource::Render(rimg))
                            .max_h(px(90.0))
                            .object_fit(ObjectFit::Contain),
                    )
                })
                .children(document.blocks.iter().take(12).map(|blk| match blk {
                    DocxBlock::Heading { level, text } => div()
                        .text_sm()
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
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(t.border_subtle)
                        .children(rows.iter().take(4).map(|r| {
                            div()
                                .flex()
                                .flex_row()
                                .border_b_1()
                                .border_color(t.border_subtle)
                                .children(r.iter().take(4).map(|cell| {
                                    div()
                                        .flex_1()
                                        .px(px(6.0))
                                        .py(px(3.0))
                                        .text_xs()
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
                .h(px(240.0))
                .p(px(12.0))
                .gap(px(6.0))
                .rounded(px(14.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .overflow_y_scroll()
                .children(blocks.iter().take(14).map(|blk| match blk {
                    MarkdownBlock::Heading { level, text } => div()
                        .text_sm()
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
                        .pl(px(8.0))
                        .border_l_2()
                        .border_color(t.accent)
                        .text_xs()
                        .text_color(t.text_muted)
                        .child(text.clone())
                        .into_any_element(),
                    MarkdownBlock::CodeBlock { code, .. } => div()
                        .p(px(8.0))
                        .rounded(px(7.0))
                        .bg(t.card_bg)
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
                .h(px(240.0))
                .p(px(10.0))
                .gap(px(2.0))
                .rounded(px(14.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .overflow_y_scroll()
                .children(preview.lines.iter().take(16).map(|line| {
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(8.0))
                        .text_xs()
                        .child(
                            div()
                                .w(px(26.0))
                                .text_color(t.text_muted)
                                .child(format!("{:>3}", line.line_number)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_1()
                                .overflow_hidden()
                                .children(line.spans.iter().map(|sp| {
                                    div()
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
                .items_center()
                .justify_center()
                .w_full()
                .h(px(200.0))
                .p(px(16.0))
                .gap(px(10.0))
                .rounded(px(14.0))
                .bg(t.canvas_bg)
                .border_1()
                .border_color(t.border_subtle)
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_secondary)
                        .child(reason.clone()),
                )
                .child(
                    div()
                        .id("btn-open-ql-fallback")
                        .px(px(14.0))
                        .py(px(6.0))
                        .rounded(px(999.0))
                        .bg(t.pill_active_bg)
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_on_accent)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.quick_look_selected(cx);
                        }))
                        .child("Open Native Quick Look (Space)"),
                )
                .into_any_element(),
        },
    }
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
        .w_full()
        .rounded(px(14.0))
        .bg(t.canvas_bg)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .when_some(video_frame, |el, frame| {
            el.child(
                div()
                    .w_full()
                    .h(px(150.0))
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
        // Playback controls & scrub bar (`0:00` / `-0:20`)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .px(px(10.0))
                .py(px(8.0))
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
                        .h(px(5.0))
                        .rounded(px(999.0))
                        .bg(t.pill_bg)
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(gpui::relative(progress))
                                .bg(t.accent),
                        ),
                )
                .child(div().text_xs().text_color(t.text_muted).child(remaining))
                .child(small_btn(
                    "media-fullscreen",
                    "↗",
                    t,
                    cx.listener(|this, _, _, cx| {
                        this.quick_look_selected(cx);
                    }),
                )),
        )
        // Downsampled Symphonia peak waveform bar directly beneath player
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .h(px(46.0))
                .px(px(10.0))
                .pb(px(8.0))
                .gap(px(2.0))
                .children(peaks.into_iter().take(64).enumerate().map(move |(idx, peak)| {
                    let frac = idx as f32 / bar_count.min(64) as f32;
                    let played = frac <= progress;
                    let h = (peak * 34.0).clamp(4.0, 34.0);
                    div()
                        .id(("wf-bar", idx))
                        .flex_1()
                        .h(px(h))
                        .rounded(px(2.0))
                        .bg(if played { t.accent } else { t.text_muted })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.seek_media_fraction(frac, cx);
                        }))
                })),
        )
}

fn render_quick_actions(
    entry: &FileEntry,
    t: VitroTheme,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let mut actions: Vec<(&'static str, &'static str)> = Vec::new();
    match entry.kind {
        FileKind::Video => {
            actions.push(("qa-stills", "Extract Stills"));
            actions.push(("qa-compress", "Compress"));
        }
        FileKind::Model3D => {
            actions.push(("qa-optmesh", "Optimize Mesh"));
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
    actions.push(("qa-reveal", "Reveal in Finder"));

    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child("Quick Actions"),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(6.0))
                .children(actions.into_iter().map(|(id, label)| {
                    div()
                        .id(id)
                        .px(px(10.0))
                        .py(px(5.0))
                        .rounded(px(999.0))
                        .bg(t.pill_bg)
                        .border_1()
                        .border_color(t.border_subtle)
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_primary)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| match id {
                            "qa-stills" => this.extract_still_selected(cx),
                            "qa-exportpdf" => this.export_pdf_selected(cx),
                            "qa-compress" => this.compress_selected(cx),
                            "qa-dup" => this.duplicate_selected(cx),
                            "qa-copypath" => this.copy_selected_path(cx),
                            "qa-reveal" => this.reveal_selected_in_finder(),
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
        .px(px(7.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .bg(t.pill_bg)
        .border_1()
        .border_color(t.border_subtle)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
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
    (
        format!("{} • {}", entry.kind.display_name(), entry.subtitle()),
        vec![
            ("Kind".into(), entry.kind.display_name().into()),
            ("Size".into(), entry.subtitle()),
        ],
    )
}
