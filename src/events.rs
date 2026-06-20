use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{ActivePanel, App, InputMode, RequestTab, ResponseTab};
use crate::models::AuthType;

// called everytime a key is pressed, dispatches to the appropriate handler based on input mode
pub fn handle_key(app: &mut App, key: KeyEvent) -> Result<()> {
    match app.input_mode {
        InputMode::Normal => {} // Fall through to main handler
        _ => {
            return handle_input_mode(app, key);
        }
    }

    if app.is_loading && key.code == KeyCode::Esc {
        app.cancel_request();
        return Ok(());
    }

    match key.code {
        KeyCode::Char('q') | KeyCode::Char('Q') => {
            if key.modifiers.contains(KeyModifiers::CONTROL) || key.code == KeyCode::Char('q') {
                app.should_quit = true;
                return Ok(());
            }
        }
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.should_quit = true;
            return Ok(());
        }
        KeyCode::Char('?') => {
            if app.active_panel == ActivePanel::Help {
                app.active_panel = ActivePanel::Collections;
            } else {
                app.active_panel = ActivePanel::Help;
            }
            return Ok(());
        }
        KeyCode::Char('h') | KeyCode::Char('H') => {
            if app.active_panel != ActivePanel::History {
                app.active_panel = ActivePanel::History;
            }
            return Ok(());
        }
        KeyCode::Char('e') | KeyCode::Char('E') => {
            if app.active_panel != ActivePanel::Environments {
                app.active_panel = ActivePanel::Environments;
            }
            return Ok(());
        }
        _ => {}
    }

    match app.active_panel {
        ActivePanel::Collections => handle_collections_keys(app, key),
        ActivePanel::RequestEditor => handle_request_editor_keys(app, key),
        ActivePanel::Response => handle_response_keys(app, key),
        ActivePanel::History => handle_history_keys(app, key),
        ActivePanel::Environments => handle_environments_keys(app, key),
        ActivePanel::Help => handle_help_keys(app, key),
    }
}

fn handle_help_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc | KeyCode::Char('?') => {
            app.active_panel = ActivePanel::Collections;
        }

        KeyCode::Up => {
            if app.help_scroll > 0 {
                app.help_scroll -= 1;
            }
        }

        KeyCode::Down => {
            app.help_scroll += 1;
        }

        KeyCode::PageUp => {
            app.help_scroll = app.help_scroll.saturating_sub(10);
        }

        KeyCode::PageDown => {
            app.help_scroll += 10;
        }

        _ => {}
    }

    Ok(())
}

fn handle_input_mode(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Char(c) => {
            app.input_buffer.push(c);
        }
        KeyCode::Backspace => {
            app.input_buffer.pop();
        }
        KeyCode::Enter => {
            let input = app.input_buffer.trim().to_string();
            let mode = app.input_mode.clone();

            app.input_mode = InputMode::Normal;
            app.input_buffer.clear();

            match mode {
                InputMode::NewCollection => {
                    app.create_collection(&input);
                }
                InputMode::NewRequest => {
                    app.create_request(&input);
                }
                InputMode::NewEnvironment => {
                    app.create_environment(&input);
                }
                InputMode::ImportPath => {
                    if !input.is_empty() {
                        match app.import_collection(&input) {
                            Ok(_) => {}
                            Err(e) => app.set_status(&format!("Import failed: {}", e)),
                        }
                    }
                }
                InputMode::EditingUrl => {
                    app.current_request.url = input;
                }
                InputMode::EditingBody => {
                    // For body, we append (multi-line)
                    // The text is already in the buffer
                    app.current_request.body = input;
                }
                InputMode::EditingEnvVar => {
                    let parts: Vec<&str> = input.splitn(2, '=').collect();
                    if parts.len() == 2 {
                        app.add_env_variable(parts[0].trim(), parts[1].trim());
                    } else if !input.is_empty() {
                        app.add_env_variable(&input, "");
                    }
                }
                InputMode::EditingHeader => {
                    // "KEY=VALUE" format
                    let parts: Vec<&str> = input.splitn(2, '=').collect();
                    let idx = app.selected_header;
                    if idx < app.current_request.headers.len() {
                        if parts.len() == 2 {
                            app.current_request.headers[idx].key = parts[0].trim().to_string();
                            app.current_request.headers[idx].value = parts[1].trim().to_string();
                        } else {
                            app.current_request.headers[idx].key = input;
                        }
                    }
                }
                InputMode::EditingParam => {
                    let parts: Vec<&str> = input.splitn(2, '=').collect();
                    let idx = app.selected_param;
                    if idx < app.current_request.params.len() {
                        if parts.len() == 2 {
                            app.current_request.params[idx].key = parts[0].trim().to_string();
                            app.current_request.params[idx].value = parts[1].trim().to_string();
                        } else {
                            app.current_request.params[idx].key = input;
                        }
                    }
                }
                InputMode::EditingScript => {
                    app.current_request.pre_request_script.script = input;
                }
                InputMode::EditingAuthField => {
                    apply_auth_field(app, &input);
                }
                InputMode::EditingRequestName => {
                    app.current_request.name = input;
                }
                _ => {}
            }
        }
        KeyCode::Esc => {
            app.input_mode = InputMode::Normal;
            app.input_buffer.clear();
        }
        _ => {}
    }
    Ok(())
}

