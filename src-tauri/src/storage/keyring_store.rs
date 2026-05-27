use keyring::{Entry, Error};

pub fn save_api_key(service: &str, username: &str, key: &str) -> Result<(), String> {
    let entry = Entry::new(service, username).map_err(|error| error.to_string())?;
    entry.set_password(key).map_err(|error| error.to_string())
}

pub fn get_api_key(service: &str, username: &str) -> Result<String, String> {
    let entry = Entry::new(service, username).map_err(|error| error.to_string())?;
    match entry.get_password() {
        Ok(key) => Ok(key),
        Err(Error::NoEntry) => Ok(String::new()),
        Err(error) => Err(error.to_string()),
    }
}

pub fn delete_api_key(service: &str, username: &str) -> Result<(), String> {
    let entry = Entry::new(service, username).map_err(|error| error.to_string())?;
    match entry.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}
