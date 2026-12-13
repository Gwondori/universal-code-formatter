//! 호스트에 노출하는 C ABI 함수 모음.

use log::LevelFilter;
use universal_code_formatter_core::utils::logger;

use crate::adapter::host_log_sink::HostLogSink;

/// 초기화 결과 코드.
#[repr(i32)]
pub enum InitStatus {
    Ok = 0,
    InvalidLevel = 1,
    AlreadyInitialized = 2,
}

/// 호스트가 문자열을 쓰기 위한 버퍼를 할당한다.
#[unsafe(no_mangle)]
pub extern "C" fn uc_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len);
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// `uc_alloc` 으로 할당한 버퍼를 해제한다.
///
/// # Safety
/// `ptr`/`len` 은 반드시 `uc_alloc(len)` 의 반환값과 같은 길이여야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uc_dealloc(ptr: *mut u8, len: usize) {
    if ptr.is_null()
    {
        return;
    }
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len) });
}

/// 로그 레벨 번호(0=Off, 1=Error ... 5=Trace, `log::LevelFilter` 순서)로 로거를 초기화한다.
#[unsafe(no_mangle)]
pub extern "C" fn uc_init_logger(level: u32) -> i32 {
    let Some(max_level) = LevelFilter::iter().nth(level as usize) else
    {
        return InitStatus::InvalidLevel as i32;
    };
    match logger::init_with_sink(HostLogSink, max_level)
    {
        Ok(()) =>
        {
            log::info!("wasm engine logger initialized (level={max_level})");
            InitStatus::Ok as i32
        }
        Err(_) => InitStatus::AlreadyInitialized as i32,
    }
}
