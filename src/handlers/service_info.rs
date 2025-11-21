use axum::{extract::State, Json};
use crate::state::AppState;
use crate::models::service::{ServiceConfig, DrsStats};

#[axum::debug_handler]
pub async fn get_service_info(
    State(state): State<AppState>
) -> Json<ServiceConfig> {
    let service_info = state.config.service.clone();

    // Get live statistics from database
    // if let Ok(stats) = get_drs_stats(&state).await {
    //     service_info.drs.stats = Some(stats);
    // }
    
    Json(service_info)
}

// async fn get_drs_stats(state: &AppState) -> Result<DrsStats, sqlx::Error> {
//     let row = sqlx::query!(
//         r#"
//         SELECT 
//             COUNT(*) as object_count,
//             COALESCE(SUM(size), 0) as total_size
//         FROM drs_objects
//         "#
//     )
//     .fetch_one(&state.db)
//     .await?;

//     Ok(DrsStats {
//         object_count: Some(row.object_count.unwrap_or(0)),
//         total_object_size: Some(row.total_size.unwrap_or(0)),
//     })
// }