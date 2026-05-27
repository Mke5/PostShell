use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Tabs, Wrap},
};

use crate::{
    app::{ActivePanel, App, InputMode, RequestTab, ResponseTab},
    models::{AuthType, BodyType, HttpMethod},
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
    draw_status_bar(frame, app, main_chunks[2]);

    if let Some(ref notification) = app.notification {
        draw_notification(frame, notification, size);
    }

    match app.input_mode {
        InputMode::NewCollection
        | InputMode::NewRequest
        | InputMode::NewEnvironment
        | InputMode::ImportPath => {
            draw_input_popup(frame, app, size);
        }
        _ => {}
    }

    if app.active_panel == ActivePanel::Help {
        draw_help_popup(frame, size);
    }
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
            draw_history_panel(frame, app, chunks[1]);
        }
        ActivePanel::Environments => {
            draw_environments_panel(frame, app, chunks[1]);
        }
        _ => {
            let right_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                .split(chunks[1]);

            draw_request_editor(frame, app, right_chunks[0]);
            draw_response_viewer(frame, app, right_chunks[1]);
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

fn draw_body_tab(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(3)])
        .split(area);

    let body_types = ["None", "JSON", "Form Data", "Raw Text"];
    let current_type = app.current_request.body_type.index();

    let type_spans: Vec<Span> = body_types
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if i == current_type {
                Span::styled(
                    format!(" [{}] ", t),
                    Style::default()
                        .fg(COLOR_ACTIVE)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(format!(" {} ", t), Style::default().fg(COLOR_DIM))
            }
        })
        .collect();

    let mut all_spans = vec![Span::styled(" Type: ", Style::default().fg(COLOR_DIM))];
    all_spans.extend(type_spans);
    all_spans.push(Span::styled(" [Tab] cycle", Style::default().fg(COLOR_DIM)));

    frame.render_widget(Paragraph::new(Line::from(all_spans)), chunks[0]);

    if app.current_request.body_type == BodyType::None {
        let para = Paragraph::new("No body (select a type with Tab)")
            .style(Style::default().fg(COLOR_DIM));
        frame.render_widget(para, chunks[1]);
    } else {
        let placeholder = match app.current_request.body_type {
            BodyType::Json => "{\n  \"key\": \"value\"\n}",
            BodyType::FormData => "key=value\nother_key=other_value",
            BodyType::Raw => "Enter raw text here...",
            BodyType::None => "",
        };

        let body_text = if app.current_request.body.is_empty() {
            placeholder.to_string()
        } else {
            app.current_request.body.clone()
        };

        let style = if app.current_request.body.is_empty() {
            Style::default().fg(COLOR_DIM)
        } else if app.input_mode == InputMode::EditingBody {
            Style::default().fg(Color::White).bg(Color::Rgb(25, 25, 45))
        } else {
            Style::default().fg(COLOR_TEXT)
        };

        let body_block = Block::default()
            .title(format!(
                " {} Body [Enter to edit] ",
                app.current_request.body_type.as_str()
            ))
            .title_style(Style::default().fg(COLOR_DIM))
            .borders(Borders::ALL)
            .border_style(
                Style::default().fg(if app.input_mode == InputMode::EditingBody {
                    COLOR_ACTIVE
                } else {
                    COLOR_BORDER
                }),
            )
            .style(Style::default().bg(COLOR_PANEL));

        let body = Paragraph::new(body_text)
            .style(style)
            .block(body_block)
            .wrap(Wrap { trim: false });

        frame.render_widget(body, chunks[1]);
    }
}

