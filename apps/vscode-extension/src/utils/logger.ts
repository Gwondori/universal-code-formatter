/**
 * 확장 전역 로거.
 * VS Code LogOutputChannel 을 감싸며, WASM 엔진에서 전달된 로그도 같은 채널로 출력한다.
 */

export interface LogChannel {
    trace(message: string): void;
    debug(message: string): void;
    info(message: string): void;
    warn(message: string): void;
    error(message: string): void;
}

/** 엔진(Rust log crate)의 레벨 문자열. */
export type EngineLevel = "TRACE" | "DEBUG" | "INFO" | "WARN" | "ERROR";

export class Logger {
    constructor(private readonly channel: LogChannel, private readonly scope: string) {}

    trace(message: string): void {
        this.channel.trace(this.format(message));
    }

    debug(message: string): void {
        this.channel.debug(this.format(message));
    }

    info(message: string): void {
        this.channel.info(this.format(message));
    }

    warn(message: string): void {
        this.channel.warn(this.format(message));
    }

    error(message: string): void {
        this.channel.error(this.format(message));
    }

    /** 하위 범위(scope)를 가진 로거를 생성한다. */
    child(scope: string): Logger {
        return new Logger(this.channel, `${this.scope}:${scope}`);
    }

    /** WASM 엔진 콜백. 알 수 없는 레벨은 info 로 기록한다. */
    fromEngine(level: string, target: string, message: string): void {
        const text = `[engine:${target}] ${message}`;
        switch (level as EngineLevel) {
            case "TRACE":
                this.channel.trace(text);
                break;
            case "DEBUG":
                this.channel.debug(text);
                break;
            case "WARN":
                this.channel.warn(text);
                break;
            case "ERROR":
                this.channel.error(text);
                break;
            default:
                this.channel.info(text);
                break;
        }
    }

    private format(message: string): string {
        return `[${this.scope}] ${message}`;
    }
}
