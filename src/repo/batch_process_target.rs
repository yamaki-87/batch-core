use crate::dto::batch_process_target::{
    InsertBatchProcessTarget, UpdateBatchProcessTarget, WhereBatchProcessTarget,
};
use crate::entity::batch_process_target::BatchProcessTarget;
use crate::error::Result;
use crate::repo::db::DbPostgres;

pub trait BatchProcessTargetRepo {
    async fn find_by_name_and_year_and_month(
        &self,
        where_dto: WhereBatchProcessTarget<'_>,
    ) -> Result<Option<BatchProcessTarget>>;
    async fn save(&self, target: InsertBatchProcessTarget<'_>) -> Result<()>;
    async fn update_mark_as_success(
        &self,
        where_dto: WhereBatchProcessTarget<'_>,
        update_dto: UpdateBatchProcessTarget,
    ) -> Result<u64>;
}

#[derive(Clone)]
pub struct SqlxBatchProcessTargetRepo {
    db: DbPostgres,
}

impl SqlxBatchProcessTargetRepo {
    pub fn new(db: DbPostgres) -> Self {
        Self { db }
    }
}

impl BatchProcessTargetRepo for SqlxBatchProcessTargetRepo {
    async fn find_by_name_and_year_and_month(
        &self,
        where_dto: WhereBatchProcessTarget<'_>,
    ) -> Result<Option<BatchProcessTarget>> {
        let row = sqlx::query_as::<_, BatchProcessTarget>(
            r#"
            select
                id,
                job_name,
                target_year,
                target_month,
                status,
                started_at,
                finished_at,
                error_message
            from batch_process_target
            where job_name = $1
              and target_year = $2
              and target_month = $3
            "#,
        )
        .bind(where_dto.job_name)
        .bind(where_dto.target_year)
        .bind(where_dto.target_month)
        .fetch_optional(self.db.pool())
        .await?;

        Ok(row)
    }

    async fn save(&self, target: InsertBatchProcessTarget<'_>) -> Result<()> {
        let mut tx = self.db.begin().await?;
        sqlx::query(
            r"
            INSERT
            INTO batch_process_target(
                job_name
                , target_year
                , target_month
                , status
                , started_at
            )
            VALUES (
                $1
                , $2
                , $3
                , $4
                , $5
            )
            ",
        )
        .bind(target.job_name)
        .bind(target.target_year)
        .bind(target.target_month)
        .bind(target.status.as_i16())
        .bind(target.started_at)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    async fn update_mark_as_success(
        &self,
        where_dto: WhereBatchProcessTarget<'_>,
        update_dto: UpdateBatchProcessTarget,
    ) -> Result<u64> {
        let mut tx = self.db.begin().await?;
        let result = sqlx::query(
            r"
            UPDATE batch_process_target
            SET status = $1, finished_at = $2, error_message = $3
            WHERE job_name = $4 AND target_year = $5 AND target_month = $6
            ",
        )
        .bind(update_dto.status.as_i16())
        .bind(update_dto.finished_at)
        .bind(update_dto.error_message)
        .bind(where_dto.job_name)
        .bind(where_dto.target_year)
        .bind(where_dto.target_month)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(result.rows_affected())
    }
}