fn draw_auth_tab(frame: &mut Frame, app: &App, area: Rect) {
    let auth = &app.current_request.auth;
    let mut lines = vec![];

    // Auth type selector
    let auth_types = ["None", "API Key", "Bearer Token", "Basic Auth"];
    let current_type = auth.auth_type.index();

    let type_line: Vec<Span> =
        std::iter::once(Span::styled(" Auth Type: ", Style::default().fg(COLOR_DIM)))
            .chain(auth_types.iter().enumerate().map(|(i, t)| {
                if i == current_type {
                    Span::styled(
                        format!("[{}] ", t),
                        Style::default()
                            .fg(COLOR_ACTIVE)
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    Span::styled(format!("{} ", t), Style::default().fg(COLOR_DIM))
                }
            }))
            .chain(std::iter::once(Span::styled(
                "  [T] cycle",
                Style::default().fg(COLOR_DIM),
            )))
            .collect();

    lines.push(Line::from(type_line));
    lines.push(Line::from(""));

    match auth.auth_type {
        AuthType::None => {
            lines.push(Line::from(vec![Span::styled(
                "  No authentication",
                Style::default().fg(COLOR_DIM),
            )]));
        }
        AuthType::ApiKey => {
            lines.push(Line::from(vec![
                Span::styled("  Header Name:  ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    if auth.api_key_name.is_empty() {
                        "X-API-Key".to_string()
                    } else {
                        auth.api_key_name.clone()
                    },
                    Style::default().fg(if auth.api_key_name.is_empty() {
                        COLOR_DIM
                    } else {
                        COLOR_TEXT
                    }),
                ),
            ]));
            lines.push(Line::from(vec![
                Span::styled("  Key Value:    ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    if auth.api_key_value.is_empty() {
                        "<api key here>".to_string()
                    } else {
                        "••••••••".to_string()
                    },
                    Style::default().fg(if auth.api_key_value.is_empty() {
                        COLOR_DIM
                    } else {
                        COLOR_SUCCESS
                    }),
                ),
            ]));
        }
        AuthType::BearerToken => {
            lines.push(Line::from(vec![
                Span::styled("  Token:        ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    if auth.bearer_token.is_empty() {
                        "<token here>".to_string()
                    } else {
                        "••••••••".to_string()
                    },
                    Style::default().fg(if auth.bearer_token.is_empty() {
                        COLOR_DIM
                    } else {
                        COLOR_SUCCESS
                    }),
                ),
            ]));
            lines.push(Line::from(vec![Span::styled(
                "  → Sends: Authorization: Bearer <token>",
                Style::default().fg(COLOR_DIM),
            )]));
        }
        AuthType::BasicAuth => {
            lines.push(Line::from(vec![
                Span::styled("  Username:     ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    if auth.username.is_empty() {
                        "<username>".to_string()
                    } else {
                        auth.username.clone()
                    },
                    Style::default().fg(if auth.username.is_empty() {
                        COLOR_DIM
                    } else {
                        COLOR_TEXT
                    }),
                ),
            ]));
            lines.push(Line::from(vec![
                Span::styled("  Password:     ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    if auth.password.is_empty() {
                        "<password>".to_string()
                    } else {
                        "••••••••".to_string()
                    },
                    Style::default().fg(if auth.password.is_empty() {
                        COLOR_DIM
                    } else {
                        COLOR_SUCCESS
                    }),
                ),
            ]));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "  [1] Edit field 1  [2] Edit field 2  [T] Change type",
        Style::default().fg(COLOR_DIM),
    )]));

    let para = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(para, area);
}

fn draw_script_tab(frame: &mut Frame, app: &App, area: Rect) {
    let script = &app.current_request.pre_request_script;

    let mut lines = vec![
        Line::from(vec![
            Span::styled(" Script: ", Style::default().fg(COLOR_DIM)),
            Span::styled(
                if script.enabled {
                    "[Enabled ✓]"
                } else {
                    "[Disabled ○]"
                },
                Style::default().fg(if script.enabled {
                    COLOR_SUCCESS
                } else {
                    COLOR_DIM
                }),
            ),
            Span::styled(
                "  [Space] toggle  [Enter] edit",
                Style::default().fg(COLOR_DIM),
            ),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            " Supported commands:",
            Style::default().fg(COLOR_DIM),
        )]),
        Line::from(vec![Span::styled(
            "   set_var NAME VALUE  → Set environment variable",
            Style::default().fg(COLOR_DIM),
        )]),
        Line::from(vec![Span::styled(
            "   # Comment line     → Ignored",
            Style::default().fg(COLOR_DIM),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            " Script Content:",
            Style::default().fg(COLOR_TEXT),
        )]),
    ];

    let content = if script.script.is_empty() {
        "# Write your script here\n# Example:\n# set_var TOKEN my-secret-token".to_string()
    } else {
        script.script.clone()
    };

    for line in content.lines().take(8) {
        lines.push(Line::from(vec![Span::styled(
            format!("   {}", line),
            Style::default().fg(if line.starts_with('#') {
                COLOR_DIM
            } else {
                Color::Rgb(150, 200, 255)
            }),
        )]));
    }

    let para = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(para, area);
}

