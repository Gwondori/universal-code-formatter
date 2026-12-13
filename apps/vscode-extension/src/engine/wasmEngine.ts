/**
 * WASM 포매팅 엔진 로더.
 * Rust 엔진(wasm32-wasip1)을 node:wasi 로 인스턴스화하고 C ABI 함수를 감싼다.
 */

import { readFile } from "node:fs/promises";
import { WASI } from "node:wasi";
import { Logger } from "../utils/logger";

/** `log::LevelFilter` 순서와 동일해야 한다 (0=Off ... 5=Trace). */
export const ENGINE_LEVELS = ["OFF", "ERROR", "WARN", "INFO", "DEBUG", "TRACE"] as const;
export type EngineLevelName = (typeof ENGINE_LEVELS)[number];

interface EngineExports {
    memory: WebAssembly.Memory;
    uc_alloc(len: number): number;
    uc_dealloc(ptr: number, len: number): void;
    uc_init_logger(level: number): number;
}

const INIT_STATUS_MESSAGES = ["ok", "invalid log level", "logger already initialized"];

export class WasmEngine {
    private constructor(private readonly exports: EngineExports, private readonly logger: Logger) {}

    static async load(wasmPath: string, logger: Logger, level: EngineLevelName): Promise<WasmEngine> {
        const decoder = new TextDecoder();
        let memory: WebAssembly.Memory | undefined;
        const readString = (ptr: number, len: number): string => {
            if (!memory) {
                return "";
            }
            return decoder.decode(new Uint8Array(memory.buffer, ptr, len));
        };

        const wasi = new WASI({ version: "preview1" });
        const imports = {
            ...wasi.getImportObject(),
            host: {
                log: (levelIndex: number, targetPtr: number, targetLen: number, messagePtr: number, messageLen: number): void => {
                    logger.fromEngine(ENGINE_LEVELS[levelIndex] ?? "INFO", readString(targetPtr, targetLen), readString(messagePtr, messageLen));
                },
            },
        };

        const module = await WebAssembly.compile(await readFile(wasmPath));
        const instance = await WebAssembly.instantiate(module, imports);
        const exports = instance.exports as unknown as EngineExports;
        memory = exports.memory;
        wasi.initialize(instance);

        const engine = new WasmEngine(exports, logger);
        engine.initLogger(level);
        return engine;
    }

    private initLogger(level: EngineLevelName): void {
        const status = this.exports.uc_init_logger(ENGINE_LEVELS.indexOf(level));
        if (status !== 0) {
            this.logger.warn(`engine logger init failed: ${INIT_STATUS_MESSAGES[status] ?? status}`);
        }
    }
}
