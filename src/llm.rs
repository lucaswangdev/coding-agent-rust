use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone)]
pub struct LLMInterface {
    api_key: String,
    client: Client,
    base_url: String,
    model: String,
}

#[derive(Debug, Deserialize)]
pub struct LLMResponse {
    pub content: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub finish_reason: String,
}

#[derive(Debug, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "function")]
    pub function: FunctionCall,
}

#[derive(Debug, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

impl LLMInterface {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: Client::new(),
            base_url: "https://api.minimaxi.com/v1".to_string(),
            model: "MiniMax-M2.7".to_string(),
        }
    }

    pub fn chat(&self, messages: &[(&str, &str)]) -> Result<LLMResponse, String> {
        let input_text = messages
            .iter()
            .map(|(role, content)| format!("{}: {}", role, content))
            .collect::<Vec<_>>()
            .join("\n");

        let payload = json!({
            "model": self.model,
            "input": input_text,
            "temperature": 0.3,
        });

        let resp = self.client
            .post(format!("{}/responses", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .map_err(|e| format!("Request error: {}", e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().unwrap_or_default();
            return Err(format!("API error {}: {}", status, body));
        }

        let result: serde_json::Value = resp
            .json()
            .map_err(|e| format!("Parse error: {}", e))?;

        let output_text = result.get("output_text")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        Ok(LLMResponse {
            content: output_text,
            tool_calls: None,
            finish_reason: result.get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("completed")
                .to_string(),
        })
    }
}
