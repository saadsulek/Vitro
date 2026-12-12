use crate::state::VitroApp;
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};
use vitro_core::{FilterChip, SmartCollection, TagColor, format_bytes};
use vitro_macos::VolumeKind;

const SIDEBAR_TAGS: [(&str, TagColor); 5] = [
    ("Design", TagColor::Blue),
    ("Urgent", TagColor::Red),
    ("In Review", TagColor::Yellow),
    ("Approved", TagColor::Green),
    ("Shared", TagColor::Purple),
];

pub fn render_sidebar(app: &VitroApp, cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let active_dir = app.current_dir();

    let quick_items = app.quick_access.clone();
    let projects = app.workspaces.projects.clone();
    let volumes = app.volumes.clone();

    div()
        .id("sidebar-scroll")
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(px(214.0))
        .h_full()
        .bg(t.sidebar_bg)
        .border_r_1()
        .border_color(t.border_subtle)
        .px(px(10.0))
        .py(px(12.0))
        .gap(px(14.0))
        .overflow_y_scroll()
        // Quick Access
        .child(
            section("Quick Access", t.text_muted).children(quick_items.into_iter().enumerate().map(
                |(idx, item)| {
                    let selected = active_dir == item.path && app.active_smart_collection.is_none();
                    let target = item.path.clone();
                    div()
                        .id(("qa", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(9.0))
                        .py(px(6.0))
                        .rounded(px(8.0))
                        .bg(if selected {
                            t.accent_soft
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .border_1()
                        .border_color(if selected {
                            t.border_selected
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .text_xs()
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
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
                        .child(item.name)
                },
            )),
        )
        // Smart Hub
        .child(section("Smart Hub", t.text_muted).children(
            [
                SmartCollection::AiCollections,
                SmartCollection::RecentlyEdited,
                SmartCollection::Shared,
            ]
            .into_iter()
            .enumerate()
            .map(|(idx, coll)| {
                let selected = app.active_smart_collection == Some(coll);
                div()
                    .id(("smart-hub", idx))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(7.0))
                    .px(px(9.0))
                    .py(px(6.0))
                    .rounded(px(8.0))
                    .bg(if selected {
                        t.accent_soft
                    } else {
                        gpui::rgba(0x00000000)
                    })
                    .text_xs()
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(if selected {
                        t.text_primary
                    } else {
                        t.text_secondary
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.activate_smart_collection(coll, cx);
                    }))
                    .child(
                        div()
                            .size(px(6.0))
                            .rounded(px(999.0))
                            .bg(t.accent),
                    )
                    .child(coll.label())
            }),
        ))
        // Projects
        .child(
            section("Projects", t.text_muted).children(projects.into_iter().enumerate().map(
                |(idx, proj)| {
                    let selected = active_dir == proj.path;
                    let target = proj.path.clone();
                    let dot = t.tag_color(proj.badge_color);
                    div()
                        .id(("proj", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .px(px(9.0))
                        .py(px(6.0))
                        .rounded(px(8.0))
                        .bg(if selected {
                            t.accent_soft
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .text_xs()
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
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
                        .child(div().size(px(8.0)).rounded(px(3.0)).bg(dot))
                        .child(proj.name)
                },
            )),
        )
        // Locations (Live mounted volumes via DiskArbitration / NSFileManager)
        .child(
            section("Locations", t.text_muted).children(volumes.into_iter().enumerate().map(
                |(idx, vol)| {
                    let selected = active_dir == vol.path;
                    let target = vol.path.clone();
                    let free_label = vol
                        .space
                        .map(|s| format_bytes(s.available_bytes))
                        .unwrap_or_default();
                    let badge = match vol.kind {
                        VolumeKind::Internal => "HD",
                        VolumeKind::ICloudDrive => "iC",
                        VolumeKind::TeamDrive => "TD",
                        VolumeKind::External => "EXT",
                    };
                    div()
                        .id(("vol", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(9.0))
                        .py(px(6.0))
                        .rounded(px(8.0))
                        .bg(if selected {
                            t.accent_soft
                        } else {
                            gpui::rgba(0x00000000)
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
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .px(px(4.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(t.pill_bg)
                                        .text_xs()
                                        .text_color(t.text_muted)
                                        .child(badge),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .whitespace_nowrap()
                                        .truncate()
                                        .text_color(if selected {
                                            t.text_primary
                                        } else {
                                            t.text_secondary
                                        })
                                        .child(vol.name),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(t.text_muted)
                                .child(free_label),
                        )
                },
            )),
        )
        // Interactive Color Tags (synced with macOS Finder tags)
        .child(
            section("Color Tags", t.text_muted).child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0))
                    .pt(px(2.0))
                    .children(SIDEBAR_TAGS.into_iter().enumerate().map(
                        |(idx, (name, color))| {
                            let chip = FilterChip::Tag(name.to_string());
                            let active = app.active_filters.contains(&chip);
                            let dot = t.tag_color(color);
                            div()
                                .id(("sidebar-tag", idx))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(5.0))
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(999.0))
                                .bg(if active { t.accent_soft } else { t.pill_bg })
                                .border_1()
                                .border_color(if active {
                                    t.border_selected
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
                                    this.toggle_filter(chip.clone(), cx);
                                }))
                                .child(div().size(px(7.0)).rounded(px(999.0)).bg(dot))
                                .child(format!("#{name}"))
                        },
                    )),
            ),
        )
}

fn section(title: &'static str, color: gpui::Rgba) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .px(px(8.0))
                .pb(px(2.0))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(title),
        )
}
