//! VS Code 확장에서 node:wasi 로 로드하는 WASM 모듈.
//!
//! wasm-bindgen 대신 C ABI 로 함수를 노출한다. 문자열은 (ptr, len) 쌍으로 주고받으며,
//! 호스트는 `uc_alloc`/`uc_dealloc` 으로 WASM 메모리를 관리한다.

mod adapter;
mod abi;

pub use abi::{uc_alloc, uc_dealloc, uc_init_logger};
