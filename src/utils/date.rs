use std::sync::LazyLock;

use chrono::{FixedOffset, NaiveDateTime};

static JST: LazyLock<FixedOffset> =
    LazyLock::new(|| FixedOffset::east_opt(9 * 3600).expect("jst時間生成　失敗"));

const YYYY_MM_DD: &str = "%Y%m%d";
pub const ONE_MONTH: chrono::Months = chrono::Months::new(1);

pub fn get_jst() -> &'static FixedOffset {
    &JST
}

pub fn get_local_now_with_native() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}

pub fn get_local_now_with_fmt_yyyy_mm_dd() -> String {
    get_local_now_with_native().format(YYYY_MM_DD).to_string()
}
