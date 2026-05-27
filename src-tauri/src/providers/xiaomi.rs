use super::{BalanceInfo, BalanceProvider};
use async_trait::async_trait;
use chrono::Local;
use reqwest::Client;

const PAY_AS_YOU_GO_URL: &str = "https://api.xiaomimimo.com/v1/models";
const TOKEN_PLAN_CN_URL: &str = "https://token-plan-cn.xiaomimimo.com/v1/models";

pub struct XiaomiProvider;

impl XiaomiProvider {
    fn resolve_url(api_key: &str) -> &'static str {
        if api_key.starts_with("tp-") {
            TOKEN_PLAN_CN_URL
        } else {
            PAY_AS_YOU_GO_URL
        }
    }
}

#[async_trait]
impl BalanceProvider for XiaomiProvider {
    fn name(&self) -> &'static str {
        "xiaomi"
    }

    async fn fetch_balance(&self, api_key: &str) -> Result<BalanceInfo, String> {
        if api_key.trim().is_empty() {
            return Err("API Key 不能为空".to_string());
        }

        let url = Self::resolve_url(api_key);
        let client = Client::new();

        let response = client
            .get(url)
            .bearer_auth(api_key)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|error| format!("请求 MiMo 接口失败: {error}"))?;

        let status = response.status();

        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err("API Key 无效".to_string());
        }

        if status == reqwest::StatusCode::PAYMENT_REQUIRED {
            return Ok(BalanceInfo {
                provider: self.name().to_string(),
                currency: "CNY".to_string(),
                total_balance: None,
                available_balance: None,
                granted_balance: None,
                topped_up_balance: None,
                used_today: None,
                last_updated: Local::now().to_rfc3339(),
                is_available: false,
            });
        }

        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err("请求频率过高或配额已用尽，请稍后再试".to_string());
        }

        if !status.is_success() {
            return Err(format!("MiMo 返回错误状态: {status}"));
        }

        Ok(BalanceInfo {
            provider: self.name().to_string(),
            currency: "CNY".to_string(),
            total_balance: None,
            available_balance: None,
            granted_balance: None,
            topped_up_balance: None,
            used_today: None,
            last_updated: Local::now().to_rfc3339(),
            is_available: true,
        })
    }
}
