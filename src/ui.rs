use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Tabs, Wrap},
};

use crate::{
    app::{ActivePanel, App, InputMode, RequestTab},
    models::HttpMethod,
};

const COLOR_BG: Color = Color::Rgb(18, 18, 24); // Dark background
const COLOR_PANEL: Color = Color::Rgb(28, 28, 38); // Panel background
const COLOR_BORDER: Color = Color::Rgb(60, 60, 90); // Default border
const COLOR_ACTIVE: Color = Color::Rgb(130, 100, 255); // Active/selected (purple)
const COLOR_TEXT: Color = Color::Rgb(220, 220, 240); // Normal text
const COLOR_DIM: Color = Color::Rgb(100, 100, 130); // Dimmed/secondary text
const COLOR_SUCCESS: Color = Color::Rgb(80, 200, 120); // Green for 2xx
const COLOR_WARNING: Color = Color::Rgb(255, 180, 50); // Yellow for 3xx
const COLOR_ERROR: Color = Color::Rgb(255, 80, 80); // Red for 4xx/5xx
const COLOR_GET: Color = Color::Rgb(80, 180, 255); // Blue for GET
const COLOR_POST: Color = Color::Rgb(80, 220, 120); // Green for POST
const COLOR_PUT: Color = Color::Rgb(255, 165, 50); // Orange for PUT
const COLOR_PATCH: Color = Color::Rgb(180, 100, 255); // Purple for PATCH
const COLOR_DELETE: Color = Color::Rgb(255, 80, 80); // Red for DELETE
const COLOR_HEADER_BG: Color = Color::Rgb(35, 35, 55); // Header bar background

// for getting the color for an HTTP method
fn method_color(method: &HttpMethod) -> Color {
    match method {
        HttpMethod::GET => COLOR_GET,
        HttpMethod::POST => COLOR_POST,
        HttpMethod::PUT => COLOR_PUT,
        HttpMethod::PATCH => COLOR_PATCH,
        HttpMethod::DELETE => COLOR_DELETE,
    }
}

// for getting the color for an HTTP status code
fn status_color(status: u16) -> Color {
    match status {
        200..=299 => COLOR_SUCCESS,
        300..=399 => COLOR_WARNING,
        _ => COLOR_ERROR,
    }
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    let size = frame.size();

    frame.render_widget(Block::default().style(Style::default().bg(COLOR_BG)), size);

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(1),
        ])
        .split(size);

    draw_header(frame, app, main_chunks[0]);
    draw_main_content(frame, app, main_chunks[1]);
    // draw_status_bar(frame, app, main_chunks[2]);

    // if let Some(ref notification) = app.notification {
    //     draw_notification(frame, notification, size);
    // }

    // match app.input_mode {
    //     InputMode::NewCollection
    //     | InputMode::NewRequest
    //     | InputMode::NewEnvironment
    //     | InputMode::ImportPath => {
    //         draw_input_popup(frame, app, size);
    //     }
    //     _ => {}
    // }

    // if app.active_panel == ActivePanel::Help {
    //     draw_help_popup(frame, size);
    // }
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(13),
            Constraint::Length(10),
            Constraint::Min(20),
            Constraint::Length(21),
        ])
        .split(area);

    let title = Paragraph::new(" ApiClient ")
        .style(
            Style::default()
                .fg(COLOR_ACTIVE)
                .bg(COLOR_HEADER_BG)
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(COLOR_ACTIVE))
                .style(Style::default().bg(COLOR_HEADER_BG)),
        );
    frame.render_widget(title, chunks[0]);

    let method = &app.current_request.method;
    let method_text = Paragraph::new(format!(" {} ", method.as_str()))
        .style(
            Style::default()
                .fg(Color::Black)
                .bg(method_color(method))
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(method_color(method)))
                .style(Style::default().bg(COLOR_HEADER_BG)),
        );
    frame.render_widget(method_text, chunks[1]);

    let url_display = if app.current_request.url.is_empty() {
        "Enter URL here...".to_string()
    } else {
        app.current_request.url.clone()
    };

    let url_style = if app.current_request.url.is_empty() {
        Style::default().fg(COLOR_DIM).bg(COLOR_HEADER_BG)
    } else if app.input_mode == InputMode::EditingUrl {
        Style::default().fg(Color::White).bg(Color::Rgb(40, 40, 70))
    } else {
        Style::default().fg(COLOR_TEXT).bg(COLOR_HEADER_BG)
    };

    let url_bar = Paragraph::new(format!(" {}", url_display))
        .style(url_style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(
                    Style::default().fg(if app.input_mode == InputMode::EditingUrl {
                        COLOR_ACTIVE
                    } else {
                        COLOR_BORDER
                    }),
                )
                .style(Style::default().bg(COLOR_HEADER_BG)),
        );
    frame.render_widget(url_bar, chunks[2]);

    let status_widget = if app.is_loading {
        Paragraph::new("Sending...")
            .style(Style::default().fg(COLOR_WARNING).bg(COLOR_HEADER_BG))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(COLOR_WARNING))
                    .style(Style::default().bg(COLOR_HEADER_BG)),
            )
    } else if let Some(ref resp) = app.current_response {
        let color = status_color(resp.status);
        let text = format!(
            " {} {}  {}ms",
            resp.status, resp.status_text, resp.duration_ms
        );
        Paragraph::new(text)
            .style(
                Style::default()
                    .fg(color)
                    .bg(COLOR_HEADER_BG)
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color))
                    .style(Style::default().bg(COLOR_HEADER_BG)),
            )
    } else {
        Paragraph::new(" Press F5 or Enter to send")
            .style(Style::default().fg(COLOR_DIM).bg(COLOR_HEADER_BG))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(COLOR_BORDER))
                    .style(Style::default().bg(COLOR_HEADER_BG)),
            )
    };
    frame.render_widget(status_widget, chunks[3]);
}

