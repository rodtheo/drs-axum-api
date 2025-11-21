use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct ServiceConfig {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub environment: String,
    #[serde(rename = "contactUrl")]
    pub contact_url: String,
    #[serde(rename = "documentationUrl")]
    pub documentation_url: String,
    pub url: String,
    #[serde(rename = "type")]
    pub service_type: ServiceType,
    pub organization: Organization,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt")]  
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct ServiceType {
    pub group: String,
    pub artifact: String,
    pub version: String,
}

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct DrsConfig {
    #[serde(rename = "maxBulkRequestLength")]
    pub max_bulk_request_length: i32,
    pub stats: DrsStats,
}

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct DrsStats {
    #[serde(rename = "objectCount")]
    pub object_count: Option<i64>,
    #[serde(rename = "totalObjectSize")]
    pub total_object_size: Option<i64>,
}