use sqlx::PgPool;
use crate::config::{Settings, get_configuration};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Settings,
}

impl AppState {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        let db = PgPool::connect(database_url).await?;

        let config = get_configuration()
            .expect("Failed to load configuration");

        // Run migrations automatically
        // sqlx::migrate!("./migrations").run(&db).await?;
        
        Ok(Self { 
            db,
            config,
        })
    }
}