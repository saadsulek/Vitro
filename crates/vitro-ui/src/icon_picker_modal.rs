use crate::icons::{self, FOLDER_PRESETS};
use crate::state::VitroApp;
use gpui::{
    Context, FontWeight, ImageSource, IntoElement, MouseButton, ObjectFit, div, img, prelude::*, px,
};
use std::path::PathBuf;
use vitro_core::FolderIconOverride;

pub fn render_icon_picker_modal(
    app: &mut VitroApp,
    target_folder: PathBuf,
    anim_t: f32,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let folder_name = vitro_core::tabs::title_for_path(&target_folder);
    let current_override = app
        .settings_store
        .settings
        .custom_folder_icons
        .get(&target_folder)
        .cloned();
    let has_override = current_override.is_some();

    let preview_visual = match &current_override {
        Some(FolderIconOverride::Preset(id)) => {
            if let Some(bytes) = icons::preset_icon_bytes(id) {
                icons::icon(bytes, 38.0, t.folder_color).into_any_element()
            } else {
                icons::folder_icon_large(44.0, 36.0, t.folder_color).into_any_element()
            }
        }
        Some(FolderIconOverride::ImageFile(img_path)) => {
            if let Some(rimg) = app.load_custom_folder_image(img_path) {
                img(ImageSource::Render(rimg))
                    .size(px(42.0))
                    .rounded(px(6.0))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else {
                icons::folder_icon_large(44.0, 36.0, t.folder_color).into_any_element()
            }
        }
        None => icons::folder_icon_large(44.0, 36.0, t.folder_color).into_any_element(),
    };

    let target_for_image = target_folder.clone();
    let target_for_reset = target_folder.clone();

    let t_clamped = anim_t.clamp(0.0, 1.0);
    let slide_y = (1.0 - t_clamped) * 12.0;

    div()
        .id("icon-picker-backdrop")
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
                this.close_icon_picker(cx);
            }),
        )
        .on_mouse_down(MouseButton::Right, |_, _, cx| {
            cx.stop_propagation();
        })
        .child(
            div()
                .id("icon-picker-dialog")
                .mt(px(slide_y))
                .flex()
                .flex_col()
                .w(px(420.0))
                .max_h(px(520.0))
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
                // Header
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .justify_between()
                        .px(px(16.0))
                        .py(px(12.0))
                        .border_b_1()
                        .border_color(t.border_subtle)
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(px(48.0))
                                        .rounded(px(8.0))
                                        .bg(t.canvas_bg)
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .child(preview_visual),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(t.text_primary)
                                                .child("Folder Icon"),
                                        )
                                        .child(
                                            div()
                                                .max_w(px(260.0))
                                                .text_xs()
                                                .whitespace_nowrap()
                                                .truncate()
                                                .text_color(t.text_muted)
                                                .child(folder_name),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id("btn-close-icon-picker")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(24.0))
                                .rounded(px(6.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_icon_picker(cx);
                                }))
                                .child(icons::icon(icons::CLOSE, 12.0, t.text_muted)),
                        ),
                )
                // Body: 4x4 grid of built-in minimalist presets
                .child(
                    div()
                        .id("icon-picker-scroll")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .p(px(14.0))
                        .gap(px(10.0))
                        .overflow_y_scroll()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_muted)
                                .child("Minimalist Presets"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .children(FOLDER_PRESETS.chunks(4).enumerate().map(
                                    |(row_idx, chunk)| {
                                        div()
                                            .flex()
                                            .flex_row()
                                            .w_full()
                                            .gap(px(6.0))
                                            .children(chunk.iter().enumerate().map(
                                                |(col_idx, preset)| {
                                                    let active = matches!(
                                                        &current_override,
                                                        Some(FolderIconOverride::Preset(id)) if id == preset.id
                                                    );
                                                    let folder_target = target_folder.clone();
                                                    let preset_id = preset.id.to_string();
                                                    div()
                                                        .id((
                                                            "icon-preset",
                                                            row_idx * 4 + col_idx,
                                                        ))
                                                        .flex()
                                                        .flex_col()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .items_center()
                                                        .justify_center()
                                                        .gap(px(5.0))
                                                        .py(px(10.0))
                                                        .rounded(px(8.0))
                                                        .bg(if active {
                                                            t.pill_active_bg
                                                        } else {
                                                            t.card_bg
                                                        })
                                                        .hover(move |s| {
                                                            s.bg(if active {
                                                                t.pill_active_bg
                                                            } else {
                                                                t.card_hover_bg
                                                            })
                                                        })
                                                        .border_1()
                                                        .border_color(if active {
                                                            t.pill_active_bg
                                                        } else {
                                                            t.border_subtle
                                                        })
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.set_folder_icon_preset(
                                                                    folder_target.clone(),
                                                                    preset_id.clone(),
                                                                    cx,
                                                                );
                                                            },
                                                        ))
                                                        .child(icons::icon(
                                                            preset.bytes,
                                                            20.0,
                                                            if active {
                                                                t.text_on_accent
                                                            } else {
                                                                t.folder_color
                                                            },
                                                        ))
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(if active {
                                                                    t.text_on_accent
                                                                } else {
                                                                    t.text_secondary
                                                                })
                                                                .child(preset.label),
                                                        )
                                                },
                                            ))
                                    },
                                )),
                        ),
                )
                // Footer: Choose Image... + Reset to Default + Done
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .justify_between()
                        .px(px(14.0))
                        .py(px(10.0))
                        .border_t_1()
                        .border_color(t.border_subtle)
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .id("btn-choose-icon-image")
                                        .px(px(10.0))
                                        .py(px(5.0))
                                        .rounded(px(6.0))
                                        .bg(t.pill_bg)
                                        .hover(move |s| s.bg(t.pill_hover_bg))
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(t.text_primary)
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.prompt_custom_folder_icon_image(
                                                target_for_image.clone(),
                                                cx,
                                            );
                                        }))
                                        .child("Choose Image…"),
                                )
                                .when(has_override, |row| {
                                    row.child(
                                        div()
                                            .id("btn-reset-folder-icon")
                                            .px(px(9.0))
                                            .py(px(5.0))
                                            .rounded(px(6.0))
                                            .hover(move |s| s.bg(t.pill_hover_bg))
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.reset_folder_icon(&target_for_reset, cx);
                                            }))
                                            .child("Reset"),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .id("btn-done-icon-picker")
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(t.pill_active_bg)
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_on_accent)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_icon_picker(cx);
                                }))
                                .child("Done"),
                        ),
                ),
        )
}
