use std::env;
use chrono::{DateTime, Utc};
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use config::{Config, ConfigError, Environment, File};
use crate::models::service::{ServiceConfig, DrsConfig};

/// Main configuration structure that matches config.yaml
#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct Settings {
    pub service: ServiceConfig,
    pub drs: DrsConfig,
}

/// Generate current timestamp for updated_at field
pub fn current_timestamp() -> DateTime<Utc> {
    Utc::now()
}

pub fn get_configuration() -> Result<Settings, config::ConfigError> {
    let settings = config::Config::builder()
        .add_source(config::File::with_name("configs/base"))
        .build()?;

    settings.try_deserialize::<Settings>()
}