fn draw_main_content(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(28), Constraint::Min(20)])
        .split(area);

    draw_sidebar(frame, app, chunks[0]);
    match app.active_panel {
        ActivePanel::History => {
            // draw_history_panel(frame, app, chunks[1]);
        }
        ActivePanel::Environments => {
            // draw_environments_panel(frame, app, chunks[1]);
        }
        _ => {
            let right_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                .split(chunks[1]);

            draw_request_editor(frame, app, right_chunks[0]);
            // draw_response_viewer(frame, app, right_chunks[1]);
        }
    }
}

fn draw_sidebar(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(5)])
        .split(area);

    let is_focused = app.active_panel == ActivePanel::Collections;

    let mut items: Vec<ListItem> = Vec::new();

    for (col_idx, collection) in app.data.collections.iter().enumerate() {
        let is_selected_col = col_idx == app.selected_collection;

        let col_style = if is_selected_col && is_focused {
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD)
        };

        let icon = if is_selected_col { "▶ " } else { "  " };

        items.push(ListItem::new(Line::from(vec![
            Span::styled(icon, col_style),
            Span::styled(&collection.name, col_style),
        ])));

        if is_selected_col {
            for (req_idx, request) in collection.requests.iter().enumerate() {
                let is_selected_req = req_idx == app.selected_request;

                let req_color = method_color(&request.method);

                let req_style = if is_selected_req && is_focused {
                    Style::default().fg(Color::White).bg(Color::Rgb(50, 40, 80))
                } else {
                    Style::default().fg(COLOR_TEXT)
                };

                let method_span = Span::styled(
                    format!("  {:6}", request.method.as_str()),
                    Style::default().fg(req_color).add_modifier(Modifier::BOLD),
                );

                let name = if request.name.len() > 15 {
                    format!("{}...", &request.name[..12])
                } else {
                    request.name.clone()
                };

                let name_span = Span::styled(format!(" {}", name), req_style);

                items.push(ListItem::new(Line::from(vec![method_span, name_span])));
            }
        }
    }

    // OUTSIDE LOOP
    if items.is_empty() {
        items.push(ListItem::new(Line::from(vec![Span::styled(
            "  No collections yet",
            Style::default().fg(COLOR_DIM),
        )])));

        items.push(ListItem::new(Line::from(vec![Span::styled(
            "  Press 'c' to create",
            Style::default().fg(COLOR_DIM),
        )])));
    }

    let sidebar_block = Block::default()
        .title("Collections ")
        .title_style(Style::default().fg(if is_focused { COLOR_ACTIVE } else { COLOR_TEXT }))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if is_focused {
            COLOR_ACTIVE
        } else {
            COLOR_BORDER
        }))
        .style(Style::default().bg(COLOR_PANEL));

    let list = List::new(items)
        .block(sidebar_block)
        .highlight_style(Style::default().bg(Color::Rgb(40, 35, 70)));

    frame.render_widget(list, chunks[0]);
}

