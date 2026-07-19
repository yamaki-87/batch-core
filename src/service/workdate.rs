use std::sync::Arc;

use chrono::{Datelike, NaiveDate};

use crate::{
    consts,
    dto::batch_process_target::{
        InsertBatchProcessTarget, ResolveBatchProcessTarget, UpdateBatchProcessTarget,
        WhereBatchProcessTarget,
    },
    error::{BatchError, Result},
    repo::batch_process_target::BatchProcessTargetRepo,
    utils::date,
};

static MONTH_FIRST_DAY: [u32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

pub fn resolve_base_date_month_batch() -> NaiveDate {
    let now = date::get_local_now_with_native();
    let days = now.day();
    if MONTH_FIRST_DAY.contains(&days) {
        now.checked_sub_months(date::ONE_MONTH)
            .expect("checked sub months failed")
            .date()
    } else {
        now.date()
    }
}

pub struct WorkdateService<R>
where
    R: BatchProcessTargetRepo,
{
    repo: Arc<R>,
    base_date: NaiveDate,
}

impl<R> WorkdateService<R>
where
    R: BatchProcessTargetRepo,
{
    pub fn new(repo: Arc<R>, base_date: NaiveDate) -> Self {
        Self { repo, base_date }
    }

    pub fn base_date(&self) -> &NaiveDate {
        &self.base_date
    }

    pub fn repo(&self) -> &R {
        &self.repo
    }
    pub async fn resolve_batch_process_target(
        &mut self,
        job_name: &str,
    ) -> Result<ResolveBatchProcessTarget> {
        let year = self.base_date.year();
        let month = self.base_date.month() as i32;
        match self
            .repo
            .find_by_name_and_year_and_month(WhereBatchProcessTarget::new(job_name, year, month))
            .await?
        {
            Some(target) => {
                self.base_date = Self::first_day_of_target_month(
                    target.target_year,
                    target.target_month as u32,
                )?;

                Ok(target.into())
            }
            None => {
                let target = InsertBatchProcessTarget::new(
                    job_name,
                    year,
                    month,
                    consts::BatchStatus::Running,
                    date::get_local_now_with_native(),
                );
                self.repo.save(target.clone()).await?;
                Ok(target.into())
            }
        }
    }

    pub async fn mark_as_success(&self, job_name: &str) -> Result<u64> {
        let where_dto = WhereBatchProcessTarget::new(
            job_name,
            self.base_date.year(),
            self.base_date.month() as i32,
        );
        let update_dto = UpdateBatchProcessTarget {
            status: consts::BatchStatus::Succeeded,
            finished_at: date::get_local_now_with_native(),
            error_message: None,
        };
        Ok(self
            .repo()
            .update_mark_as_success(where_dto, update_dto)
            .await?)
    }

    fn first_day_of_target_month(year: i32, month: u32) -> Result<NaiveDate> {
        NaiveDate::from_ymd_opt(year, month, 1)
            .ok_or_else(|| BatchError::InvalidTargetMonth { year, month })
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::entity::batch_process_target::*;
    use crate::error::*;
    use std::sync::Mutex;

    /**
     * ライフタイム問題を避けるためのテスト用DTO
     */
    #[derive(Debug, Clone, PartialEq)]
    pub struct InsertBatchProcessTargetOwned {
        pub job_name: String,
        pub target_year: i32,
        pub target_month: i32,
        pub status: consts::BatchStatus,
    }

    impl From<InsertBatchProcessTarget<'_>> for InsertBatchProcessTargetOwned {
        fn from(value: InsertBatchProcessTarget<'_>) -> Self {
            Self {
                job_name: value.job_name.to_string(),
                target_year: value.target_year,
                target_month: value.target_month,
                status: value.status,
            }
        }
    }

    /**
     * ライフタイム問題を避けるためのテスト用DTO
     */
    #[derive(Debug, Clone, PartialEq)]
    pub struct WhereBatchProcessTargetOwned {
        pub job_name: String,
        pub target_year: i32,
        pub target_month: i32,
    }
    impl From<WhereBatchProcessTarget<'_>> for WhereBatchProcessTargetOwned {
        fn from(value: WhereBatchProcessTarget<'_>) -> Self {
            Self {
                job_name: value.job_name.to_string(),
                target_year: value.target_year,
                target_month: value.target_month,
            }
        }
    }

    /**
     * テスト用のDBマッパー
     */
    pub struct InMemoryBatchProcessTargetRepo {
        select_result: Option<BatchProcessTarget>,
        insert: Mutex<Option<InsertBatchProcessTargetOwned>>,
        where_dto: Mutex<Option<WhereBatchProcessTargetOwned>>,
        update_dto: Mutex<Option<UpdateBatchProcessTarget>>,
    }

    impl InMemoryBatchProcessTargetRepo {
        pub fn empty() -> Self {
            Self {
                select_result: None,
                insert: Mutex::new(None),
                where_dto: Mutex::new(None),
                update_dto: Mutex::new(None),
            }
        }

        pub fn new_with_select_result(result: Option<BatchProcessTarget>) -> Self {
            Self {
                select_result: result,
                insert: Mutex::new(None),
                where_dto: Mutex::new(None),
                update_dto: Mutex::new(None),
            }
        }

        pub fn where_dto(&self) -> Option<WhereBatchProcessTargetOwned> {
            self.where_dto.lock().unwrap().clone()
        }

        pub fn update_dto(&self) -> Option<UpdateBatchProcessTarget> {
            self.update_dto.lock().unwrap().clone()
        }
    }

    impl BatchProcessTargetRepo for InMemoryBatchProcessTargetRepo {
        async fn save(&self, target: InsertBatchProcessTarget<'_>) -> Result<()> {
            {
                *self.insert.lock().unwrap() = Some(target.into());
            }
            Ok(())
        }

        async fn find_by_name_and_year_and_month(
            &self,
            where_dto: WhereBatchProcessTarget<'_>,
        ) -> Result<Option<crate::entity::batch_process_target::BatchProcessTarget>> {
            {
                *self.where_dto.lock().unwrap() = Some(where_dto.into());
            }
            Ok(self.select_result.clone())
        }

        async fn update_mark_as_success(
            &self,
            where_dto: WhereBatchProcessTarget<'_>,
            update_dto: UpdateBatchProcessTarget,
        ) -> Result<u64> {
            {
                *self.where_dto.lock().unwrap() = Some(where_dto.into());
                *self.update_dto.lock().unwrap() = Some(update_dto);
            }
            Ok(1)
        }
    }

    fn create_native_date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("naivedate fail")
    }

    const TEST_JOB: &str = "TestJob";

    #[tokio::test]
    async fn prepare_creates_running_targets_when_not_exists() {
        let repo = Arc::new(InMemoryBatchProcessTargetRepo::empty());

        let base_date = create_native_date(2026, 5, 1);
        let mut service = WorkdateService::new(repo.clone(), base_date);

        let result = service.resolve_batch_process_target(TEST_JOB).await;
        let dto = result.unwrap();
        assert_eq!(dto.job_name, TEST_JOB);
        assert_eq!(dto.target_year, 2026);
        assert_eq!(dto.target_month, 5);
        assert_eq!(dto.status, consts::BatchStatus::Running);
    }

    #[tokio::test]
    async fn prepare_resolves_existing_target_when_exists() {
        let select_result = BatchProcessTarget {
            id: 1,
            job_name: TEST_JOB.to_string(),
            target_year: 2027,
            target_month: 8,
            status: consts::BatchStatus::Succeeded.as_i16(),
            started_at: None,
            finished_at: None,
            error_message: None,
        };
        let repo = Arc::new(InMemoryBatchProcessTargetRepo::new_with_select_result(
            Some(select_result),
        ));

        let base_date = create_native_date(2026, 5, 1);
        let mut service = WorkdateService::new(repo.clone(), base_date);

        let result = service.resolve_batch_process_target(TEST_JOB).await;
        let dto = result.unwrap();
        //戻り値確認
        assert_eq!(dto.job_name, TEST_JOB);
        assert_eq!(dto.target_year, 2027);
        assert_eq!(dto.target_month, 8);
        assert_eq!(dto.status, consts::BatchStatus::Succeeded);

        //where条件確認
        let where_dto = repo.where_dto().unwrap();
        assert_eq!(where_dto.job_name, TEST_JOB);
        assert_eq!(where_dto.target_year, 2026);
        assert_eq!(where_dto.target_month, 5);
    }

    #[tokio::test]
    async fn prepare_resolves_existing_target_when_exists_with_error() {
        let select_result = BatchProcessTarget {
            id: 1,
            job_name: TEST_JOB.to_string(),
            target_year: 2027,
            target_month: 100,
            status: consts::BatchStatus::Succeeded.as_i16(),
            started_at: None,
            finished_at: None,
            error_message: None,
        };
        let repo = Arc::new(InMemoryBatchProcessTargetRepo::new_with_select_result(
            Some(select_result),
        ));

        let base_date = create_native_date(2026, 5, 1);
        let mut service = WorkdateService::new(repo.clone(), base_date);

        let result = service.resolve_batch_process_target(TEST_JOB).await;
        match result {
            Ok(v) => {
                panic!("unexpected value: {:?}", v);
            }
            Err(e) => match e {
                // 2027年100月は存在しないので、InvalidTargetMonthエラーが発生する
                BatchError::InvalidTargetMonth { year, month } => {
                    assert_eq!(year, 2027);
                    assert_eq!(month, 100);
                }
                _ => {
                    panic!("unexpected error: {:?}", e);
                }
            },
        }
    }

    #[tokio::test]
    async fn update_mark_as_sucess() {
        let now = chrono::Local::now().naive_local();
        let repo = Arc::new(InMemoryBatchProcessTargetRepo::empty());

        let base_date = create_native_date(2026, 5, 1);
        let service = WorkdateService::new(repo.clone(), base_date);

        let result = service.mark_as_success(TEST_JOB).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1);

        let where_dto = repo.where_dto().expect("wheredto must exist");

        assert_eq!(where_dto.job_name, TEST_JOB.to_string());
        assert_eq!(where_dto.target_year, 2026);
        assert_eq!(where_dto.target_month, 5);

        let update_dto = repo.update_dto().expect("updatedto must exist");
        assert_eq!(update_dto.status, consts::BatchStatus::Succeeded);
        assert_eq!(update_dto.finished_at.year(), now.year());
        assert_eq!(update_dto.finished_at.month(), now.month());
        assert!(update_dto.error_message.is_none());
    }
}
