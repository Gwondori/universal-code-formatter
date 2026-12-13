import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { LogChannel, Logger } from "../utils/logger";
import { WasmEngine } from "./wasmEngine";

const WASM_PATH = resolve(__dirname, "../../wasm/universal_code_formatter_wasm.wasm");

describe.skipIf(!existsSync(WASM_PATH))("WasmEngine", () => {
    it("forwards engine logs to the host logger", async () => {
        const lines: string[] = [];
        const record = (level: string) => (message: string) => {
            lines.push(`${level} ${message}`);
        };
        const channel: LogChannel = { trace: record("trace"), debug: record("debug"), info: record("info"), warn: record("warn"), error: record("error") };

        await WasmEngine.load(WASM_PATH, new Logger(channel, "test"), "INFO");

        expect(lines.some((line) => line.startsWith("info [engine:") && line.includes("logger initialized"))).toBe(true);
    });
});