fn draw_request_editor(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.active_panel == ActivePanel::RequestEditor;

    let tab_titles = vec!["Params", "Headers", "Body", "Auth", "Script"];
    let selected_tab = match app.request_tab {
        RequestTab::Params => 0,
        RequestTab::Headers => 1,
        RequestTab::Body => 2,
        RequestTab::Auth => 3,
        RequestTab::Script => 4,
    };

    let outer_block = Block::default()
        .title(format!(
            "  {} - {} ",
            app.current_request.method.as_str(),
            app.current_request.name
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if is_focused {
            COLOR_ACTIVE
        } else {
            COLOR_BORDER
        }))
        .style(Style::default().bg(COLOR_PANEL));

    let inner = outer_block.inner(area);
    frame.render_widget(outer_block, area);

    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(3)])
        .split(inner);

    let tabs = Tabs::new(tab_titles)
        .select(selected_tab)
        .style(Style::default().fg(COLOR_DIM))
        .highlight_style(
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::styled("|", Style::default().fg(COLOR_BORDER)));
    frame.render_widget(tabs, inner_chunks[0]);

    match app.request_tab {
        RequestTab::Params => draw_params_tab(frame, app, inner_chunks[1]),
        RequestTab::Headers => draw_headers_tab(frame, app, inner_chunks[1]),
        RequestTab::Body => draw_body_tab(frame, app, inner_chunks[1]),
        RequestTab::Auth => draw_auth_tab(frame, app, inner_chunks[1]),
        RequestTab::Script => draw_script_tab(frame, app, inner_chunks[1]),
    }
}

fn draw_params_tab(frame: &mut Frame, app: &App, area: Rect) {
    let mut lines = vec![Line::from(vec![
        Span::styled(
            " KEY                 ",
            Style::default().fg(COLOR_DIM).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " VALUE               ",
            Style::default().fg(COLOR_DIM).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " ON",
            Style::default().fg(COLOR_DIM).add_modifier(Modifier::BOLD),
        ),
    ])];

    for (idx, param) in app.current_request.params.iter().enumerate() {
        let is_selected =
            idx == app.selected_param && app.active_panel == ActivePanel::RequestEditor;

        let style = if is_selected {
            Style::default().fg(Color::White).bg(Color::Rgb(50, 40, 80))
        } else {
            Style::default().fg(COLOR_TEXT)
        };

        let key_display = if param.key.is_empty() {
            "<key>"
        } else {
            &param.key
        };
        let val_display = if param.value.is_empty() {
            "<value>"
        } else {
            &param.value
        };
        let enabled = if param.enabled { "✓" } else { "○" };

        lines.push(Line::from(vec![
            Span::styled(
                format!(" {:<20}", &key_display[..key_display.len().min(20)]),
                style,
            ),
            Span::styled(
                format!(" {:<20}", &val_display[..val_display.len().min(20)]),
                style,
            ),
            Span::styled(
                format!(" {}", enabled),
                Style::default().fg(if param.enabled {
                    COLOR_SUCCESS
                } else {
                    COLOR_DIM
                }),
            ),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        " [A] Add  [D] Delete  [Enter] Edit  [Space] Toggle",
        Style::default().fg(COLOR_DIM),
    )]));

    let para = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(para, area);
}

fn draw_headers_tab(frame: &mut Frame, app: &App, area: Rect) {
    let mut lines = vec![Line::from(vec![
        Span::styled(
            " KEY                 ",
            Style::default().fg(COLOR_DIM).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " VALUE               ",
            Style::default().fg(COLOR_DIM).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " ON",
            Style::default().fg(COLOR_DIM).add_modifier(Modifier::BOLD),
        ),
    ])];

    for (idx, header) in app.current_request.headers.iter().enumerate() {
        let is_selected =
            idx == app.selected_header && app.active_panel == ActivePanel::RequestEditor;

        let style = if is_selected {
            Style::default().fg(Color::White).bg(Color::Rgb(50, 40, 80))
        } else {
            Style::default().fg(COLOR_TEXT)
        };

        let key_display = if header.key.is_empty() {
            "<key>"
        } else {
            &header.key
        };
        let val_display = if header.value.is_empty() {
            "<value>"
        } else {
            &header.value
        };
        let enabled = if header.enabled { "✓" } else { "○" };

        lines.push(Line::from(vec![
            Span::styled(
                format!(" {:<20}", &key_display[..key_display.len().min(20)]),
                style,
            ),
            Span::styled(
                format!(" {:<20}", &val_display[..val_display.len().min(20)]),
                style,
            ),
            Span::styled(
                format!(" {}", enabled),
                Style::default().fg(if header.enabled {
                    COLOR_SUCCESS
                } else {
                    COLOR_DIM
                }),
            ),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        " [A] Add  [D] Delete  [Enter] Edit  [Space] Toggle",
        Style::default().fg(COLOR_DIM),
    )]));

    let para = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(para, area);
}

fn draw_body_tab(frame: &mut Frame, app: &App, area: Rect) {}

fn draw_auth_tab(frame: &mut Frame, app: &App, area: Rect) {}

fn draw_script_tab(frame: &mut Frame, app: &App, area: Rect) {}