// Apply entered text to the right auth field
fn apply_auth_field(app: &mut App, value: &str) {
    match app.current_request.auth.auth_type {
        AuthType::ApiKey => {
            if app.selected_auth_field == 0 {
                app.current_request.auth.api_key_name = value.to_string();
            } else {
                app.current_request.auth.api_key_value = value.to_string();
            }
        }
        AuthType::BearerToken => {
            app.current_request.auth.bearer_token = value.to_string();
        }
        AuthType::BasicAuth => {
            if app.selected_auth_field == 0 {
                app.current_request.auth.username = value.to_string();
            } else {
                app.current_request.auth.password = value.to_string();
            }
        }
        AuthType::None => {}
    }
}

// key handler for sidebar panel
fn handle_collections_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        // navigation
        KeyCode::Up => app.request_prev(),
        KeyCode::Down => app.request_next(),
        KeyCode::Left => app.collection_prev(),
        KeyCode::Right => app.collection_next(),

        // Open the selected request
        KeyCode::Enter => {
            app.load_selected_request();
        }

        // Create new collection
        KeyCode::Char('c') => {
            app.input_mode = InputMode::NewCollection;
            app.input_buffer.clear();
        }

        // Create new request
        KeyCode::Char('r') => {
            app.input_mode = InputMode::NewRequest;
            app.input_buffer.clear();
        }

        // Delete
        KeyCode::Delete | KeyCode::Backspace => {
            app.delete_selected_request();
        }

        // Delete collection
        KeyCode::Char('D') => {
            app.delete_selected_collection();
        }

        // Import collection
        KeyCode::Char('i') | KeyCode::Char('I') => {
            app.input_mode = InputMode::ImportPath;
            app.input_buffer.clear();
        }

        // Duplicate request
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            app.duplicate_request();
        }

        // Export collection
        KeyCode::Char('x') | KeyCode::Char('X') => match app.export_collection() {
            Ok(path) => app.set_status(&format!("Exported to: {}", path)),
            Err(e) => app.set_status(&format!("Export failed: {}", e)),
        },

        // Switch to request editor
        KeyCode::Tab => {
            app.active_panel = ActivePanel::RequestEditor;
        }

        _ => {}
    }

    Ok(())
}

