mod common;

use std::sync::Arc;

use batch_core::consts;
use batch_core::dto::batch_process_target::{InsertBatchProcessTarget, WhereBatchProcessTarget};
use batch_core::repo::batch_process_target::{BatchProcessTargetRepo, SqlxBatchProcessTargetRepo};
use batch_core::repo::db::DbPostgres;
use batch_core::service::workdate::WorkdateService;
use batch_core::utils::date;

const JOB_NAME: &str = "TEST_IT_JOB";
#[tokio::test]
#[ignore]
async fn find_by_key_return_row_when_exists() {
    // prepare
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2025;
    let target_month = 10;

    let testdata = InsertBatchProcessTarget::new(
        JOB_NAME,
        target_year,
        target_month,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));
    // act
    let mut service = WorkdateService::new_from_base_date(repo, base_date);
    let result = service
        .resolve_batch_process_target(JOB_NAME)
        .await
        .expect("no failed");

    // assert
    assert_eq!(result.job_name, JOB_NAME);
    assert_eq!(result.target_year, target_year);
    assert_eq!(result.target_month, target_month);
    assert_eq!(result.status, consts::BatchStatus::Pending);

    // clean
    common::after_clean_batch_process_target(&db).await;
}

async fn error_find_by_key_return_row_when_exists_invalid_month() {
    // prepare
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2025;
    let target_month = 1000;

    let testdata = InsertBatchProcessTarget::new(
        JOB_NAME,
        target_year,
        target_month,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));
    // act
    let mut service = WorkdateService::new_from_base_date(repo, base_date);
    let result = service
        .resolve_batch_process_target(JOB_NAME)
        .await
        .expect("no failed");

    // assert
    assert_eq!(result.job_name, JOB_NAME);
    assert_eq!(result.target_year, target_year);
    assert_eq!(result.target_month, target_month);
    assert_eq!(result.status, consts::BatchStatus::Pending);

    // clean
    common::after_clean_batch_process_target(&db).await;
}

#[tokio::test]
#[ignore]
async fn not_found_when_no_data() {
    // prepare
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");

    let target_year = 2025;
    let target_month = 12;
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));

    // act
    let mut service = WorkdateService::new_from_base_date(repo.clone(), base_date);
    let result = service
        .resolve_batch_process_target(JOB_NAME)
        .await
        .expect("no failed");

    // assert
    assert_eq!(result.job_name, JOB_NAME);
    assert_eq!(result.target_year, target_year);
    assert_eq!(result.target_month, target_month);
    assert_eq!(result.status, consts::BatchStatus::Running);

    let where_dto = WhereBatchProcessTarget::new(JOB_NAME, target_year, target_month);
    let select_result = repo
        .find_by_name_and_year_and_month(where_dto)
        .await
        .expect("db比較結果 select処理失敗")
        .expect("insertされているためNoneはありえない");
    assert_eq!(select_result.job_name, JOB_NAME);
    assert_eq!(select_result.target_year, target_year);
    assert_eq!(select_result.target_month, target_month);
    assert_eq!(select_result.status, consts::BatchStatus::Running.as_i16());

    // clean
    common::after_clean_batch_process_target(&db).await;
}

#[tokio::test]
#[ignore]
async fn not_found_when_diff_month() {
    // prepare
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2025;
    let target_month = 12;
    let testdata = InsertBatchProcessTarget::new(
        JOB_NAME,
        target_year,
        11,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));

    // act
    let mut service = WorkdateService::new_from_base_date(repo.clone(), base_date);
    let result = service
        .resolve_batch_process_target(JOB_NAME)
        .await
        .expect("no failed");

    assert_eq!(result.job_name, JOB_NAME);
    assert_eq!(result.target_year, target_year);
    assert_eq!(result.target_month, target_month);
    assert_eq!(result.status, consts::BatchStatus::Running);

    let where_dto = WhereBatchProcessTarget::new(JOB_NAME, target_year, target_month);
    let select_result = repo
        .find_by_name_and_year_and_month(where_dto)
        .await
        .expect("db比較結果 select処理失敗")
        .expect("insertされているためNoneはありえない");
    assert_eq!(select_result.job_name, JOB_NAME);
    assert_eq!(select_result.target_year, target_year);
    assert_eq!(select_result.target_month, target_month);
    assert_eq!(select_result.status, consts::BatchStatus::Running.as_i16());

    // clean
    common::after_clean_batch_process_target(&db).await;
}

#[tokio::test]
#[ignore]
async fn not_found_when_diff_year() {
    // prepare
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2026;
    let target_month = 12;
    let testdata = InsertBatchProcessTarget::new(
        JOB_NAME,
        2025,
        target_month,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));

    // act
    let mut service = WorkdateService::new_from_base_date(repo.clone(), base_date);
    let result = service
        .resolve_batch_process_target(JOB_NAME)
        .await
        .expect("no failed");

    assert_eq!(result.job_name, JOB_NAME);
    assert_eq!(result.target_year, target_year);
    assert_eq!(result.target_month, target_month);
    assert_eq!(result.status, consts::BatchStatus::Running);

    let where_dto = WhereBatchProcessTarget::new(JOB_NAME, target_year, target_month);
    let select_result = repo
        .find_by_name_and_year_and_month(where_dto)
        .await
        .expect("db比較結果 select処理失敗")
        .expect("insertされているためNoneはありえない");
    assert_eq!(select_result.job_name, JOB_NAME);
    assert_eq!(select_result.target_year, target_year);
    assert_eq!(select_result.target_month, target_month);
    assert_eq!(select_result.status, consts::BatchStatus::Running.as_i16());

    // clean
    common::after_clean_batch_process_target(&db).await;
}

