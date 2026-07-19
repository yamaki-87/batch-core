use log::LevelFilter;
use simple_logger::SimpleLogger;

pub mod jlog;

pub fn log_init() {
    let log_level = if cfg!(debug_assertions) {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };

    simple_logger_init(log_level);
}

pub enum JLogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl Into<LevelFilter> for JLogLevel {
    fn into(self) -> LevelFilter {
        match self {
            JLogLevel::Debug => LevelFilter::Debug,
            JLogLevel::Info => LevelFilter::Info,
            JLogLevel::Warn => LevelFilter::Warn,
            JLogLevel::Error => LevelFilter::Error,
        }
    }
}

pub fn log_init_with_level(level: JLogLevel) {
    simple_logger_init(level.into());
}

fn simple_logger_init(level: LevelFilter) {
    SimpleLogger::new()
        .with_level(level)
        .with_local_timestamps()
        .init()
        .expect("Failed to initialize logger");
}
