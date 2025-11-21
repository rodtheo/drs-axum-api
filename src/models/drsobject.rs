use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct DrsObject {
    pub id: Uuid,
    pub self_uri: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub size: i64,
    pub mime_type: Option<String>,
    pub version: Option<String>,
    pub created_time: DateTime<Utc>,
    pub updated_time: DateTime<Utc>,
    pub aliases: Option<Vec<String>>,
    
    // Storage backend info
    pub storage_backend: String,
    pub storage_path: String,
    
    // Related data (loaded separately)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[sqlx(skip)]
    pub checksums: Vec<DrsChecksum>,
    
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[sqlx(skip)]
    pub access_methods: Vec<DrsAccessMethod>,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct DrsChecksum {
    pub drs_object_id: Uuid,
    pub hash_type: String,
    pub checksum: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct DrsAccessMethod {
    pub id: Uuid,
    pub drs_object_id: Uuid,
    pub access_type: String,
    pub access_id: Option<String>,
    pub direct_url: Option<String>,
    pub region: Option<String>,
    pub cloud: Option<String>,
    pub available: Option<bool>,
}