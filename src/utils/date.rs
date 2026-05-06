use std::sync::LazyLock;

use chrono::{FixedOffset, NaiveDateTime};

static JST: LazyLock<FixedOffset> =
    LazyLock::new(|| FixedOffset::east_opt(9 * 3600).expect("jst時間生成　失敗"));

pub fn get_jst() -> &'static FixedOffset {
    &JST
}

pub fn get_local_now_with_native() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}
