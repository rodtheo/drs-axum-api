use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::models::drsobject::{DrsObject, DrsChecksum, DrsAccessMethod};
// use async_trait::async_trait;

#[derive(Clone)]
pub struct DrsObjectRepository {
    db: PgPool,
}

impl DrsObjectRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

// Input structs for creation
#[derive(Debug, Clone, Deserialize)]
pub struct CreateDrsObjectRequest {
    pub self_uri: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub size: i64,
    pub mime_type: Option<String>,
    pub version: Option<String>,
    pub aliases: Option<Vec<String>>,
    pub storage_backend: String,
    pub storage_path: String,
    pub checksums: Vec<CreateChecksum>,
    pub access_methods: Vec<CreateAccessMethod>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateChecksum {
    pub hash_type: String,
    pub checksum: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateAccessMethod {
    pub access_type: String,
    pub access_id: Option<String>,
    pub direct_url: Option<String>,
    pub region: Option<String>,
    pub cloud: Option<String>,
    pub available: Option<bool>,
}

// #[async_trait]
impl DrsObjectRepository {
    async fn create(&self, request: CreateDrsObjectRequest) -> Result<DrsObject, sqlx::Error> {
        
        // 1. Insert main DRS object
        
        let drs_object = sqlx::query_as::<_, DrsObject>(
            r#"
            INSERT INTO drs_objects (self_uri, name, description, size, mime_type, version,
                                     aliases, storage_backend, storage_path)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING id, self_uri, name, description, size, mime_type, version,
                      created_time, updated_time, aliases, storage_backend, storage_path
            "#)
            .bind(request.self_uri)
            .bind(request.name)
            .bind(request.description)
            .bind(request.size)
            .bind(request.mime_type)
            .bind(request.version)
            .bind(&request.aliases)
            .bind(request.storage_backend)
            .bind(request.storage_path)
            .fetch_one(&self.db)
            .await?;

        // 2. Insert checksums
        for checksum in &request.checksums {

            let _ = sqlx::query_as::<_, DrsChecksum>(
                r#"
                INSERT INTO drs_checksums (drs_object_id, hash_type, checksum)
                VALUES ($1, $2, $3)
                RETURNING drs_object_id, hash_type, checksum
                "#)
                .bind(drs_object.id)
                .bind(checksum.hash_type.clone())
                .bind(checksum.checksum.clone())
                .fetch_one(&self.db)
                .await?;
        }

        // 3. Insert access methods
        for access_method in &request.access_methods {
            let _ = sqlx::query_as::<_, DrsAccessMethod>(
                r#"
                INSERT INTO drs_access_methods (drs_object_id, access_type, access_id, direct_url, region, cloud, available)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                RETURNING id, drs_object_id, access_type, access_id, direct_url, region, cloud, available
                "#)
                .bind(drs_object.id)
                .bind(access_method.access_type.clone())
                .bind(access_method.access_id.clone())
                .bind(access_method.direct_url.clone())
                .bind(access_method.region.clone())
                .bind(access_method.cloud.clone())
                .bind(access_method.available.unwrap_or(true))
                .fetch_one(&self.db)
                .await?;
        }

        Ok(drs_object)
    }

}