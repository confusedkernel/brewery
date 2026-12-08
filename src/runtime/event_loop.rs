use std::io;
use std::time::Duration;

use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::size;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;

use crate::app::App;
use crate::runtime::input::{handle_key_event, handle_mouse_event};
use crate::runtime::messages::{create_channels, handle_auto_details, process_pending_messages};
use crate::ui::{draw, keymap, layout};

/// Poll interval while spinner/progress is active.
const ACTIVE_TICK_RATE: Duration = Duration::from_millis(80);

/// Maximum poll interval while app is idle.
const IDLE_TICK_RATE: Duration = Duration::from_secs(1);

/// Debounce delay for auto-fetching details when selection changes.
/// This prevents rapid-fire requests when scrolling quickly through lists.
/// Details will only be fetched after the user has stopped on an item for this duration.
const DETAILS_DEBOUNCE: Duration = Duration::from_millis(300);

/// Periodic background status refresh (outdated/services/doctor).
const BACKGROUND_STATUS_REFRESH: Duration = Duration::from_secs(5 * 60);

pub async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    mut app: App,
) -> anyhow::Result<()> {
    let mut channels = create_channels();
    let mut last_uptime_second = app.started_at.elapsed().as_secs();
    let mut mouse_capture_enabled = app.mouse_enabled;

    let mut last_fetched_leaf: Option<String> = None;

    // Kick off all startup fetches in parallel (non-blocking)
    app.request_leaves(&channels.tx);
    app.request_casks(&channels.tx);
    app.request_status(&channels.tx);
    app.request_doctor(&channels.tx);
    app.request_sizes(&channels.tx);
    app.request_graph(&channels.tx);

    loop {
        let current_uptime_second = app.started_at.elapsed().as_secs();
        if current_uptime_second != last_uptime_second {
            app.needs_redraw = true;
            last_uptime_second = current_uptime_second;
        }

        // Only redraw when needed
        if app.needs_redraw {
            terminal.draw(|frame| draw(frame, &app))?;
            app.needs_redraw = false;
        }

        process_pending_messages(&mut app, &mut channels);

        if !app.command_job.is_running()
            && !app.status_job.is_running()
            && app
                .status_job
                .finished_at
                .is_some_and(|last| last.elapsed() >= BACKGROUND_STATUS_REFRESH)
        {
            app.request_status(&channels.tx);
            app.request_doctor(&channels.tx);
        }

        // Debounced auto-fetch details for package search results
        // Skip if user is rapidly scrolling to reduce CPU load
        handle_auto_details(
            &mut app,
            &mut last_fetched_leaf,
            &channels.tx,
            DETAILS_DEBOUNCE,
        );

        // Polling blocks the loop, so an idle-length wait would hold the
        // details debounce (and any message that lands meanwhile) for up to a
        // second. Stay on the short tick while a selection is settling.
        let settling = app
            .last_selection_change
            .is_some_and(|changed| changed.elapsed() < DETAILS_DEBOUNCE * 2);
        let tick_rate = if app.is_busy() || settling || app.pending_details.is_some() {
            ACTIVE_TICK_RATE
        } else {
            IDLE_TICK_RATE
        };

        if event::poll(tick_rate)? {
            let max_offset = help_max_offset();
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if let Some(result) = handle_key_event(&mut app, key, &channels, max_offset) {
                        return result;
                    }
                }
                Event::Mouse(mouse) => {
                    if app.mouse_enabled {
                        handle_mouse_event(&mut app, mouse, max_offset);
                    }
                }
                Event::Resize(_, _) => {
                    app.needs_redraw = true;
                }
                _ => {}
            }
        }

        sync_mouse_capture(terminal, &mut mouse_capture_enabled, app.mouse_enabled)?;

        app.on_tick();
    }
}

fn sync_mouse_capture(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    mouse_capture_enabled: &mut bool,
    mouse_enabled: bool,
) -> anyhow::Result<()> {
    if *mouse_capture_enabled == mouse_enabled {
        return Ok(());
    }

    if mouse_enabled {
        execute!(terminal.backend_mut(), EnableMouseCapture)?;
    } else {
        execute!(terminal.backend_mut(), DisableMouseCapture)?;
    }

    *mouse_capture_enabled = mouse_enabled;
    Ok(())
}

fn help_max_offset() -> usize {
    let (cols, rows) = size().unwrap_or((0, 0));
    let visible_height = layout::help_visible_line_capacity(Rect::new(0, 0, cols, rows));
    keymap::line_count().saturating_sub(visible_height)
}
