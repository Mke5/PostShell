use std::sync::mpsc;
use std::time::Instant;

use anyhow::Result;

use crate::{
    http_client,
    models::{
        AppData, AuthType, BodyType, Collection, Environment, HistoryEntry, HttpMethod,
        HttpRequest, HttpResponse, KeyValue,
    },
    storage::Storage,
};

pub type HttpResult = std::result::Result<HttpResponse, String>;

#[derive(Debug, Clone, PartialEq)]
pub enum ActivePanel {
    Collections,
    RequestEditor,
    Response,
    History,
    Environments,
    Help,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RequestTab {
    Params,
    Headers,
    Body,
    Auth,
    Script,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ResponseTab {
    Body,
    Headers,
    Info,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputMode {
    Normal,
    EditingUrl,
    EditingRequestName,
    EditingBody,
    NewCollection,
    NewRequest,
    NewEnvironment,
    EditingEnvVar,
    ImportPath,
    EditingHeader,
    EditingParam,
    EditingScript,
    EditingAuthField,
}

pub struct App {
    pub data: AppData,
    pub storage: Storage,

    pub current_request: HttpRequest,
    pub current_response: Option<HttpResponse>,
    pub is_loading: bool,

    // UI State
    pub active_panel: ActivePanel,
    pub request_tab: RequestTab,
    pub response_tab: ResponseTab,
    pub input_mode: InputMode,
    pub input_buffer: String,

    pub selected_collection: usize,
    pub selected_request: usize,
    pub selected_history: usize,
    pub selected_env: usize,
    pub selected_env_var: usize,
    pub selected_header: usize,
    pub selected_param: usize,
    pub selected_auth_field: usize,

    pub response_scroll: u16,
    pub help_scroll: u16,

    pub status_message: Option<(String, Instant)>,
    pub response_receiver: Option<mpsc::Receiver<HttpResult>>,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Result<Self> {
        let storage = Storage::new()?;
        let data = storage.load()?;

        Ok(App {
            data,
            storage,
            current_request: HttpRequest::new("New Request"),
            current_response: None,
            is_loading: false,
            active_panel: ActivePanel::Collections,
            request_tab: RequestTab::Params,
            response_tab: ResponseTab::Body,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            selected_collection: 0,
            selected_request: 0,
            selected_history: 0,
            selected_env: 0,
            selected_env_var: 0,
            selected_header: 0,
            selected_param: 0,
            help_scroll: 0,
            selected_auth_field: 0,
            response_scroll: 0,
            status_message: None,
            response_receiver: None,
            should_quit: false,
        })
    }

    pub fn save(&self) -> Result<()> {
        self.storage.save(&self.data)
    }

    pub fn set_status(&mut self, msg: &str) {
        self.status_message = Some((msg.to_string(), Instant::now()));
    }

    pub fn get_active_environment(&self) -> Option<&Environment> {
        if let Some(ref env_id) = self.data.active_environment_id {
            self.data.environments.iter().find(|e| &e.id == env_id)
        } else {
            None
        }
    }

    pub fn send_current_request(&mut self) {
        let url = self.current_request.url.trim().to_string();
        if url.is_empty() {
            self.set_status("Cannot send: URL is empty");
            return;
        }

        self.is_loading = true;
        self.current_response = None;

        let mut env_clone = self.get_active_environment().cloned();

        if self.current_request.pre_request_script.enabled {
            let script = self.current_request.pre_request_script.script.clone();
            let warnings = http_client::run_pre_request_script(&script, &mut env_clone);
            if let Some(warning) = warnings.first() {
                self.set_status(warning);
            }
        }

        let request_clone = self.current_request.clone();
        let (tx, rx) = mpsc::channel();
        self.response_receiver = Some(rx);

        std::thread::spawn(move || {
            let result = http_client::send_request(&request_clone, env_clone.as_ref());
            let _ = tx.send(result.map_err(|e| e.to_string()));
        });
    }

    pub fn check_for_response(&mut self) {
        let result = if let Some(ref rx) = self.response_receiver {
            match rx.try_recv() {
                Ok(res) => Some(res),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.response_receiver = None;
                    Some(Err("Request thread terminated unexpectedly".to_string()))
                }
            }
        } else {
            None
        };

        let result = match result {
            Some(r) => r,
            None => return,
        };

        self.response_receiver = None;
        self.is_loading = false;

        match result {
            Ok(response) => {
                let formatted_body = if response.body.trim_start().starts_with('{')
                    || response.body.trim_start().starts_with('[')
                {
                    http_client::format_json(&response.body)
                } else {
                    response.body.clone()
                };

                let formatted_response = HttpResponse {
                    body: formatted_body,
                    ..response.clone()
                };

                let history_entry =
                    HistoryEntry::new(self.current_request.clone(), Some(response), None);
                self.data.history.insert(0, history_entry);
                self.data.history.truncate(100);

                self.current_response = Some(formatted_response);
                self.response_scroll = 0;
                self.active_panel = ActivePanel::Response;

                if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
                self.set_status("Request sent successfully!");
            }
            Err(e) => {
                let history_entry =
                    HistoryEntry::new(self.current_request.clone(), None, Some(e.clone()));
                self.data.history.insert(0, history_entry);
                if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
                self.set_status(&format!("Error: {}", e));
            }
        }
    }

    pub fn cancel_request(&mut self) {
        if self.is_loading {
            self.is_loading = false;
            self.response_receiver = None;
            self.set_status("Request cancelled");
        }
    }

    pub fn create_collection(&mut self, name: &str) {
        if name.trim().is_empty() {
            return;
        }
        let collection = Collection::new(name);
        self.data.collections.push(collection);
        self.selected_collection = self.data.collections.len() - 1;
        self.selected_request = 0;
        if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
        self.set_status(&format!("Collection '{}' created!", name));
    }

    pub fn create_request(&mut self, name: &str) {
        if name.trim().is_empty() {
            return;
        }
        if self.data.collections.is_empty() {
            self.set_status("Create a collection first!");
            return;
        }

        let request = HttpRequest::new(name);
        let idx = self.selected_collection;

        if idx < self.data.collections.len() {
            self.data.collections[idx].requests.push(request);
            self.selected_request = self.data.collections[idx].requests.len() - 1;
            self.load_selected_request();
            if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
            self.set_status(&format!("Request '{}' created!", name));
        }
    }

    pub fn duplicate_request(&mut self) {
        let col_idx = self.selected_collection;
        let req_idx = self.selected_request;
        if col_idx < self.data.collections.len()
            && req_idx < self.data.collections[col_idx].requests.len()
        {
            let mut dup = self.data.collections[col_idx].requests[req_idx].clone();
            dup.name = format!("{} (copy)", dup.name);
            self.data.collections[col_idx].requests.insert(req_idx + 1, dup);
            self.selected_request = req_idx + 1;
            if let Err(e) = self.save() {
                self.set_status(&format!("Save failed: {}", e));
            }
            self.set_status("Request duplicated!");
        }
    }

    pub fn load_selected_request(&mut self) {
        let col_idx = self.selected_collection; // collection index
        let req_idx = self.selected_request; // request index

        if col_idx < self.data.collections.len() {
            let collection = &self.data.collections[col_idx];
            if req_idx < collection.requests.len() {
                self.current_request = collection.requests[req_idx].clone();
                self.current_response = None;
                self.active_panel = ActivePanel::RequestEditor;
                self.response_scroll = 0;
            }
        }
    }

    pub fn save_current_request(&mut self) {
        let col_idx = self.selected_collection;
        let req_idx = self.selected_request;

        if col_idx < self.data.collections.len()
            && req_idx < self.data.collections[col_idx].requests.len() {
                self.current_request.updated_at = chrono::Utc::now();
                self.data.collections[col_idx].requests[req_idx] = self.current_request.clone();
                if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
            }
    }

    pub fn delete_selected_request(&mut self) {
        let col_idx = self.selected_collection;
        let req_idx = self.selected_request;

        if col_idx < self.data.collections.len() {
            let collection = &mut self.data.collections[col_idx];
            if req_idx < collection.requests.len() {
                let name = collection.requests[req_idx].name.clone();
                collection.requests.remove(req_idx);
                if self.selected_request > 0 {
                    self.selected_request -= 1;
                }
                if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
                self.set_status(&format!("Deleted '{}'", name));
            }
        }
    }

    pub fn delete_selected_collection(&mut self) {
        let idx = self.selected_collection;
        if idx < self.data.collections.len() {
            let name = self.data.collections[idx].name.clone();
            self.data.collections.remove(idx);
            if self.selected_collection > 0 {
                self.selected_collection -= 1;
            }
            self.selected_request = 0;
            if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
            self.set_status(&format!("Deleted collection '{}'", name));
        }
    }

    pub fn add_header(&mut self) {
        self.current_request.headers.push(KeyValue::empty());
        self.selected_header = self.current_request.headers.len() - 1;
    }

    pub fn remove_header(&mut self) {
        if !self.current_request.headers.is_empty() {
            let idx = self.selected_header;
            if idx < self.current_request.headers.len() {
                self.current_request.headers.remove(idx);
                if self.selected_header > 0 {
                    self.selected_header -= 1;
                }
            }
        }
    }

    pub fn add_param(&mut self) {
        self.current_request.params.push(KeyValue::empty());
        self.selected_param = self.current_request.params.len() - 1;
    }

    pub fn remove_param(&mut self) {
        if !self.current_request.params.is_empty() {
            let idx = self.selected_param;
            if idx < self.current_request.params.len() {
                self.current_request.params.remove(idx);
                if self.selected_param > 0 {
                    self.selected_param -= 1;
                }
            }
        }
    }

    pub fn create_environment(&mut self, name: &str) {
        if name.trim().is_empty() {
            return;
        }
        let env = Environment::new(name);
        self.data.environments.push(env);
        self.selected_env = self.data.environments.len() - 1;
        if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
        self.set_status(&format!("Environment '{}' created!", name));
    }

    pub fn set_active_environment(&mut self, idx: usize) {
        if idx < self.data.environments.len() {
            self.data.active_environment_id = Some(self.data.environments[idx].id.clone());
            let name = self.data.environments[idx].name.clone();
            if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
            self.set_status(&format!("Switched to '{}'", name));
        }
    }

    pub fn add_env_variable(&mut self, key: &str, value: &str) {
        let idx = self.selected_env;
        if idx < self.data.environments.len() {
            self.data.environments[idx]
                .variables
                .insert(key.to_string(), value.to_string());
            if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
        }
    }

    pub fn remove_env_variable(&mut self, key: &str) {
        let idx = self.selected_env;
        if idx < self.data.environments.len() {
            self.data.environments[idx].variables.remove(key);
            if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
        }
    }

    pub fn export_collection(&self) -> Result<String> {
        let idx = self.selected_collection;
        if idx < self.data.collections.len() {
            let collection = &self.data.collections[idx];
            let path = self.storage.export_collection(collection)?;
            Ok(path.to_string_lossy().to_string())
        } else {
            Err(anyhow::anyhow!("No collection selected"))
        }
    }

    pub fn import_collection(&mut self, path: &str) -> Result<()> {
        let collection = self.storage.import_collection(path)?;
        let name = collection.name.clone();
        self.data.collections.push(collection);
        if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
        self.set_status(&format!("Imported '{}'", name));
        Ok(())
    }

    pub fn load_from_history(&mut self) {
        let idx = self.selected_history;
        if idx < self.data.history.len() {
            self.current_request = self.data.history[idx].request.clone();
            self.current_response = self.data.history[idx].response.clone();
            self.active_panel = ActivePanel::RequestEditor;
            self.response_scroll = 0;
            self.set_status("Loaded from history");
        }
    }

    pub fn clear_history(&mut self) {
        self.data.history.clear();
        self.selected_history = 0;
        if let Err(e) = self.save() {
            self.set_status(&format!("Save failed: {}", e));
        }
        self.set_status("History cleared");
    }

    pub fn collection_next(&mut self) {
        if !self.data.collections.is_empty() {
            self.selected_collection = (self.selected_collection + 1) % self.data.collections.len();
            self.selected_request = 0;
        }
    }

    pub fn collection_prev(&mut self) {
        if !self.data.collections.is_empty() {
            if self.selected_collection == 0 {
                self.selected_collection = self.data.collections.len() - 1;
            } else {
                self.selected_collection -= 1;
            }
            self.selected_request = 0;
        }
    }

    pub fn request_next(&mut self) {
        let idx = self.selected_collection;
        if idx < self.data.collections.len() {
            let len = self.data.collections[idx].requests.len();
            if len > 0 {
                self.selected_request = (self.selected_request + 1) % len;
            }
        }
    }

    pub fn request_prev(&mut self) {
        let idx = self.selected_collection;
        if idx < self.data.collections.len() {
            let len = self.data.collections[idx].requests.len();
            if len > 0 {
                if self.selected_request == 0 {
                    self.selected_request = len - 1;
                } else {
                    self.selected_request -= 1;
                }
            }
        }
    }

    pub fn history_next(&mut self) {
        if !self.data.history.is_empty() {
            self.selected_history = (self.selected_history + 1) % self.data.history.len();
        }
    }

    pub fn history_prev(&mut self) {
        if !self.data.history.is_empty() {
            if self.selected_history == 0 {
                self.selected_history = self.data.history.len() - 1;
            } else {
                self.selected_history -= 1;
            }
        }
    }

    pub fn scroll_response_down(&mut self) {
        self.response_scroll = self.response_scroll.saturating_add(3);
    }

    pub fn scroll_response_up(&mut self) {
        self.response_scroll = self.response_scroll.saturating_sub(3);
    }

    pub fn cycle_method_forward(&mut self) {
        let methods = HttpMethod::get_all();
        let current_idx = self.current_request.method.index();
        let next_idx = (current_idx + 1) % methods.len();
        self.current_request.method = methods[next_idx].clone();
    }

    pub fn cycle_method_backward(&mut self) {
        let methods = HttpMethod::get_all();
        let current_idx = self.current_request.method.index();
        let next_idx = if current_idx == 0 {
            methods.len() - 1
        } else {
            current_idx - 1
        };
        self.current_request.method = methods[next_idx].clone();
    }

    pub fn cycle_body_type(&mut self) {
        let types = BodyType::all();
        let current_idx = self.current_request.body_type.index();
        let next_idx = (current_idx + 1) % types.len();
        self.current_request.body_type = types[next_idx].clone();
    }

    pub fn cycle_auth_type(&mut self) {
        let types = AuthType::all();
        let current_idx = self.current_request.auth.auth_type.index();
        let next_idx = (current_idx + 1) % types.len();
        self.current_request.auth.auth_type = types[next_idx].clone();
    }

    pub fn get_env_vars_sorted(&self) -> Vec<(String, String)> {
        let idx = self.selected_env;
        if idx < self.data.environments.len() {
            let mut vars: Vec<(String, String)> = self.data.environments[idx]
                .variables
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            vars.sort_by(|a, b| a.0.cmp(&b.0));
            vars
        } else {
            vec![]
        }
    }
}
