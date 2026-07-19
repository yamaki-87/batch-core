use std::{ops::Deref, sync::LazyLock};

use chrono::{Datelike, FixedOffset, NaiveDate, NaiveDateTime};

static JST: LazyLock<FixedOffset> =
    LazyLock::new(|| FixedOffset::east_opt(9 * 3600).expect("jst時間生成　失敗"));

const YYYY_MM_DD: &str = "%Y%m%d";
static MONTH_FIRST_DAY: [u32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
pub const ONE_MONTH: chrono::Months = chrono::Months::new(1);

pub fn get_jst() -> &'static FixedOffset {
    &JST
}

pub fn get_local_now_with_native() -> WorkDate {
    chrono::Local::now().naive_local().date().into()
}
pub fn get_local_now_with_native_datetime() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}

pub struct WorkDate(NaiveDate);
impl Deref for WorkDate {
    type Target = NaiveDate;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<NaiveDate> for WorkDate {
    fn from(value: NaiveDate) -> Self {
        Self(value)
    }
}

impl WorkDate {
    pub fn yyyy_mm_dd(&self) -> String {
        self.format(YYYY_MM_DD).to_string()
    }

    pub fn resolve_base_date_month_batch() -> Self {
        let now = get_local_now_with_native();
        let days = now.day();
        if MONTH_FIRST_DAY.contains(&days) {
            now.checked_sub_months(ONE_MONTH)
                .expect("checked sub months failed")
                .into()
        } else {
            now.into()
        }
    }
}
