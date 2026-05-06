use chrono::NaiveDateTime;

use crate::consts;

#[derive(Debug, Clone)]
pub struct WhereBatchProcessTarget<'a> {
    pub job_name: &'a str,
    pub target_year: i32,
    pub target_month: i32,
}

impl<'a> WhereBatchProcessTarget<'a> {
    pub fn new(job_name: &'a str, target_year: i32, target_month: i32) -> Self {
        Self {
            job_name,
            target_year,
            target_month,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResolveBatchProcessTarget {
    pub job_name: String,
    pub target_year: i32,
    pub target_month: i32,
    pub status: consts::BatchStatus,
}

impl ResolveBatchProcessTarget {
    pub fn new(
        job_name: String,
        target_year: i32,
        target_month: i32,
        status: consts::BatchStatus,
    ) -> Self {
        Self {
            job_name,
            target_year,
            target_month,
            status,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InsertBatchProcessTarget<'a> {
    pub job_name: &'a str,
    pub target_year: i32,
    pub target_month: i32,
    pub status: consts::BatchStatus,
    pub started_at: NaiveDateTime,
}

impl<'a> InsertBatchProcessTarget<'a> {
    pub fn new(
        job_name: &'a str,
        target_year: i32,
        target_month: i32,
        status: consts::BatchStatus,
        started_at: NaiveDateTime,
    ) -> Self {
        Self {
            job_name,
            target_year,
            target_month,
            status,
            started_at,
        }
    }
}

impl<'a> Into<ResolveBatchProcessTarget> for InsertBatchProcessTarget<'a> {
    fn into(self) -> ResolveBatchProcessTarget {
        ResolveBatchProcessTarget::new(
            self.job_name.to_string(),
            self.target_year,
            self.target_month,
            self.status,
        )
    }
}

#[derive(Debug, Clone)]
pub struct UpdateBatchProcessTarget {
    pub status: consts::BatchStatus,
    pub finished_at: NaiveDateTime,
    pub error_message: Option<String>,
}

impl UpdateBatchProcessTarget {
    pub fn new(
        status: consts::BatchStatus,
        finished_at: NaiveDateTime,
        error_message: Option<String>,
    ) -> Self {
        Self {
            status,
            finished_at,
            error_message,
        }
    }
}