// Keys for the request editor
fn handle_request_editor_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        // SEND the request (Enter or F5)
        KeyCode::Enter | KeyCode::F(5) => {
            // If in params/headers tab and a row is selected, edit it
            match app.request_tab {
                RequestTab::Params => {
                    if !app.current_request.params.is_empty() {
                        let idx = app.selected_param;
                        if idx < app.current_request.params.len() {
                            let current = format!(
                                "{}={}",
                                app.current_request.params[idx].key,
                                app.current_request.params[idx].value
                            );
                            app.input_mode = InputMode::EditingParam;
                            app.input_buffer = current;
                            return Ok(());
                        }
                    }
                    app.send_current_request();
                }
                RequestTab::Headers => {
                    if !app.current_request.headers.is_empty() {
                        let idx = app.selected_header;
                        if idx < app.current_request.headers.len() {
                            let current = format!(
                                "{}={}",
                                app.current_request.headers[idx].key,
                                app.current_request.headers[idx].value
                            );
                            app.input_mode = InputMode::EditingHeader;
                            app.input_buffer = current;
                            return Ok(());
                        }
                    }
                    app.send_current_request();
                }
                RequestTab::Body => {
                    app.input_mode = InputMode::EditingBody;
                    app.input_buffer = app.current_request.body.clone();
                }
                RequestTab::Auth => {
                    // Edit first field
                    app.selected_auth_field = 0;
                    app.input_mode = InputMode::EditingAuthField;
                    let current = match app.current_request.auth.auth_type {
                        AuthType::ApiKey => app.current_request.auth.api_key_name.clone(),
                        AuthType::BearerToken => app.current_request.auth.bearer_token.clone(),
                        AuthType::BasicAuth => app.current_request.auth.username.clone(),
                        AuthType::None => String::new(),
                    };
                    app.input_buffer = current;
                }
                RequestTab::Script => {
                    app.input_mode = InputMode::EditingScript;
                    app.input_buffer = app.current_request.pre_request_script.script.clone();
                }
            }
        }
        // Edit the URL (u key)
        KeyCode::Char('u') | KeyCode::Char('U') => {
            app.input_mode = InputMode::EditingUrl;
            app.input_buffer = app.current_request.url.clone();
        }
        // Cycle HTTP method forward
        KeyCode::Char('m') => {
            app.cycle_method_forward();
        }

        // Cycle HTTP method backward
        KeyCode::Char('M') => {
            app.cycle_method_backward();
        }

        // Save the current request
        KeyCode::Char('s') | KeyCode::Char('S') => {
            app.save_current_request();
            app.set_status("Request saved!");
        }

        // Tab switches between editor tabs
        KeyCode::Tab => {
            app.request_tab = match app.request_tab {
                RequestTab::Params => RequestTab::Headers,
                RequestTab::Headers => RequestTab::Body,
                RequestTab::Body => RequestTab::Auth,
                RequestTab::Auth => RequestTab::Script,
                RequestTab::Script => RequestTab::Params,
            };
        }

        // 't' cycles body type (in body tab)
        KeyCode::Char('t') => {
            if app.request_tab == RequestTab::Body {
                app.cycle_body_type();
            }
        }

        // 'T' cycles auth type (in auth tab)
        KeyCode::Char('T') => {
            if app.request_tab == RequestTab::Auth {
                app.cycle_auth_type();
            }
        }

        // 'a' adds a row (headers/params tab)
        KeyCode::Char('a') | KeyCode::Char('A') => match app.request_tab {
            RequestTab::Headers => app.add_header(),
            RequestTab::Params => app.add_param(),
            _ => {}
        },

        // 'd' deletes selected row
        KeyCode::Delete | KeyCode::Char('d') => match app.request_tab {
            RequestTab::Headers => app.remove_header(),
            RequestTab::Params => app.remove_param(),
            _ => {}
        },

        // Navigate rows in headers/params tabs
        KeyCode::Up => match app.request_tab {
            RequestTab::Headers => {
                if app.selected_header > 0 {
                    app.selected_header -= 1;
                }
            }
            RequestTab::Params
                if app.selected_param > 0 => {
                    app.selected_param -= 1;
                }
            _ => {}
        },
        KeyCode::Down => match app.request_tab {
            RequestTab::Headers => {
                if !app.current_request.headers.is_empty() {
                    app.selected_header =
                        (app.selected_header + 1).min(app.current_request.headers.len() - 1);
                }
            }
            RequestTab::Params
                if !app.current_request.params.is_empty() => {
                    app.selected_param =
                        (app.selected_param + 1).min(app.current_request.params.len() - 1);
                }
            _ => {}
        },

        // Toggle enabled/disabled
        KeyCode::Char(' ') => match app.request_tab {
            RequestTab::Headers => {
                let idx = app.selected_header;
                if idx < app.current_request.headers.len() {
                    app.current_request.headers[idx].enabled ^= true;
                }
            }
            RequestTab::Params => {
                let idx = app.selected_param;
                if idx < app.current_request.params.len() {
                    app.current_request.params[idx].enabled ^= true;
                }
            }
            RequestTab::Script => {
                app.current_request.pre_request_script.enabled ^= true;
            }
            _ => {}
        },

        // Edit auth fields with 1/2 keys
        KeyCode::Char('1') if app.request_tab == RequestTab::Auth => {
            app.selected_auth_field = 0;
            app.input_mode = InputMode::EditingAuthField;
            let current = match app.current_request.auth.auth_type {
                AuthType::ApiKey => app.current_request.auth.api_key_name.clone(),
                AuthType::BearerToken => app.current_request.auth.bearer_token.clone(),
                AuthType::BasicAuth => app.current_request.auth.username.clone(),
                AuthType::None => String::new(),
            };
            app.input_buffer = current;
        }

        KeyCode::Char('2') if app.request_tab == RequestTab::Auth => {
            app.selected_auth_field = 1;
            app.input_mode = InputMode::EditingAuthField;
            let current = match app.current_request.auth.auth_type {
                AuthType::ApiKey => app.current_request.auth.api_key_value.clone(),
                AuthType::BearerToken => app.current_request.auth.bearer_token.clone(),
                AuthType::BasicAuth => app.current_request.auth.password.clone(),
                AuthType::None => String::new(),
            };
            app.input_buffer = current;
        }

        // Rename request
        KeyCode::Char('n') => {
            app.input_mode = InputMode::EditingRequestName;
            app.input_buffer = app.current_request.name.clone();
        }

        // Go back to Collections panel
        KeyCode::Esc => {
            app.active_panel = ActivePanel::Collections;
        }

        _ => {}
    }
    Ok(())
}

