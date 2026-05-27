use super::{BalanceInfo, BalanceProvider};
use async_trait::async_trait;
use chrono::Local;
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct DeepSeekBalanceResponse {
    is_available: bool,
    balance_infos: Vec<DeepSeekBalanceItem>,
}

#[derive(Debug, Deserialize)]
struct DeepSeekBalanceItem {
    currency: String,
    total_balance: String,
    granted_balance: String,
    topped_up_balance: String,
}

pub struct DeepSeekProvider;

#[async_trait]
impl BalanceProvider for DeepSeekProvider {
    fn name(&self) -> &'static str {
        "deepseek"
    }

    async fn fetch_balance(&self, api_key: &str) -> Result<BalanceInfo, String> {
        if api_key.trim().is_empty() {
            return Err("API Key 不能为空".to_string());
        }

        let response = Client::new()
            .get("https://api.deepseek.com/user/balance")
            .bearer_auth(api_key)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|error| format!("请求 DeepSeek 余额失败: {error}"))?;

        if !response.status().is_success() {
            return Err(format!("DeepSeek 返回错误状态: {}", response.status()));
        }

        let payload = response
            .json::<DeepSeekBalanceResponse>()
            .await
            .map_err(|error| format!("解析 DeepSeek 响应失败: {error}"))?;

        let item = payload
            .balance_infos
            .first()
            .ok_or_else(|| "DeepSeek 响应中没有余额信息".to_string())?;

        Ok(BalanceInfo {
            provider: self.name().to_string(),
            currency: item.currency.clone(),
            total_balance: parse_amount(&item.total_balance),
            available_balance: parse_amount(&item.total_balance),
            granted_balance: parse_amount(&item.granted_balance),
            topped_up_balance: parse_amount(&item.topped_up_balance),
            used_today: None,
            last_updated: Local::now().to_rfc3339(),
            is_available: payload.is_available,
        })
    }
}

fn parse_amount(value: &str) -> Option<f64> {
    value.parse::<f64>().ok()
}
