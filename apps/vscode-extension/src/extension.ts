import * as vscode from "vscode";
import { Logger } from "./utils/logger";

let logger: Logger | undefined;

export function activate(context: vscode.ExtensionContext): void {
    const displayName: string = context.extension.packageJSON.displayName;
    const channel = vscode.window.createOutputChannel(displayName, { log: true });
    context.subscriptions.push(channel);

    logger = new Logger(channel, "extension");
    logger.info(`activated (version ${context.extension.packageJSON.version})`);
}

export function deactivate(): void {
    logger?.info("deactivated");
    logger = undefined;
}
