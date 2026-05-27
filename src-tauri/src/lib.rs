mod providers;
mod storage;
mod tray;

use providers::{
    configurable::ConfigurableProvider, deepseek::DeepSeekProvider, xiaomi::XiaomiProvider,
    BalanceInfo, BalanceProvider, Registry,
};
use storage::{file_store, keyring_store};

#[tauri::command]
async fn fetch_balance(
    state: tauri::State<'_, Registry>,
    provider: String,
    api_key: String,
) -> Result<BalanceInfo, String> {
    let provider_impl = state
        .get(&provider)
        .ok_or_else(|| format!("Provider not found: {provider}"))?;

    provider_impl.fetch_balance(&api_key).await
}

#[tauri::command]
async fn fetch_custom_balance(
    endpoint: String,
    api_key: String,
) -> Result<BalanceInfo, String> {
    if endpoint.trim().is_empty() {
        return Err("Endpoint 不能为空".to_string());
    }
    let provider = ConfigurableProvider::new("custom", &endpoint);
    provider.fetch_balance(&api_key).await
}

#[tauri::command]
fn save_key(app: tauri::AppHandle, provider: String, api_key: String) -> Result<(), String> {
    let keyring_result = keyring_store::save_api_key("api_meter", &provider, &api_key);
    let file_result = file_store::save_api_key(&app, &provider, &api_key);

    match (keyring_result, file_result) {
        (_, Ok(())) => Ok(()),
        (Ok(()), Err(_)) => Ok(()),
        (Err(keyring_error), Err(file_error)) => Err(format!(
            "保存 API Key 失败。系统密钥链: {keyring_error}; 本地配置: {file_error}"
        )),
    }
}

#[tauri::command]
fn load_key(app: tauri::AppHandle, provider: String) -> Result<String, String> {
    match keyring_store::get_api_key("api_meter", &provider) {
        Ok(key) if !key.is_empty() => Ok(key),
        Ok(_) => file_store::get_api_key(&app, &provider),
        Err(_) => file_store::get_api_key(&app, &provider),
    }
}

#[tauri::command]
fn delete_key(app: tauri::AppHandle, provider: String) -> Result<(), String> {
    let keyring_result = keyring_store::delete_api_key("api_meter", &provider);
    let file_result = file_store::delete_api_key(&app, &provider);
    let _ = file_store::delete_balance(&app, &provider);

    match (keyring_result, file_result) {
        (_, Ok(())) => Ok(()),
        (Ok(()), Err(_)) => Ok(()),
        (Err(keyring_error), Err(file_error)) => Err(format!(
            "清除 API Key 失败。系统密钥链: {keyring_error}; 本地配置: {file_error}"
        )),
    }
}

#[tauri::command]
fn save_balance_cache(
    app: tauri::AppHandle,
    provider: String,
    balance: BalanceInfo,
) -> Result<(), String> {
    file_store::save_balance(&app, &provider, &balance)
}

#[tauri::command]
fn load_balance_cache(
    app: tauri::AppHandle,
    provider: String,
) -> Result<Option<BalanceInfo>, String> {
    file_store::get_balance(&app, &provider)
}

#[tauri::command]
fn load_custom_providers(
    app: tauri::AppHandle,
) -> Result<Vec<file_store::CustomProviderConfig>, String> {
    file_store::load_custom_providers(&app)
}

#[tauri::command]
fn save_custom_provider(
    app: tauri::AppHandle,
    config: file_store::CustomProviderConfig,
) -> Result<(), String> {
    file_store::save_custom_provider(&app, &config)
}

#[tauri::command]
fn delete_custom_provider(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let _ = file_store::delete_balance(&app, &id);
    file_store::delete_custom_provider(&app, &id)
}

pub fn run() {
    let mut registry = Registry::new();
    // Built-in providers
    registry.register(Box::new(DeepSeekProvider));
    registry.register(Box::new(XiaomiProvider));
    registry.register(Box::new(ConfigurableProvider::new(
        "kimi",
        "https://api.moonshot.cn/v1/users/me/balance",
    )));
    registry.register(Box::new(ConfigurableProvider::new(
        "siliconflow",
        "https://api.siliconflow.cn/v1/user/info",
    )));
    registry.register(Box::new(ConfigurableProvider::new(
        "qwen",
        "https://dashscope.aliyuncs.com/api/v1/user/balance",
    )));
    registry.register(Box::new(ConfigurableProvider::new(
        "baichuan",
        "https://api.baichuan-ai.com/v1/balance",
    )));

    tauri::Builder::default()
        .manage(registry)
        .invoke_handler(tauri::generate_handler![
            fetch_balance,
            fetch_custom_balance,
            save_key,
            load_key,
            delete_key,
            save_balance_cache,
            load_balance_cache,
            load_custom_providers,
            save_custom_provider,
            delete_custom_provider
        ])
        .setup(|app| {
            tray::create_tray(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running API-Meter");
}
