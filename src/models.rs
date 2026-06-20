use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum HttpMethod {
    #[default]
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
}

impl HttpMethod {
    pub fn as_str(&self) -> &str {
        match self {
            HttpMethod::GET => "GET",
            HttpMethod::POST => "POST",
            HttpMethod::PUT => "PUT",
            HttpMethod::PATCH => "PATCH",
            HttpMethod::DELETE => "DELETE",
        }
    }

    pub fn get_all() -> Vec<HttpMethod> {
        vec![
            HttpMethod::GET,
            HttpMethod::POST,
            HttpMethod::PUT,
            HttpMethod::PATCH,
            HttpMethod::DELETE,
        ]
    }

    pub fn index(&self) -> usize {
        match self {
            HttpMethod::GET => 0,
            HttpMethod::POST => 1,
            HttpMethod::PUT => 2,
            HttpMethod::PATCH => 3,
            HttpMethod::DELETE => 4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum BodyType {
    #[default]
    None,
    Json,
    FormData,
    Raw,
}

impl BodyType {
    pub fn as_str(&self) -> &str {
        match self {
            BodyType::None => "None",
            BodyType::Json => "JSON",
            BodyType::FormData => "Form Data",
            BodyType::Raw => "Raw Text",
        }
    }

    pub fn all() -> Vec<BodyType> {
        vec![
            BodyType::None,
            BodyType::Json,
            BodyType::FormData,
            BodyType::Raw,
        ]
    }

    pub fn index(&self) -> usize {
        match self {
            BodyType::None => 0,
            BodyType::Json => 1,
            BodyType::FormData => 2,
            BodyType::Raw => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum AuthType {
    #[default]
    None,
    ApiKey,
    BearerToken,
    BasicAuth,
}

impl AuthType {
    pub fn all() -> Vec<AuthType> {
        vec![
            AuthType::None,
            AuthType::ApiKey,
            AuthType::BearerToken,
            AuthType::BasicAuth,
        ]
    }

    pub fn index(&self) -> usize {
        match self {
            AuthType::None => 0,
            AuthType::ApiKey => 1,
            AuthType::BearerToken => 2,
            AuthType::BasicAuth => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyValue {
    pub key: String,
    pub value: String,
    pub enabled: bool,
}

impl KeyValue {
    pub fn new(key: &str, value: &str) -> Self {
        KeyValue {
            key: key.to_string(),
            value: value.to_string(),
            enabled: true,
        }
    }

    pub fn empty() -> Self {
        KeyValue {
            key: String::new(),
            value: String::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthConfig {
    pub auth_type: AuthType,

    // For API Key auth
    pub api_key_name: String,
    pub api_key_value: String,

    // For Bearer Token auth
    pub bearer_token: String,

    // For Basic Auth
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PreRequestScript {
    pub enabled: bool,
    pub script: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpRequest {
    pub id: String,
    pub name: String,
    pub method: HttpMethod,
    pub url: String,
    pub headers: Vec<KeyValue>,
    pub params: Vec<KeyValue>,
    pub body_type: BodyType,
    pub body: String,
    pub auth: AuthConfig,
    pub pre_request_script: PreRequestScript,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl HttpRequest {
    pub fn new(name: &str) -> Self {
        let now = Utc::now();
        HttpRequest {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            method: HttpMethod::GET,
            url: String::new(),
            headers: vec![],
            params: vec![],
            body_type: BodyType::None,
            body: String::new(),
            auth: AuthConfig::default(),
            pre_request_script: PreRequestScript::default(),
            description: String::new(),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub description: String,
    pub requests: Vec<HttpRequest>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Collection {
    pub fn new(name: &str) -> Self {
        let now = Utc::now();
        Collection {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            description: String::new(),
            requests: vec![],
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    pub id: String,
    pub name: String,
    pub variables: HashMap<String, String>,
    pub created_at: DateTime<Utc>,
}

impl Environment {
    pub fn new(name: &str) -> Self {
        Environment {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            variables: HashMap::new(),
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpResponse {
    pub status: u16,
    pub status_text: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub duration_ms: u64,
    pub size_bytes: usize,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub request: HttpRequest,
    pub response: Option<HttpResponse>,
    pub error: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl HistoryEntry {
    pub fn new(
        request: HttpRequest,
        response: Option<HttpResponse>,
        error: Option<String>,
    ) -> Self {
        HistoryEntry {
            id: Uuid::new_v4().to_string(),
            request,
            response,
            error,
            timestamp: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppData {
    pub collections: Vec<Collection>,
    pub environments: Vec<Environment>,
    pub history: Vec<HistoryEntry>,
    pub active_environment_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_request_defaults() {
        let req = HttpRequest::new("Test");
        assert_eq!(req.name, "Test");
        assert_eq!(req.method, HttpMethod::GET);
        assert_eq!(req.body_type, BodyType::None);
        assert_eq!(req.auth.auth_type, AuthType::None);
        assert!(req.headers.is_empty());
        assert!(req.params.is_empty());
        assert!(!req.id.is_empty());
    }

    #[test]
    fn test_http_method_roundtrip() {
        let methods = HttpMethod::get_all();
        for (i, method) in methods.iter().enumerate() {
            assert_eq!(method.index(), i);
            assert!(!method.as_str().is_empty());
        }
    }

    #[test]
    fn test_body_type_default() {
        assert_eq!(BodyType::default(), BodyType::None);
    }

    #[test]
    fn test_auth_type_default() {
        assert_eq!(AuthType::default(), AuthType::None);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let data = AppData::default();
        let json = serde_json::to_string(&data).unwrap();
        let deserialized: AppData = serde_json::from_str(&json).unwrap();
        assert_eq!(data.environments.len(), deserialized.environments.len());
    }

    #[test]
    fn test_environment_new() {
        let env = Environment::new("Test Env");
        assert_eq!(env.name, "Test Env");
        assert!(env.variables.is_empty());
    }

    #[test]
    fn test_collection_new() {
        let col = Collection::new("Test Col");
        assert_eq!(col.name, "Test Col");
        assert!(col.requests.is_empty());
    }

    #[test]
    fn test_key_value_new() {
        let kv = KeyValue::new("key", "value");
        assert_eq!(kv.key, "key");
        assert_eq!(kv.value, "value");
        assert!(kv.enabled);

        let empty = KeyValue::empty();
        assert!(empty.key.is_empty());
        assert!(empty.value.is_empty());
        assert!(empty.enabled);
    }

    #[test]
    fn test_history_entry_new() {
        let req = HttpRequest::new("Test");
        let entry = HistoryEntry::new(req.clone(), None, None);
        assert_eq!(entry.request.name, "Test");
        assert!(entry.response.is_none());
        assert!(entry.error.is_none());
    }

    #[test]
    fn test_auth_config_default() {
        let auth = AuthConfig::default();
        assert_eq!(auth.auth_type, AuthType::None);
    }
}
