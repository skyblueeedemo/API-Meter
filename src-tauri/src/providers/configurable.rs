use super::{BalanceInfo, BalanceProvider};
use async_trait::async_trait;
use chrono::Local;
use reqwest::Client;
use serde_json::Value;

/// A provider that fetches balance from a configurable HTTP endpoint.
///
/// Used for both built-in providers (Kimi, SiliconFlow, Qwen, Baichuan)
/// and user-defined custom providers.
pub struct ConfigurableProvider {
    pub provider_name: String,
    pub endpoint: String,
}

impl ConfigurableProvider {
    pub fn new(name: &str, endpoint: &str) -> Self {
        Self {
            provider_name: name.to_string(),
            endpoint: endpoint.to_string(),
        }
    }
}

#[async_trait]
impl BalanceProvider for ConfigurableProvider {
    fn name(&self) -> &'static str {
        Box::leak(self.provider_name.clone().into_boxed_str())
    }

    async fn fetch_balance(&self, api_key: &str) -> Result<BalanceInfo, String> {
        if api_key.trim().is_empty() {
            return Err("API Key 不能为空".to_string());
        }

        let client = Client::new();
        let response = client
            .get(&self.endpoint)
            .bearer_auth(api_key)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| format!("请求失败: {e}"))?;

        let status = response.status();

        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err("API Key 无效 (401)".to_string());
        }
        if status == reqwest::StatusCode::PAYMENT_REQUIRED {
            return Ok(make_balance(&self.provider_name, None, false));
        }
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err("请求频率过高 (429)".to_string());
        }
        if !status.is_success() {
            return Err(format!("服务返回错误: HTTP {status}"));
        }

        let body = response
            .text()
            .await
            .map_err(|e| format!("读取响应失败: {e}"))?;

        let json: Value =
            serde_json::from_str(&body).map_err(|e| format!("解析 JSON 失败: {e}"))?;

        let balance = parse_balance_from_json(&self.provider_name, &json);
        Ok(make_balance(&self.provider_name, balance, true))
    }
}

/// Parse the balance value from a provider's JSON response.
fn parse_balance_from_json(provider_name: &str, json: &Value) -> Option<f64> {
    // Known provider formats
    let value = match provider_name {
        "kimi" => json
            .get("data")
            .and_then(|d| d.get("available_balance"))
            .and_then(|v| v.as_f64()),
        "siliconflow" => json
            .get("data")
            .and_then(|d| d.get("balance"))
            .and_then(|v| v.as_f64())
            .or_else(|| {
                json.get("data")
                    .and_then(|d| d.get("balance"))
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse().ok())
            }),
        "qwen" => json
            .get("data")
            .and_then(|d| d.get("balance"))
            .and_then(|v| v.as_f64())
            .or_else(|| {
                json.get("data")
                    .and_then(|d| d.get("balance"))
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse().ok())
            }),
        "baichuan" => json
            .get("data")
            .and_then(|d| d.get("available_balance"))
            .and_then(|v| v.as_f64()),
        "minimax" => json
            .get("balance")
            .and_then(|b| b.get("remain_quota"))
            .and_then(|v| v.as_f64()),
        _ => None,
    };

    if value.is_some() {
        return value;
    }

    // Generic fallback for custom providers
    let candidates: Vec<Option<f64>> = vec![
        json.get("balance").and_then(|v| v.as_f64()),
        json.get("balance")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse().ok()),
        json.get("available_balance").and_then(|v| v.as_f64()),
        json.get("data")
            .and_then(|d| d.get("balance"))
            .and_then(|v| v.as_f64()),
        json.get("data")
            .and_then(|d| d.get("balance"))
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse().ok()),
        json.get("data")
            .and_then(|d| d.get("available_balance"))
            .and_then(|v| v.as_f64()),
        json.get("result")
            .and_then(|d| d.get("balance"))
            .and_then(|v| v.as_f64()),
    ];

    candidates.into_iter().find_map(|v| v)
}

fn make_balance(provider: &str, total: Option<f64>, is_available: bool) -> BalanceInfo {
    BalanceInfo {
        provider: provider.to_string(),
        currency: "CNY".to_string(),
        total_balance: total,
        available_balance: total,
        granted_balance: None,
        topped_up_balance: None,
        used_today: None,
        last_updated: Local::now().to_rfc3339(),
        is_available,
    }
}
