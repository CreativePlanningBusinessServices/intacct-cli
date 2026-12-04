use std::path::Path;

use serde_json::{Value, json};

use crate::config::Config;
use crate::error::CliError;

const VALID_KEYS: [&str; 2] = ["default_account", "cache_ttl_hours"];
const DEFAULT_CACHE_TTL_HOURS: u64 = 24;
const MAX_CACHE_TTL_HOURS: u64 = 8760;

/// Returns the effective value of `key`, or of every key when none is given.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be loaded or `key` is not a valid key.
pub fn get(config_path: &Path, key: Option<&str>) -> Result<Value, CliError> {
    let config = Config::load(config_path)?;
    match key {
        None => Ok(json!({
            "default_account": config.default_account,
            "cache_ttl_hours": effective_cache_ttl_hours(&config),
        })),
        Some("default_account") => Ok(json!({"default_account": config.default_account})),
        Some("cache_ttl_hours") => {
            Ok(json!({"cache_ttl_hours": effective_cache_ttl_hours(&config)}))
        }
        Some(unknown_key) => Err(unknown_key_error(unknown_key)),
    }
}

/// Sets `key` to `value` and saves the config.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be loaded or saved, `key` is not a valid key,
/// or `value` is not valid for it (an unknown alias, or a TTL that is not a whole number of hours
/// within range).
pub fn set(config_path: &Path, key: &str, value: &str) -> Result<Value, CliError> {
    let mut config = Config::load(config_path)?;
    let result = match key {
        "default_account" => {
            if !config.accounts.contains_key(value) {
                return Err(CliError::Usage(format!(
                    "unknown account alias '{value}'; run `intacct-cli account list`"
                )));
            }
            config.default_account = Some(value.to_string());
            json!({"default_account": value})
        }
        "cache_ttl_hours" => {
            let hours: u64 = value.parse().map_err(|_| {
                CliError::Usage(format!(
                    "cache_ttl_hours must be a non-negative integer, got '{value}'"
                ))
            })?;
            if hours > MAX_CACHE_TTL_HOURS {
                return Err(CliError::Usage(format!(
                    "cache_ttl_hours must be between 0 and {MAX_CACHE_TTL_HOURS}"
                )));
            }
            config.cache_ttl_hours = Some(hours);
            json!({"cache_ttl_hours": hours})
        }
        unknown_key => return Err(unknown_key_error(unknown_key)),
    };
    config.save(config_path)?;
    Ok(result)
}

fn effective_cache_ttl_hours(config: &Config) -> u64 {
    config.cache_ttl_hours.unwrap_or(DEFAULT_CACHE_TTL_HOURS)
}

fn unknown_key_error(key: &str) -> CliError {
    CliError::Usage(format!(
        "unknown config key '{key}'; valid keys are: {}",
        VALID_KEYS.join(", ")
    ))
}
