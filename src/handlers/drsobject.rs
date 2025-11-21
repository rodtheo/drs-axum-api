use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};

use crate::state::AppState;
use crate::repositories::drsobject_repository::CreateDrsObjectRequest;

use crate::models::drsobject::DrsObject;

/// POST /objects/{object_id}
/// Register a new DRS object
pub async fn create_drs_object(
    State(state): State<AppState>,
    Json(mut request): Json<CreateDrsObjectRequest>,
) -> Result<Json<DrsObject>, StatusCode> {
    // Parse and validate object_id as UUID
    // let parsed_id = Uuid::parse_str(&object_id)
    //     .map_err(|_| AppError::BadRequest("Invalid UUID format".to_string()))?;
    
    // // Ensure self_uri matches the object_id
    // if !request.self_uri.ends_with(&object_id) {
    //     return Err(AppError::BadRequest(
    //         "self_uri must contain the provided object_id".to_string()
    //     ));
    // }
    
    // Create the DRS object
    let drs_object = state.drs_object_repository.create(&request).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(drs_object))
}