fn handle_response_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        // Scroll up/down
        KeyCode::Up => app.scroll_response_up(),
        KeyCode::Down => app.scroll_response_down(),
        KeyCode::PageUp => {
            for _ in 0..10 {
                app.scroll_response_up();
            }
        }
        KeyCode::PageDown => {
            for _ in 0..10 {
                app.scroll_response_down();
            }
        }

        // Switch response tabs
        KeyCode::Tab => {
            app.response_tab = match app.response_tab {
                ResponseTab::Body => ResponseTab::Headers,
                ResponseTab::Headers => ResponseTab::Info,
                ResponseTab::Info => ResponseTab::Body,
            };
        }

        // Go back to editor
        KeyCode::Esc => {
            app.active_panel = ActivePanel::RequestEditor;
        }

        _ => {}
    }
    Ok(())
}

fn handle_history_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Up => app.history_prev(),
        KeyCode::Down => app.history_next(),

        // Load request from history
        KeyCode::Enter => {
            app.load_from_history();
        }

        // Clear all history
        KeyCode::Char('x') | KeyCode::Char('X') => {
            app.clear_history();
        }

        // Go back
        KeyCode::Esc => {
            app.active_panel = ActivePanel::Collections;
        }

        _ => {}
    }
    Ok(())
}

fn handle_environments_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        // Navigate environments
        KeyCode::Up => {
            if app.selected_env > 0 {
                app.selected_env -= 1;
            }
        }
        KeyCode::Down => {
            if !app.data.environments.is_empty() {
                app.selected_env = (app.selected_env + 1).min(app.data.environments.len() - 1);
            }
        }

        // Activate selected environment
        KeyCode::Enter => {
            app.set_active_environment(app.selected_env);
        }

        // New environment
        KeyCode::Char('n') | KeyCode::Char('N') => {
            app.input_mode = InputMode::NewEnvironment;
            app.input_buffer.clear();
        }

        // Add variable
        KeyCode::Char('a') | KeyCode::Char('A') => {
            app.input_mode = InputMode::EditingEnvVar;
            app.input_buffer.clear();
            app.set_status("Enter as: KEY=VALUE");
        }

        // Delete variable
        KeyCode::Char('d') | KeyCode::Delete => {
            let vars = app.get_env_vars_sorted();
            if let Some((key, _)) = vars.get(app.selected_env_var) {
                let key = key.clone();
                app.remove_env_variable(&key);
                if app.selected_env_var > 0 {
                    app.selected_env_var -= 1;
                }
            }
        }

        // Navigate variables
        KeyCode::Left => {
            if app.selected_env_var > 0 {
                app.selected_env_var -= 1;
            }
        }
        KeyCode::Right => {
            let count = app.get_env_vars_sorted().len();
            if count > 0 {
                app.selected_env_var = (app.selected_env_var + 1).min(count - 1);
            }
        }

        // Go back
        KeyCode::Esc => {
            app.active_panel = ActivePanel::Collections;
        }

        _ => {}
    }
    Ok(())
}
