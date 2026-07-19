use crate::error::Result;
use sqlx::{PgPool, Postgres, postgres::PgPoolOptions};
#[derive(Clone)]
pub struct DbPostgres {
    pool: PgPool,
}

impl DbPostgres {
    const MAX_CONNECTIONS: u32 = 5;
    pub async fn connect<S: AsRef<str>>(database_url: S, max_conn: u32) -> Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(max_conn)
            .connect(database_url.as_ref())
            .await?;
        Ok(Self { pool })
    }

    pub async fn connect_with_dafault_max_connections<S: AsRef<str>>(
        database_url: S,
    ) -> Result<Self> {
        Ok(Self::connect(database_url, Self::MAX_CONNECTIONS).await?)
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn begin(&self) -> Result<sqlx::Transaction<'_, Postgres>> {
        Ok(self.pool().begin().await?)
    }
}
