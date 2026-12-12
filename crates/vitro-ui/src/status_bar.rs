use crate::state::VitroApp;
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};
use vitro_core::format_bytes;

pub fn render_status_bar(app: &VitroApp, _cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let selected_count = app.selected_paths.len();
    let sel_summary = if selected_count == 0 {
        format!("{} items", app.entries.len())
    } else if selected_count == 1 {
        format!(
            "1 item selected • {}",
            format_bytes(app.selection_total_bytes())
        )
    } else {
        format!(
            "{selected_count} items selected • {}",
            format_bytes(app.selection_total_bytes())
        )
    };

    let free_summary = app
        .disk_space
        .map(|s| format!("{} free", format_bytes(s.available_bytes)))
        .unwrap_or_else(|| "Disk ready".into());

    let rss_mb = app.memory_footprint.phys_footprint_bytes as f64 / (1024.0 * 1024.0);
    let cache_mb = app.thumbnail_cache.current_bytes() as f64 / (1024.0 * 1024.0);

    div()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .h(px(28.0))
        .px(px(14.0))
        .bg(t.status_bg)
        .border_t_1()
        .border_color(t.border_subtle)
        .text_xs()
        .whitespace_nowrap()
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .gap(px(10.0))
                .text_color(t.text_secondary)
                .child(
                    div()
                        .whitespace_nowrap()
                        .truncate()
                        .child(format!(
                            "{sel_summary} • {free_summary} • {}",
                            app.icloud_status
                        )),
                )
                .when_some(app.toast_message.clone(), |el, msg| {
                    el.child(
                        div()
                            .flex_shrink_0()
                            .px(px(7.0))
                            .py(px(1.0))
                            .rounded(px(999.0))
                            .bg(t.accent_soft)
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap()
                            .text_color(t.accent)
                            .child(msg),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap(px(10.0))
                .whitespace_nowrap()
                .text_color(t.text_muted)
                .child(app.glass_mode.label())
                .child(format!("RAM {rss_mb:.1} MB • Cache {cache_mb:.1}/64 MB")),
        )
}
