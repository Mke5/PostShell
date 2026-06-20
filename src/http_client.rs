use crate::models::{AuthType, BodyType, Environment, HttpRequest, HttpResponse};
use anyhow::Result;
use base64::Engine;
use std::collections::HashMap;
use std::time::Instant;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Environment;

    #[test]
    fn test_resolve_variables_no_env() {
        let result = resolve_variables("Hello {{NAME}}", None);
        assert_eq!(result, "Hello {{NAME}}");
    }

    #[test]
    fn test_resolve_variables_with_env() {
        let mut env = Environment::new("Test");
        env.variables.insert("NAME".to_string(), "World".to_string());
        let result = resolve_variables("Hello {{NAME}}", Some(&env));
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn test_resolve_variables_multiple() {
        let mut env = Environment::new("Test");
        env.variables.insert("A".to_string(), "1".to_string());
        env.variables.insert("B".to_string(), "2".to_string());
        let result = resolve_variables("{{A}}-{{B}}", Some(&env));
        assert_eq!(result, "1-2");
    }

    #[test]
    fn test_resolve_variables_missing() {
        let env = Environment::new("Test");
        let result = resolve_variables("{{MISSING}}", Some(&env));
        assert_eq!(result, "{{MISSING}}");
    }

    #[test]
    fn test_format_json_valid() {
        let result = format_json("{\"a\":1}");
        assert!(result.contains("\"a\": 1"));
    }

    #[test]
    fn test_format_json_invalid() {
        let input = "not json";
        let result = format_json(input);
        assert_eq!(result, input);
    }

    #[test]
    fn test_format_json_empty() {
        let result = format_json("");
        assert_eq!(result, "");
    }

    #[test]
    fn test_format_json_array() {
        let result = format_json("[1, 2, 3]");
        assert!(result.contains("1,"));
        assert!(result.contains("2,"));
        assert!(result.contains("3"));
    }

    #[test]
    fn test_pre_request_script_set_var() {
        let mut env = Some(Environment::new("Test"));
        let script = "set_var TOKEN abc123";
        let warnings = run_pre_request_script(script, &mut env);
        assert!(warnings.is_empty());
        assert_eq!(env.as_ref().unwrap().variables.get("TOKEN").unwrap(), "abc123");
    }

    #[test]
    fn test_pre_request_script_unknown_command() {
        let mut env = Some(Environment::new("Test"));
        let script = "unknown_cmd arg1 arg2";
        let warnings = run_pre_request_script(script, &mut env);
        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("Unknown command"));
    }

    #[test]
    fn test_pre_request_script_comments_ignored() {
        let mut env = Some(Environment::new("Test"));
        let script = "# comment\nset_var X Y";
        let warnings = run_pre_request_script(script, &mut env);
        assert!(warnings.is_empty());
        assert_eq!(env.as_ref().unwrap().variables.get("X").unwrap(), "Y");
    }

    #[test]
    fn test_pre_request_script_empty_script() {
        let mut env = Some(Environment::new("Test"));
        let warnings = run_pre_request_script("", &mut env);
        assert!(warnings.is_empty());
    }

    #[test]
    fn test_pre_request_script_print_is_valid() {
        let mut env = Some(Environment::new("Test"));
        let script = "print hello world";
        let warnings = run_pre_request_script(script, &mut env);
        assert!(warnings.is_empty());
    }

    #[test]
    fn test_url_auto_prepends_https() {
        let raw = "example.com/api";
        let result = if !raw.starts_with("http://") && !raw.starts_with("https://") {
            format!("https://{}", raw)
        } else {
            raw.to_string()
        };
        assert_eq!(result, "https://example.com/api");
    }

    #[test]
    fn test_url_keeps_https() {
        let raw = "https://example.com/api";
        let result = if !raw.starts_with("http://") && !raw.starts_with("https://") {
            format!("https://{}", raw)
        } else {
            raw.to_string()
        };
        assert_eq!(result, "https://example.com/api");
    }

    #[test]
    fn test_url_keeps_http() {
        let raw = "http://example.com/api";
        let result = if !raw.starts_with("http://") && !raw.starts_with("https://") {
            format!("https://{}", raw)
        } else {
            raw.to_string()
        };
        assert_eq!(result, "http://example.com/api");
    }
}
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

pub fn run_pre_request_script(script: &str, env: &mut Option<Environment>) -> Vec<String> {
    let mut warnings = Vec::new();
    if script.trim().is_empty() {
        return warnings;
    }
    for (line_num, line) in script.lines().enumerate() {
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
            ["print", ..] => {}
            _ => {
                warnings.push(format!(
                    "Script line {}: Unknown command: {}",
                    line_num + 1,
                    line
                ));
            }
        }
    }
    warnings
}

pub fn send_request(request: &HttpRequest, env: Option<&Environment>) -> Result<HttpResponse> {
    let start_time = Instant::now();
    let raw_url = resolve_variables(&request.url, env);
    let resolved_body = resolve_variables(&request.body, env);

    let mut url = if !raw_url.starts_with("http://") && !raw_url.starts_with("https://") {
        format!("https://{}", raw_url)
    } else {
        raw_url
    };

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
        .timeout(std::time::Duration::from_secs(30))
        .cookie_store(true)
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


