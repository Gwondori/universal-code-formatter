//! 로그 레코드를 호스트 import 함수(`host.log`)로 전달하는 `LogSink` 구현체.

use log::Level;
use universal_code_formatter_core::utils::logger::LogSink;

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "host")]
unsafe extern "C" {
    fn log(level: u32, target_ptr: *const u8, target_len: usize, message_ptr: *const u8, message_len: usize);
}

pub struct HostLogSink;

impl LogSink for HostLogSink {
    #[cfg(target_family = "wasm")]
    fn write(&self, level: Level, target: &str, message: &str) {
        // 호스트는 호출 동안에만 버퍼를 읽으므로 수명 문제는 없다.
        unsafe { log(level as u32, target.as_ptr(), target.len(), message.as_ptr(), message.len()) };
    }

    /// 네이티브 빌드(테스트 등)에서는 호스트가 없으므로 표준 에러로 출력한다.
    #[cfg(not(target_family = "wasm"))]
    fn write(&self, level: Level, target: &str, message: &str) {
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), "[{level}] {target}: {message}");
    }
}
