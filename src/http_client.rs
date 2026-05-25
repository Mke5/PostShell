use anyhow::Result;
use base64::Engine;
use std::collections::HashMap;
use tokio::time::Instant;

use crate::models::{AuthType, BodyType, Environment, HttpRequest, HttpResponse};

pub fn resolve_variables(text: &str, env: Option<&Environment>) -> String {
    if let Some(enviroment) = env {
        let mut result = text.to_string();
        // For each variable in the environment, replace {{NAME}} with its value
        for (key, value) in &enviroment.variables {
            let placeholder = format!("{{{{{}}}}}", key);
            result = result.replace(&placeholder, value);
        }
        result
    } else {
        // No environment - return text unchanged
        text.to_string()
    }
}

pub fn run_pre_request_script(script: &str, env: &mut Option<Environment>) {
    if script.trim().is_empty() {
        return;
    }
    for line in script.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.splitn(3, ' ').collect();
        match parts.as_slice() {
            ["set_var", name, value] => {
                if let Some(environment) = env {
                    environment
                        .variables
                        .insert(name.to_string(), value.to_string());
                }
            }
            ["print", ..] => {
                // In a full implementation, we'd log this somewhere
            }
            _ => {
                // Unknown command - ignore it silently
            }
        }
    }
}

pub fn send_request(request: &HttpRequest, env: Option<&Environment>) -> Result<HttpResponse> {
    let start_time = Instant::now();
    let resolved_url = resolve_variables(&request.url, env);
    let resolved_body = resolve_variables(&request.body, env);

    let mut url = resolved_url.clone();

    let enabled_params: Vec<(&str, String)> = request
        .params
        .iter()
        .filter(|p| p.enabled && !p.key.is_empty())
        .map(|p| (p.key.as_str(), resolve_variables(&p.value, env)))
        .collect();

    if !enabled_params.is_empty() {
        let query_string: Vec<String> = enabled_params
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect();

        if url.contains('?') {
            url.push('&');
        } else {
            url.push('?');
        }
        url.push_str(&query_string.join("&"));
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30)) // Wait max 30 seconds
        .build()?;

    let mut request_builder = match request.method {
        crate::models::HttpMethod::GET => client.get(&url),
        crate::models::HttpMethod::POST => client.post(&url),
        crate::models::HttpMethod::PUT => client.put(&url),
        crate::models::HttpMethod::PATCH => client.patch(&url),
        crate::models::HttpMethod::DELETE => client.delete(&url),
    };

    request_builder = match request.auth.auth_type {
        AuthType::None => request_builder,
        AuthType::ApiKey => {
            let key_name = resolve_variables(&request.auth.api_key_name, env);
            let key_value = resolve_variables(&request.auth.api_key_value, env);
            if !key_name.is_empty() && !key_value.is_empty() {
                request_builder.header(&key_name, &key_value)
            } else {
                request_builder
            }
        }
        AuthType::BearerToken => {
            let token = resolve_variables(&request.auth.bearer_token, env);
            if !token.is_empty() {
                request_builder.header("Authorization", format!("Bearer {}", token))
            } else {
                request_builder
            }
        }

        AuthType::BasicAuth => {
            let username = resolve_variables(&request.auth.username, env);
            let password = resolve_variables(&request.auth.password, env);
            if !username.is_empty() {
                let credentials = format!("{}:{}", username, password);
                // base64 encoding turns "user:pass" into "dXNlcjpwYXNz"
                let encoded =
                    base64::engine::general_purpose::STANDARD.encode(credentials.as_bytes());
                request_builder.header("Authorization", format!("Basic {}", encoded))
            } else {
                request_builder
            }
        }
    };

    for header in &request.headers {
        if header.enabled && !header.key.is_empty() {
            let key = resolve_variables(&header.key, env);
            let value = resolve_variables(&header.value, env);
            request_builder = request_builder.header(&key, &value);
        }
    }

    request_builder = match request.body_type {
        BodyType::None => request_builder,
        BodyType::Json => request_builder
            .header("Content-Type", "application/json")
            .body(resolved_body.clone()),
        BodyType::FormData => {
            let mut form_data: HashMap<String, String> = HashMap::new();

            // Parse "key=value" lines
            for line in resolved_body.lines() {
                let parts: Vec<&str> = line.splitn(2, '=').collect();
                if parts.len() == 2 {
                    form_data.insert(parts[0].trim().to_string(), parts[1].trim().to_string());
                }
            }

            request_builder.form(&form_data)
        }

        // Raw text - just send the text as-is
        BodyType::Raw => request_builder
            .header("Content-Type", "text/plain")
            .body(resolved_body.clone()),
    };
    let response = request_builder.send()?;
    let duration_ms = start_time.elapsed().as_millis() as u64;

    let status = response.status().as_u16();
    let status_text = response
        .status()
        .canonical_reason()
        .unwrap_or("Unknown")
        .to_string();
    let headers: Vec<(String, String)> = response
        .headers()
        .iter()
        .map(|(k, v)| (k.as_str().to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();
    let body = response.text().unwrap_or_default();
    let size_bytes = body.len();
    Ok(HttpResponse {
        status,
        status_text,
        headers,
        body,
        duration_ms,
        size_bytes,
        timestamp: chrono::Utc::now(),
    })
}

pub fn format_json(json_str: &str) -> String {
    // Try to parse and re-format the JSON
    match serde_json::from_str::<serde_json::Value>(json_str) {
        Ok(value) => {
            // Reformat with nice indentation
            serde_json::to_string_pretty(&value).unwrap_or_else(|_| json_str.to_string())
        }
        Err(_) => {
            // Not valid JSON - return as-is
            json_str.to_string()
        }
    }
}

#[allow(dead_code)]
pub fn get_status_description(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found (Redirect)",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Unknown Status",
    }
}
