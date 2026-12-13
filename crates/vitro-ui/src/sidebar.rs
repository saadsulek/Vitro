use crate::icons;
use crate::state::{DraggedFile, VitroApp};
use gpui::{
    Context, ExternalPaths, FontWeight, ImageSource, IntoElement, ObjectFit, div, img, prelude::*,
    px,
};
use vitro_core::FolderIconOverride;
use vitro_macos::VolumeKind;

pub fn render_sidebar(
    app: &mut VitroApp,
    width: f32,
    open_progress: f32,
    cx: &mut Context<VitroApp>,
) -> impl IntoElement {
    let t = app.theme;
    let active_dir = app.current_dir();

    let quick_items = app.quick_access.clone();
    let projects = app.workspaces.projects.clone();
    let volumes = app.volumes.clone();
    let has_pinned = !projects.is_empty();

    let place_rows: Vec<_> = quick_items
        .into_iter()
        .enumerate()
        .map(|(idx, item)| {
            let selected = active_dir == item.path;
            let target = item.path.clone();
            let icon_color = if selected {
                t.text_primary
            } else {
                t.icon_muted
            };
            let place_icon = match app.folder_icon_override(&item.path) {
                Some(FolderIconOverride::ImageFile(img_path)) => {
                    if let Some(rimg) = app.load_custom_folder_image(&img_path) {
                        img(ImageSource::Render(rimg))
                            .flex_shrink_0()
                            .size(px(14.5))
                            .rounded(px(3.0))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else {
                        icons::sidebar_place_icon(item.icon_key, 14.0, icon_color)
                            .into_any_element()
                    }
                }
                Some(FolderIconOverride::Preset(id)) => {
                    let bytes = icons::preset_icon_bytes(&id).unwrap_or(icons::FOLDER_SMALL);
                    icons::icon(bytes, 14.0, t.folder_color).into_any_element()
                }
                None => {
                    icons::sidebar_place_icon(item.icon_key, 14.0, icon_color).into_any_element()
                }
            };
            div()
                .id(("qa", idx))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .bg(if selected {
                    t.accent_soft
                } else {
                    gpui::rgba(0x00000000)
                })
                .hover(move |s| {
                    s.bg(if selected {
                        t.accent_soft
                    } else {
                        t.pill_hover_bg
                    })
                })
                .text_xs()
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate_to(target.clone(), cx);
                }))
                .child(place_icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_nowrap()
                        .truncate()
                        .child(item.name),
                )
        })
        .collect();

    let pinned_rows: Vec<_> = projects
        .into_iter()
        .enumerate()
        .map(|(idx, proj)| {
            let selected = active_dir == proj.path;
            let target = proj.path.clone();
            let proj_id = proj.id.clone();
            let folder_icon = match app.folder_icon_override(&proj.path) {
                Some(FolderIconOverride::ImageFile(img_path)) => {
                    if let Some(rimg) = app.load_custom_folder_image(&img_path) {
                        img(ImageSource::Render(rimg))
                            .flex_shrink_0()
                            .size(px(14.5))
                            .rounded(px(3.0))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else {
                        icons::icon(icons::FOLDER_SMALL, 13.5, t.folder_color).into_any_element()
                    }
                }
                Some(FolderIconOverride::Preset(id)) => {
                    let bytes = icons::preset_icon_bytes(&id).unwrap_or(icons::FOLDER_SMALL);
                    icons::icon(bytes, 13.5, t.folder_color).into_any_element()
                }
                None => icons::icon(icons::FOLDER_SMALL, 13.5, t.folder_color).into_any_element(),
            };
            div()
                .id(("proj", idx))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .bg(if selected {
                    t.accent_soft
                } else {
                    gpui::rgba(0x00000000)
                })
                .hover(move |s| {
                    s.bg(if selected {
                        t.accent_soft
                    } else {
                        t.pill_hover_bg
                    })
                })
                .text_xs()
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate_to(target.clone(), cx);
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_1()
                        .min_w_0()
                        .gap(px(8.0))
                        .child(folder_icon)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .whitespace_nowrap()
                                .truncate()
                                .child(proj.name),
                        ),
                )
                .child(
                    div()
                        .id(("proj-unpin", idx))
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(16.0))
                        .rounded(px(4.0))
                        .hover(move |s| s.bg(t.pill_bg))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.unpin_workspace(&proj_id, cx);
                        }))
                        .child(icons::icon(icons::CLOSE, 10.0, t.text_muted)),
                )
        })
        .collect();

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
                .id("sidebar-scroll")
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w(px(width))
                .h_full()
                .bg(t.sidebar_bg)
                .px(px(8.0))
                .py(px(10.0))
                .gap(px(16.0))
                .overflow_y_scroll()
        .drag_over::<DraggedFile>(move |style, dragged, _, _| {
            if dragged.is_dir {
                style.border_r_2().border_color(t.border_selected)
            } else {
                style
            }
        })
        .on_drop(cx.listener(|this, dragged: &DraggedFile, _, cx| {
            if dragged.is_dir {
                this.pin_folder(dragged.path.clone(), cx);
            } else {
                this.set_toast("Only folders can be pinned");
                cx.notify();
            }
        }))
        .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
            this.pin_external_drop(paths.paths(), cx);
        }))
        // Places
        .child(section("Places", t.text_muted).children(place_rows))
        // Locations (Live mounted volumes)
        .child(
            section("Locations", t.text_muted).children(volumes.into_iter().enumerate().map(
                |(idx, vol)| {
                    let selected = active_dir == vol.path;
                    let target = vol.path.clone();
                    let vol_icon = match vol.kind {
                        VolumeKind::ICloudDrive | VolumeKind::TeamDrive => icons::CLOUD,
                        VolumeKind::Internal | VolumeKind::External => icons::DRIVE,
                    };
                    let icon_color = if selected {
                        t.text_primary
                    } else {
                        t.icon_muted
                    };
                    div()
                        .id(("vol", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(6.0))
                        .bg(if selected {
                            t.accent_soft
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .hover(move |s| {
                            s.bg(if selected {
                                t.accent_soft
                            } else {
                                t.pill_hover_bg
                            })
                        })
                        .text_xs()
                        .font_weight(if selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if selected {
                            t.text_primary
                        } else {
                            t.text_secondary
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.navigate_to(target.clone(), cx);
                        }))
                        .child(icons::icon(vol_icon, 14.0, icon_color))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .whitespace_nowrap()
                                .truncate()
                                .child(vol.name),
                        )
                },
            )),
        )
        // Pinned folders (drag any folder onto the sidebar or click + to pin current folder)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(8.0))
                        .pb(px(3.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_muted)
                                .child("Pinned"),
                        )
                        .child(
                            div()
                                .id("btn-sidebar-pin-current")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(18.0))
                                .rounded(px(4.0))
                                .hover(move |s| s.bg(t.pill_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_pin_current_folder(cx);
                                }))
                                .child(icons::icon(icons::PLUS, 11.5, t.text_muted)),
                        ),
                )
                .when(!has_pinned, |el| {
                    el.child(
                        div()
                            .px(px(8.0))
                            .py(px(4.0))
                            .text_xs()
                            .text_color(t.text_muted)
                            .child("Drop folder or click +"),
                    )
                })
                .children(pinned_rows),
        ),
        )
}

fn section(title: &'static str, color: gpui::Rgba) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .px(px(8.0))
                .pb(px(3.0))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(title),
        )
}
