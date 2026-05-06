#[derive(Debug, thiserror::Error)]
pub enum BatchError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("invalid target month: year={year}, month={month}")]
    InvalidTargetMonth { year: i32, month: u32 },
}

pub type Result<T> = std::result::Result<T, BatchError>;
