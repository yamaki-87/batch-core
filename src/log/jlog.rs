use std::sync::OnceLock;

static JOB_NAME: OnceLock<String> = OnceLock::new();

pub fn set_job_name(name: String) {
    JOB_NAME.set(name).expect("Failed to set job name");
}

pub fn get_job_name() -> &'static str {
    JOB_NAME.get().map(|n| n.as_str()).unwrap_or("")
}
#[macro_export]
macro_rules! jerror {
    ($($arg:tt)*) => {{
        ::log::error!("[{}] {}", $crate::jlog::jobname(), format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! jwarn {
    ($($arg:tt)*) => {{
        ::log::warn!("[{}] {}", $crate::jlog::jobname(), format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! jinfo {
    ($($arg:tt)*) => {{
        ::log::info!("[{}] {}", $crate::jlog::jobname(), format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! jdebug {
    ($($arg:tt)*) => {{
        ::log::debug!("[{}] {}", $crate::jlog::jobname(), format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! jtrace {
    ($($arg:tt)*) => {{
        ::log::trace!("[{}] {}", $crate::jlog::jobname(), format_args!($($arg)*));
    }};
}
