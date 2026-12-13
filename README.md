# Universal Code Formatter

VS Code 확장으로 동작하는 다국어 사용자 정의 포매터.
기존 포매터(clang-format, rustfmt, prettier 등)를 먼저 실행한 뒤, 사용자가 정의한 규칙(JSON)으로 결과를 재정의하는 하이브리드 방식이다.

## 구조

```
crates/
  core/    # 규칙 모델, 포매팅 로직 (플랫폼 비의존)
  wasm/    # wasm32-wasip1 C ABI 바인딩 (확장에서 node:wasi 로 로드)
apps/
  vscode-extension/   # VS Code 확장 (TypeScript)
```

## 빌드 요구사항

- Rust stable + `rustup target add wasm32-unknown-unknown wasm32-wasip1`
- WASI sysroot (tree-sitter C 런타임 빌드용)
  - Ubuntu/WSL2: `sudo apt install wasi-libc clang`
  - macOS / 그 외: [wasi-sdk](https://github.com/WebAssembly/wasi-sdk) 설치 후
    `WASI_SYSROOT`, `CFLAGS_wasm32_wasip1="--sysroot=<wasi-sdk>/share/wasi-sysroot"` 지정
    (기본값은 `.cargo/config.toml` 참고)
- Node.js 22+

## 빌드 / 테스트

```
npm install
npm run build -w apps/vscode-extension   # WASM 빌드 + TypeScript 컴파일
npm test -w apps/vscode-extension
cargo test
```