// Bottom panel showing API response
fn draw_response_viewer(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.active_panel == ActivePanel::Response;

    let title = if let Some(ref resp) = app.current_response {
        let color_char = match resp.status {
            200..=299 => "🟢",
            300..=399 => "🟡",
            _ => "🔴",
        };
        format!(
            " {} Response: {} {} ",
            color_char, resp.status, resp.status_text
        )
    } else {
        " Response ".to_string()
    };

    let outer_block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if is_focused {
            COLOR_ACTIVE
        } else {
            COLOR_BORDER
        }))
        .style(Style::default().bg(COLOR_PANEL));

    let inner = outer_block.inner(area);
    frame.render_widget(outer_block, area);

    let resp_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(2)])
        .split(inner);

    let resp_tabs = Tabs::new(vec!["Body", "Headers", "Info"])
        .select(match app.response_tab {
            ResponseTab::Body => 0,
            ResponseTab::Headers => 1,
            ResponseTab::Info => 2,
        })
        .style(Style::default().fg(COLOR_DIM))
        .highlight_style(
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::styled("|", Style::default().fg(COLOR_BORDER)));
    frame.render_widget(resp_tabs, resp_chunks[0]);

    if let Some(ref response) = app.current_response {
        match app.response_tab {
            ResponseTab::Body => {
                let body_text = if response.body.is_empty() {
                    "(empty response body)".to_string()
                } else {
                    response.body.clone()
                };

                let body_para = Paragraph::new(body_text)
                    .style(Style::default().fg(COLOR_TEXT))
                    .scroll((app.response_scroll, 0))
                    .wrap(Wrap { trim: false });

                frame.render_widget(body_para, resp_chunks[1]);
            }
            ResponseTab::Headers => {
                let header_lines: Vec<Line> = response
                    .headers
                    .iter()
                    .map(|(k, v)| {
                        Line::from(vec![
                            Span::styled(format!("{}: ", k), Style::default().fg(COLOR_ACTIVE)),
                            Span::styled(v, Style::default().fg(COLOR_TEXT)),
                        ])
                    })
                    .collect();

                let header_para = Paragraph::new(header_lines)
                    .scroll((app.response_scroll, 0))
                    .wrap(Wrap { trim: false });

                frame.render_widget(header_para, resp_chunks[1]);
            }
            ResponseTab::Info => {
                let info_lines = vec![
                    Line::from(vec![
                        Span::styled("Status Code:  ", Style::default().fg(COLOR_DIM)),
                        Span::styled(
                            format!("{} {}", response.status, response.status_text),
                            Style::default()
                                .fg(status_color(response.status))
                                .add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("Duration:     ", Style::default().fg(COLOR_DIM)),
                        Span::styled(
                            format!("{} ms", response.duration_ms),
                            Style::default().fg(COLOR_TEXT),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("Size:         ", Style::default().fg(COLOR_DIM)),
                        Span::styled(
                            format!("{} bytes", response.size_bytes),
                            Style::default().fg(COLOR_TEXT),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("Timestamp:    ", Style::default().fg(COLOR_DIM)),
                        Span::styled(
                            response
                                .timestamp
                                .format("%Y-%m-%d %H:%M:%S UTC")
                                .to_string(),
                            Style::default().fg(COLOR_TEXT),
                        ),
                    ]),
                    Line::from(""),
                    Line::from(vec![
                        Span::styled("Headers Count:", Style::default().fg(COLOR_DIM)),
                        Span::styled(
                            format!(" {}", response.headers.len()),
                            Style::default().fg(COLOR_TEXT),
                        ),
                    ]),
                ];

                let info_para = Paragraph::new(info_lines).wrap(Wrap { trim: false });
                frame.render_widget(info_para, resp_chunks[1]);
            }
        }
    } else {
        let empty_text = if app.is_loading {
            "⏳ Sending request..."
        } else {
            "No response yet. Press Enter to send the current request."
        };
        let para = Paragraph::new(empty_text)
            .style(Style::default().fg(COLOR_DIM))
            .alignment(Alignment::Center);
        frame.render_widget(para, resp_chunks[1]);
    }
}

// request history
fn draw_history_panel(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    let items: Vec<ListItem> = app
        .data
        .history
        .iter()
        .enumerate()
        .map(|(idx, entry)| {
            let is_selected = idx == app.selected_history;
            let style = if is_selected {
                Style::default().fg(Color::White).bg(Color::Rgb(50, 40, 80))
            } else {
                Style::default().fg(COLOR_TEXT)
            };

            let status_str = if let Some(ref resp) = entry.response {
                format!("{}", resp.status)
            } else {
                "ERR".to_string()
            };

            let status_color_val = if let Some(ref resp) = entry.response {
                status_color(resp.status)
            } else {
                COLOR_ERROR
            };

            let method_col = method_color(&entry.request.method);
            let time_str = entry.timestamp.format("%H:%M:%S").to_string();

            let url_short = if entry.request.url.len() > 20 {
                format!("{}...", &entry.request.url[..17])
            } else {
                entry.request.url.clone()
            };

            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {:5}", entry.request.method.as_str()),
                    Style::default().fg(method_col).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(" {:3}", status_str),
                    Style::default()
                        .fg(status_color_val)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!(" {} ", time_str), Style::default().fg(COLOR_DIM)),
                Span::styled(url_short, style),
            ]))
        })
        .collect();

    let list_block = Block::default()
        .title(" 🕐 History (↑↓ navigate, Enter load, X clear) ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_ACTIVE))
        .style(Style::default().bg(COLOR_PANEL));

    let mut list_state = ListState::default();
    if !app.data.history.is_empty() {
        list_state.select(Some(app.selected_history));
    }

    frame.render_stateful_widget(
        List::new(items).block(list_block),
        chunks[0],
        &mut list_state,
    );

    if let Some(entry) = app.data.history.get(app.selected_history) {
        let mut detail_lines = vec![
            Line::from(vec![
                Span::styled(" Method: ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    entry.request.method.as_str(),
                    Style::default()
                        .fg(method_color(&entry.request.method))
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(" URL:    ", Style::default().fg(COLOR_DIM)),
                Span::styled(&entry.request.url, Style::default().fg(COLOR_TEXT)),
            ]),
            Line::from(vec![
                Span::styled(" Time:   ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    entry.timestamp.format("%Y-%m-%d %H:%M:%S").to_string(),
                    Style::default().fg(COLOR_TEXT),
                ),
            ]),
        ];

        if let Some(ref resp) = entry.response {
            detail_lines.push(Line::from(vec![
                Span::styled(" Status: ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    format!(
                        "{} {} ({}ms)",
                        resp.status, resp.status_text, resp.duration_ms
                    ),
                    Style::default()
                        .fg(status_color(resp.status))
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
            detail_lines.push(Line::from(""));
            detail_lines.push(Line::from(vec![Span::styled(
                " Response Preview:",
                Style::default().fg(COLOR_DIM),
            )]));
            // Show first few lines of response body
            for line in resp.body.lines().take(10) {
                detail_lines.push(Line::from(vec![Span::styled(
                    format!("  {}", line),
                    Style::default().fg(COLOR_TEXT),
                )]));
            }
        } else if let Some(ref err) = entry.error {
            detail_lines.push(Line::from(vec![
                Span::styled(" Error: ", Style::default().fg(COLOR_DIM)),
                Span::styled(err, Style::default().fg(COLOR_ERROR)),
            ]));
        }

        let detail = Paragraph::new(detail_lines)
            .block(
                Block::default()
                    .title(" Entry Detail ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(COLOR_BORDER))
                    .style(Style::default().bg(COLOR_PANEL)),
            )
            .wrap(Wrap { trim: false });

        frame.render_widget(detail, chunks[1]);
    }
}

// Show and edit environments
fn draw_environments_panel(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(25), Constraint::Min(20)])
        .split(area);

    let env_items: Vec<ListItem> = app
        .data
        .environments
        .iter()
        .enumerate()
        .map(|(idx, env)| {
            let is_selected = idx == app.selected_env;
            let is_active = app.data.active_environment_id.as_deref() == Some(&env.id);

            let style = if is_selected {
                Style::default().fg(Color::White).bg(Color::Rgb(50, 40, 80))
            } else {
                Style::default().fg(COLOR_TEXT)
            };

            let active_marker = if is_active { " ●" } else { "  " };

            ListItem::new(Line::from(vec![
                Span::styled(active_marker, Style::default().fg(COLOR_SUCCESS)),
                Span::styled(format!(" {}", env.name), style),
            ]))
        })
        .collect();

    let env_list = List::new(env_items).block(
        Block::default()
            .title(" 🌍 Environments ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(COLOR_ACTIVE))
            .style(Style::default().bg(COLOR_PANEL)),
    );

    frame.render_widget(env_list, chunks[0]);

    if let Some(env) = app.data.environments.get(app.selected_env) {
        let is_active = app.data.active_environment_id.as_deref() == Some(&env.id);

        let mut var_lines = vec![
            Line::from(vec![
                Span::styled(
                    format!(" Environment: {}", env.name),
                    Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
                ),
                if is_active {
                    Span::styled(
                        " [ACTIVE]",
                        Style::default()
                            .fg(COLOR_SUCCESS)
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    Span::styled(
                        " [inactive - press Enter to activate]",
                        Style::default().fg(COLOR_DIM),
                    )
                },
            ]),
            Line::from(""),
            Line::from(vec![Span::styled(
                " VARIABLE NAME          VALUE",
                Style::default().fg(COLOR_DIM).add_modifier(Modifier::BOLD),
            )]),
        ];

        let vars = app.get_env_vars_sorted();
        for (idx, (key, value)) in vars.iter().enumerate() {
            let is_sel = idx == app.selected_env_var;
            let style = if is_sel {
                Style::default().fg(Color::White).bg(Color::Rgb(50, 40, 80))
            } else {
                Style::default().fg(COLOR_TEXT)
            };

            var_lines.push(Line::from(vec![
                Span::styled(
                    format!(" {{{{{}}}}} ", &key[..key.len().min(20)]),
                    Style::default().fg(Color::Rgb(255, 200, 100)),
                ),
                Span::styled(format!("= {}", &value[..value.len().min(30)]), style),
            ]));
        }

        var_lines.push(Line::from(""));
        var_lines.push(Line::from(vec![Span::styled(
            " [A] Add var  [D] Delete var  [Enter] Activate  [N] New env",
            Style::default().fg(COLOR_DIM),
        )]));

        let var_widget = Paragraph::new(var_lines)
            .block(
                Block::default()
                    .title(format!(" Variables - Use {{{{VAR_NAME}}}} in requests "))
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(COLOR_BORDER))
                    .style(Style::default().bg(COLOR_PANEL)),
            )
            .wrap(Wrap { trim: false });

        frame.render_widget(var_widget, chunks[1]);
    } else {
        let empty = Paragraph::new("No environments yet.\nPress [N] to create one.")
            .style(Style::default().fg(COLOR_DIM))
            .block(
                Block::default()
                    .title(" Variables ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(COLOR_BORDER))
                    .style(Style::default().bg(COLOR_PANEL)),
            );
        frame.render_widget(empty, chunks[1]);
    }
}

// Bottom bar with keyboard shortcuts
fn draw_status_bar(frame: &mut Frame, app: &App, area: Rect) {
    let shortcuts = match app.active_panel {
        ActivePanel::Collections => {
            " [↑↓] Navigate  [Enter] Open  [c] New Collection  [r] New Request  [Del] Delete  [i] Import  [x] Export  [Tab] Switch Panel  [q] Quit"
        }
        ActivePanel::RequestEditor => {
            " [Enter] Send  [u] Edit URL  [m] Cycle Method  [Tab] Next Tab  [F5] Send  [s] Save  [Esc] Back  [q] Quit"
        }
        ActivePanel::Response => " [↑↓] Scroll  [Tab] Next Tab  [Esc] Back to Editor  [q] Quit",
        ActivePanel::History => {
            " [↑↓] Navigate  [Enter] Load Request  [x] Clear History  [Esc] Back  [q] Quit"
        }
        ActivePanel::Environments => {
            " [↑↓] Navigate  [Enter] Activate  [n] New Env  [a] Add Var  [d] Delete Var  [Esc] Back"
        }
        ActivePanel::Help => " [Esc] Close Help",
    };

    let env_name = app
        .get_active_environment()
        .map(|e| format!(" 🌍 {} |", e.name))
        .unwrap_or_else(|| " 🌍 No Env |".to_string());

    let status_line = Line::from(vec![
        Span::styled(&env_name, Style::default().fg(Color::Rgb(100, 200, 255))),
        Span::styled(shortcuts, Style::default().fg(COLOR_DIM)),
    ]);

    let status = Paragraph::new(status_line).style(Style::default().bg(COLOR_HEADER_BG));

    frame.render_widget(status, area);
}

fn draw_notification(frame: &mut Frame, notification: &crate::app::Notification, area: Rect) {
    let color = if notification.is_error {
        COLOR_ERROR
    } else {
        COLOR_SUCCESS
    };
    let icon = if notification.is_error {
        "✗ "
    } else {
        "✓ "
    };

    let msg = format!("{}{}", icon, notification.message);
    let width = (msg.len() as u16 + 4).min(area.width - 4);
    let x = area.x + (area.width - width) / 2;
    let y = area.y + 1;

    let notif_area = Rect {
        x,
        y,
        width,
        height: 3,
    };

    frame.render_widget(Clear, notif_area);

    let notif = Paragraph::new(format!(" {} ", msg))
        .style(Style::default().fg(Color::Black).bg(color))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(color))
                .style(Style::default().bg(color)),
        )
        .alignment(Alignment::Center);

    frame.render_widget(notif, notif_area);
}

fn draw_input_popup(frame: &mut Frame, app: &App, area: Rect) {
    let title = match app.input_mode {
        InputMode::NewCollection => " New Collection Name ",
        InputMode::NewRequest => " New Request Name ",
        InputMode::NewEnvironment => " New Environment Name ",
        InputMode::ImportPath => " Import File Path ",
        _ => " Input ",
    };

    let popup_area = centered_rect(50, 7, area);
    frame.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(title)
        .title_style(
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_ACTIVE))
        .style(Style::default().bg(Color::Rgb(25, 25, 45)));

    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    let cursor_char = if (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        / 500)
        % 2
        == 0
    {
        "│"
    } else {
        " "
    };

    let input_text = format!(" {}{}  ", app.input_buffer, cursor_char);

    let input_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let input_widget = Paragraph::new(input_text)
        .style(Style::default().fg(Color::White).bg(Color::Rgb(40, 40, 70)));
    frame.render_widget(input_widget, input_chunks[1]);

    let hint =
        Paragraph::new(" [Enter] Confirm  [Esc] Cancel").style(Style::default().fg(COLOR_DIM));
    frame.render_widget(hint, input_chunks[2]);
}

// returns a rectangle in the center of the parent
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

// help screen with all keyboard shortcuts
fn draw_help_popup(frame: &mut Frame, area: Rect) {
    let popup_area = centered_rect(70, 80, area);
    frame.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(" ❓ API Client Help - Keyboard Shortcuts ")
        .title_style(
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_ACTIVE))
        .style(Style::default().bg(Color::Rgb(20, 20, 38)));

    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    let help_text = vec![
        Line::from(vec![Span::styled(
            "  GLOBAL",
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "    q / Ctrl+C    Quit the application",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    Tab           Switch between panels",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    ?             Show/hide this help",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    Esc           Go back / cancel",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  COLLECTIONS PANEL",
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "    ↑ ↓           Navigate collections and requests",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    Enter         Open/load selected request",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    c             Create new collection",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    r             Create new request",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    Del           Delete selected item",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    i             Import collection from file",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    x             Export current collection",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  REQUEST EDITOR",
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "    Enter / F5    Send the request",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    u             Edit the URL",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    m             Cycle HTTP method (GET→POST→PUT...)",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    M             Cycle method backwards",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    s             Save request to collection",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    Tab           Switch between Params/Headers/Body/Auth/Script tabs",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    a             Add row (params/headers tab)",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    d             Delete selected row",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    Space         Toggle enabled/disabled",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    t             Cycle body type (body tab)",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    T             Cycle auth type (auth tab)",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  NAVIGATION",
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "    h / H         Open History panel",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    e / E         Open Environments panel",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  ENVIRONMENTS ({{VAR_NAME}} in requests)",
            Style::default()
                .fg(COLOR_ACTIVE)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "    n             New environment",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    Enter         Activate selected environment",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    a             Add variable",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(vec![Span::styled(
            "    d             Delete variable",
            Style::default().fg(COLOR_TEXT),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  Press Esc to close this help screen",
            Style::default().fg(COLOR_DIM),
        )]),
    ];

    let help_para = Paragraph::new(help_text).wrap(Wrap { trim: false });

    frame.render_widget(help_para, inner);
}
