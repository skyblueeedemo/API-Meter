pub mod configurable;
pub mod deepseek;
pub mod xiaomi;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceInfo {
    pub provider: String,
    pub currency: String,
    pub total_balance: Option<f64>,
    pub available_balance: Option<f64>,
    pub granted_balance: Option<f64>,
    pub topped_up_balance: Option<f64>,
    pub used_today: Option<f64>,
    pub last_updated: String,
    pub is_available: bool,
}

#[async_trait]
pub trait BalanceProvider: Send + Sync {
    fn name(&self) -> &'static str;
    async fn fetch_balance(&self, api_key: &str) -> Result<BalanceInfo, String>;
}

pub struct Registry {
    providers: HashMap<String, Box<dyn BalanceProvider>>,
}

impl Registry {
    pub fn new() -> Self {
        Self {
            providers: HashMap::new(),
        }
    }

    pub fn register(&mut self, provider: Box<dyn BalanceProvider>) {
        self.providers.insert(provider.name().to_string(), provider);
    }

    pub fn get(&self, name: &str) -> Option<&dyn BalanceProvider> {
        self.providers.get(name).map(|provider| provider.as_ref())
    }
}
