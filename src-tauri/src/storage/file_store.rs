use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::providers::BalanceInfo;

fn store_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_dir = app.path().app_data_dir().map_err(|error| error.to_string())?;
    fs::create_dir_all(&app_dir).map_err(|error| error.to_string())?;
    Ok(app_dir.join("api_keys.json"))
}

fn balance_cache_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_dir = app.path().app_data_dir().map_err(|error| error.to_string())?;
    fs::create_dir_all(&app_dir).map_err(|error| error.to_string())?;
    Ok(app_dir.join("balance_cache.json"))
}

fn read_keys(app: &AppHandle) -> Result<BTreeMap<String, String>, String> {
    let path = store_path(app)?;
    if !path.exists() {
        return Ok(BTreeMap::new());
    }

    let content = fs::read_to_string(path).map_err(|error| error.to_string())?;
    if content.trim().is_empty() {
        return Ok(BTreeMap::new());
    }

    serde_json::from_str(&content).map_err(|error| error.to_string())
}

fn write_keys(app: &AppHandle, keys: &BTreeMap<String, String>) -> Result<(), String> {
    let path = store_path(app)?;
    let content = serde_json::to_string_pretty(keys).map_err(|error| error.to_string())?;
    fs::write(path, content).map_err(|error| error.to_string())
}

pub fn save_api_key(app: &AppHandle, provider: &str, key: &str) -> Result<(), String> {
    let mut keys = read_keys(app)?;
    keys.insert(provider.to_string(), key.to_string());
    write_keys(app, &keys)
}

pub fn get_api_key(app: &AppHandle, provider: &str) -> Result<String, String> {
    let keys = read_keys(app)?;
    Ok(keys.get(provider).cloned().unwrap_or_default())
}

pub fn delete_api_key(app: &AppHandle, provider: &str) -> Result<(), String> {
    let mut keys = read_keys(app)?;
    keys.remove(provider);
    write_keys(app, &keys)
}

fn read_balances(app: &AppHandle) -> Result<BTreeMap<String, BalanceInfo>, String> {
    let path = balance_cache_path(app)?;
    if !path.exists() {
        return Ok(BTreeMap::new());
    }

    let content = fs::read_to_string(path).map_err(|error| error.to_string())?;
    if content.trim().is_empty() {
        return Ok(BTreeMap::new());
    }

    serde_json::from_str(&content).map_err(|error| error.to_string())
}

fn write_balances(app: &AppHandle, balances: &BTreeMap<String, BalanceInfo>) -> Result<(), String> {
    let path = balance_cache_path(app)?;
    let content = serde_json::to_string_pretty(balances).map_err(|error| error.to_string())?;
    fs::write(path, content).map_err(|error| error.to_string())
}

pub fn save_balance(app: &AppHandle, provider: &str, balance: &BalanceInfo) -> Result<(), String> {
    let mut balances = read_balances(app)?;
    balances.insert(provider.to_string(), balance.clone());
    write_balances(app, &balances)
}

pub fn get_balance(app: &AppHandle, provider: &str) -> Result<Option<BalanceInfo>, String> {
    let balances = read_balances(app)?;
    Ok(balances.get(provider).cloned())
}

pub fn delete_balance(app: &AppHandle, provider: &str) -> Result<(), String> {
    let mut balances = read_balances(app)?;
    balances.remove(provider);
    write_balances(app, &balances)
}

// --- Custom Providers ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomProviderConfig {
    pub id: String,
    pub name: String,
    pub endpoint: String,
    #[serde(default)]
    pub api_key: String,
}

fn custom_providers_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    Ok(app_dir.join("custom_providers.json"))
}

fn read_custom_providers(app: &AppHandle) -> Result<Vec<CustomProviderConfig>, String> {
    let path = custom_providers_path(app)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(&content).map_err(|e| e.to_string())
}

fn write_custom_providers(
    app: &AppHandle,
    providers: &[CustomProviderConfig],
) -> Result<(), String> {
    let path = custom_providers_path(app)?;
    let content = serde_json::to_string_pretty(providers).map_err(|e| e.to_string())?;
    fs::write(path, content).map_err(|e| e.to_string())
}

pub fn load_custom_providers(app: &AppHandle) -> Result<Vec<CustomProviderConfig>, String> {
    read_custom_providers(app)
}

pub fn save_custom_provider(
    app: &AppHandle,
    config: &CustomProviderConfig,
) -> Result<(), String> {
    let mut providers = read_custom_providers(app)?;
    if let Some(existing) = providers.iter_mut().find(|p| p.id == config.id) {
        *existing = config.clone();
    } else {
        providers.push(config.clone());
    }
    write_custom_providers(app, &providers)
}

pub fn delete_custom_provider(app: &AppHandle, id: &str) -> Result<(), String> {
    let mut providers = read_custom_providers(app)?;
    providers.retain(|p| p.id != id);
    write_custom_providers(app, &providers)
}
