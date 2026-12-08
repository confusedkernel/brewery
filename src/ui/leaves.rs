use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{List, ListItem, ListState};

use crate::app::{App, InputMode, SortMode};
use crate::ui::util::{panel_block, panel_title, styled_line, symbol};

pub fn draw_leaves_panel(frame: &mut ratatui::Frame, area: Rect, app: &App, is_focused: bool) {
    let theme = &app.theme;

    let (title, list_items, selected_pos) = if matches!(
        app.input_mode,
        InputMode::PackageSearch | InputMode::PackageResults
    ) {
        let results = &app.package_results;
        let title = format!(" Results ({})", results.len());
        let rows = if results.is_empty() {
            vec![styled_item("  No results yet", theme.text_muted)]
        } else {
            results
                .iter()
                .map(|item| styled_item(format!(" {item}"), theme.text_primary))
                .collect()
        };
        (title, rows, app.package_results_selected)
    } else if app.is_cask_mode() {
        let casks = &app.filtered_casks;
        let title = format!(" Casks ({})", casks.len());
        let rows = if casks.is_empty() {
            let empty_label = if app.casks.is_empty() && app.casks_job.is_running() {
                "  Loading casks..."
            } else {
                "  No casks found"
            };
            vec![styled_item(empty_label, theme.text_muted)]
        } else {
            casks
                .iter()
                .filter_map(|idx| app.casks.get(*idx))
                .map(|item| {
                    let marker = if app.is_outdated_cask(item.as_str()) {
                        format!("{} ", symbol(app, "↑", "^"))
                    } else {
                        String::new()
                    };
                    styled_item(format!(" {marker}{item}"), theme.text_primary)
                })
                .collect()
        };
        let selected = app
            .selected_cask_index
            .and_then(|selected| casks.iter().position(|idx| *idx == selected));
        (title, rows, selected)
    } else {
        let leaves = &app.filtered_leaves;
        let filter_suffix = if app.leaves_outdated_only {
            format!(" {} outdated", symbol(app, "·", "|"))
        } else {
            String::new()
        };
        let scope = if app.leaves_only {
            "Leaves"
        } else {
            "Formulae"
        };
        let sort_suffix = match app.sort_mode {
            SortMode::Name => String::new(),
            mode => format!(" {} by {}", symbol(app, "·", "|"), mode.label()),
        };
        let title = format!(
            " {scope} ({}){}{}",
            leaves.len(),
            filter_suffix,
            sort_suffix
        );
        let rows = if leaves.is_empty() {
            let empty_label = if app.leaves_outdated_only {
                if app.system_status.is_some() {
                    "  No outdated packages"
                } else {
                    "  No outdated data yet (press h)"
                }
            } else if app.leaves.is_empty() && app.leaves_job.is_running() {
                "  Loading formulae..."
            } else if app.leaves.is_empty() {
                "  Nothing installed found"
            } else {
                "  No matches"
            };
            vec![styled_item(empty_label, theme.text_muted)]
        } else {
            leaves
                .iter()
                .filter_map(|idx| app.leaves.get(*idx))
                .map(|item| {
                    let mut marker = String::new();
                    if app.is_outdated_leaf(item.as_str()) {
                        marker.push_str(symbol(app, "↑", "^"));
                        marker.push(' ');
                    }
                    if app.is_pinned(item.as_str()) {
                        marker.push_str(symbol(app, "", "*"));
                        marker.push(' ');
                    }
                    styled_item(format!(" {marker}{item}"), theme.text_primary)
                })
                .collect()
        };
        let selected = app
            .selected_index
            .and_then(|selected| leaves.iter().position(|idx| *idx == selected));
        (title, rows, selected)
    };

    let block = panel_block(
        app,
        panel_title(title, theme.accent, is_focused),
        is_focused,
    );

    let leaves_list = List::new(list_items)
        .block(block)
        .style(Style::default().bg(theme.bg_panel))
        .highlight_style(
            Style::default()
                .bg(theme.bg_selection)
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(symbol(app, "▌", "> "));

    let mut list_state = ListState::default();
    list_state.select(selected_pos);
    frame.render_stateful_widget(leaves_list, area, &mut list_state);
}

fn styled_item(text: impl Into<String>, color: Color) -> ListItem<'static> {
    ListItem::new(styled_line(text, color))
}
