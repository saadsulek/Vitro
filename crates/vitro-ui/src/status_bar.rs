use crate::state::VitroApp;
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};
use vitro_core::format_bytes;

pub fn render_status_bar(app: &VitroApp, _cx: &mut Context<VitroApp>) -> impl IntoElement {
    let t = app.theme;
    let visible_count = if app.is_global_search_active() {
        app.global_search_results.len()
    } else {
        app.filtered_display_entries().len()
    };
    let selected_count = app.selected_paths.len();
    let sel_summary = if selected_count == 0 {
        if visible_count == 1 {
            "1 item".to_string()
        } else {
            format!("{visible_count} items")
        }
    } else if selected_count == 1 {
        let bytes = app.selection_total_bytes();
        if bytes > 0 {
            format!("1 selected · {}", format_bytes(bytes))
        } else {
            "1 selected".to_string()
        }
    } else {
        format!(
            "{selected_count} selected · {}",
            format_bytes(app.selection_total_bytes())
        )
    };

    let free_summary = app
        .disk_space
        .map(|s| format!("{} free", format_bytes(s.available_bytes)))
        .unwrap_or_default();

    div()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .h(px(26.0))
        .px(px(12.0))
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
                .text_color(t.text_muted)
                .child(
                    div()
                        .whitespace_nowrap()
                        .truncate()
                        .child(sel_summary),
                )
                .when_some(app.toast_message.clone(), |el, msg| {
                    let toast_t = app.toast_anim.value().clamp(0.05, 1.0);
                    el.child(
                        div()
                            .flex_shrink_0()
                            .px(px(7.0))
                            .py(px(1.0))
                            .rounded(px(4.0))
                            .bg(t.pill_bg)
                            .opacity(toast_t)
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap()
                            .text_color(t.text_primary)
                            .child(msg),
                    )
                }),
        )
        .when(!free_summary.is_empty(), |el| {
            el.child(
                div()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_color(t.text_muted)
                    .child(free_summary),
            )
        })
}
