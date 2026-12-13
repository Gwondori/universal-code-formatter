import { describe, expect, it } from "vitest";
import { LogChannel, Logger } from "./logger";

function createFakeChannel(): { channel: LogChannel; lines: string[] } {
    const lines: string[] = [];
    const record = (level: string) => (message: string) => {
        lines.push(`${level} ${message}`);
    };
    const channel: LogChannel = {
        trace: record("trace"),
        debug: record("debug"),
        info: record("info"),
        warn: record("warn"),
        error: record("error"),
    };
    return { channel, lines };
}

describe("Logger", () => {
    it("prefixes messages with scope", () => {
        const { channel, lines } = createFakeChannel();
        new Logger(channel, "ext").child("format").warn("slow");
        expect(lines).toEqual(["warn [ext:format] slow"]);
    });

    it("routes engine records by level", () => {
        const { channel, lines } = createFakeChannel();
        const logger = new Logger(channel, "ext");
        logger.fromEngine("ERROR", "core", "boom");
        logger.fromEngine("UNKNOWN", "core", "fallback");
        expect(lines).toEqual(["error [engine:core] boom", "info [engine:core] fallback"]);
    });
});
