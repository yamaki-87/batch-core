use chrono::NaiveDateTime;
use sqlx::FromRow;

use crate::{consts, dto::batch_process_target::ResolveBatchProcessTarget};

#[derive(Debug, FromRow, Clone)]
pub struct BatchProcessTarget {
    pub id: i64,
    pub job_name: String,
    pub target_year: i32,
    pub target_month: i32,
    pub status: i16,
    pub started_at: Option<NaiveDateTime>,
    pub finished_at: Option<NaiveDateTime>,
    pub error_message: Option<String>,
}

impl Into<ResolveBatchProcessTarget> for BatchProcessTarget {
    fn into(self) -> ResolveBatchProcessTarget {
        ResolveBatchProcessTarget::new(
            self.job_name,
            self.target_year,
            self.target_month,
            consts::BatchStatus::from_i16(self.status),
        )
    }
}
