//! `log` crate 기반 로거 백엔드.
//!
//! 코어는 출력 대상을 알지 못한다. 실제 출력은 `LogSink` 구현체가 담당하며,
//! WASM 환경에서는 JS 콜백(VS Code OutputChannel)으로, 네이티브 환경에서는
//! 표준 에러 등으로 전달된다.

use log::{Level, LevelFilter, Log, Metadata, Record};
use thiserror::Error;

/// 로그 레코드를 실제 출력 대상으로 전달하는 인터페이스.
pub trait LogSink: Send + Sync {
    fn write(&self, level: Level, target: &str, message: &str);
}

#[derive(Debug, Error)]
pub enum LoggerError {
    #[error("logger is already initialized")]
    AlreadyInitialized,
}

/// `LogSink` 로 레코드를 전달하는 `log::Log` 구현체.
pub struct SinkLogger<S: LogSink> {
    sink: S,
    max_level: LevelFilter,
}

impl<S: LogSink> SinkLogger<S> {
    pub fn new(sink: S, max_level: LevelFilter) -> Self {
        Self { sink, max_level }
    }
}

impl<S: LogSink> Log for SinkLogger<S> {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.max_level
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata())
        {
            return;
        }
        let message = record.args().to_string();
        self.sink.write(record.level(), record.target(), &message);
    }

    fn flush(&self) {}
}

/// 전역 로거를 초기화한다. 프로세스(또는 WASM 인스턴스)당 한 번만 호출할 수 있다.
pub fn init_with_sink<S: LogSink + 'static>(sink: S, max_level: LevelFilter) -> Result<(), LoggerError> {
    log::set_boxed_logger(Box::new(SinkLogger::new(sink, max_level))).map_err(|_| LoggerError::AlreadyInitialized)?;
    log::set_max_level(max_level);
    Ok(())
}

/// 외부(JS 등)에서 전달된 레벨 문자열을 `LevelFilter` 로 변환한다.
/// 알 수 없는 값은 `None` 을 반환한다.
pub fn parse_level_filter(value: &str) -> Option<LevelFilter> {
    value.parse::<LevelFilter>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    type Captured = Arc<Mutex<Vec<(Level, String, String)>>>;

    struct CaptureSink {
        records: Captured,
    }

    impl LogSink for CaptureSink {
        fn write(&self, level: Level, target: &str, message: &str) {
            self.records.lock().unwrap().push((level, target.to_owned(), message.to_owned()));
        }
    }

    fn make_logger(max_level: LevelFilter) -> (SinkLogger<CaptureSink>, Captured) {
        let records: Captured = Arc::default();
        let logger = SinkLogger::new(CaptureSink { records: Arc::clone(&records) }, max_level);
        (logger, records)
    }

    fn emit(logger: &SinkLogger<CaptureSink>, level: Level, message: &str) {
        logger.log(&Record::builder().level(level).target("test").args(format_args!("{message}")).build());
    }

    #[test]
    fn forwards_records_within_max_level() {
        let (logger, records) = make_logger(LevelFilter::Info);
        emit(&logger, Level::Warn, "warned");
        emit(&logger, Level::Info, "informed");

        let records = records.lock().unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0], (Level::Warn, "test".to_owned(), "warned".to_owned()));
    }

    #[test]
    fn drops_records_above_max_level() {
        let (logger, records) = make_logger(LevelFilter::Warn);
        emit(&logger, Level::Debug, "hidden");
        assert!(records.lock().unwrap().is_empty());
    }

    #[test]
    fn parses_level_strings_case_insensitively() {
        assert_eq!(parse_level_filter("debug"), Some(LevelFilter::Debug));
        assert_eq!(parse_level_filter("WARN"), Some(LevelFilter::Warn));
        assert_eq!(parse_level_filter("verbose"), None);
    }
}