#[tokio::test]
#[ignore]
async fn not_found_when_diff_job_name() {
    // prepare
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2026;
    let target_month = 12;

    let job_name_exctcl = "EXCTCL";
    let testdata = InsertBatchProcessTarget::new(
        job_name_exctcl,
        target_year,
        target_month,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));

    // act
    let mut service = WorkdateService::new_from_base_date(repo.clone(), base_date);
    let result = service
        .resolve_batch_process_target(JOB_NAME)
        .await
        .expect("no failed");

    assert_eq!(result.job_name, JOB_NAME);
    assert_eq!(result.target_year, target_year);
    assert_eq!(result.target_month, target_month);
    assert_eq!(result.status, consts::BatchStatus::Running);

    let where_dto = WhereBatchProcessTarget::new(JOB_NAME, target_year, target_month);
    let select_result = repo
        .find_by_name_and_year_and_month(where_dto)
        .await
        .expect("db比較結果 select処理失敗")
        .expect("insertされているためNoneはありえない");
    assert_eq!(select_result.job_name, JOB_NAME);
    assert_eq!(select_result.target_year, target_year);
    assert_eq!(select_result.target_month, target_month);
    assert_eq!(select_result.status, consts::BatchStatus::Running.as_i16());

    // clean
    common::after_clean_batch_process_target(&db).await;
}

#[tokio::test]
#[ignore]
async fn find_by_key_update_with_exists() {
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2026;
    let target_month = 12;

    let testdata = InsertBatchProcessTarget::new(
        JOB_NAME,
        target_year,
        target_month,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));

    // act
    let service = WorkdateService::new_from_base_date(repo.clone(), base_date);
    let result = service.mark_as_success(JOB_NAME).await.expect("no failed");

    assert_eq!(result, 1);

    let where_dto = WhereBatchProcessTarget::new(JOB_NAME, target_year, target_month);
    let select_result = repo
        .find_by_name_and_year_and_month(where_dto)
        .await
        .expect("db比較結果 select処理失敗")
        .expect("insertされているためNoneはありえない");
    assert_eq!(select_result.job_name, JOB_NAME);
    assert_eq!(select_result.target_year, target_year);
    assert_eq!(select_result.target_month, target_month);
    assert_eq!(
        select_result.status,
        consts::BatchStatus::Succeeded.as_i16()
    );

    // clean
    common::after_clean_batch_process_target(&db).await;
}

#[tokio::test]
#[ignore]
async fn find_by_key_no_update_with_diff_month() {
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2026;
    let target_month = 12;

    let testdata = InsertBatchProcessTarget::new(
        JOB_NAME,
        target_year,
        1,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));

    // act
    let service = WorkdateService::new_from_base_date(repo.clone(), base_date);
    let result = service.mark_as_success(JOB_NAME).await.expect("no failed");

    assert_eq!(result, 0);

    // clean
    common::after_clean_batch_process_target(&db).await;
}

#[tokio::test]
#[ignore]
async fn find_by_key_no_update_with_diff_year() {
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2026;
    let target_month = 12;

    let testdata = InsertBatchProcessTarget::new(
        JOB_NAME,
        2027,
        target_month,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));

    // act
    let service = WorkdateService::new_from_base_date(repo.clone(), base_date);
    let result = service.mark_as_success(JOB_NAME).await.expect("no failed");

    assert_eq!(result, 0);

    // clean
    common::after_clean_batch_process_target(&db).await;
}

#[tokio::test]
#[ignore]
async fn find_by_key_no_update_with_diff_job_name() {
    common::setup();
    let database_url = common::database_url();
    let db = DbPostgres::connect_with_dafault_max_connections(database_url)
        .await
        .expect("DB初期化失敗");
    // dbを0件状態で実施
    common::after_clean_batch_process_target(&db).await;

    let target_year = 2026;
    let target_month = 12;

    let test_job = "AAA";
    let testdata = InsertBatchProcessTarget::new(
        test_job,
        target_year,
        target_month,
        consts::BatchStatus::Pending,
        date::get_local_now_with_native_datetime(),
    );
    common::prepareinsert_batch_target_process(&db, testdata).await;

    let base_date = common::create_native_date(target_year, target_month as u32, 1);
    let repo = Arc::new(SqlxBatchProcessTargetRepo::new(db.clone()));

    // act
    let service = WorkdateService::new_from_base_date(repo.clone(), base_date);
    let result = service.mark_as_success(JOB_NAME).await.expect("no failed");

    assert_eq!(result, 0);

    // clean
    common::after_clean_batch_process_target(&db).await;
}
