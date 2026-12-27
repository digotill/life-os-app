// Every question to Rust goes through here: vite.config.js reads this file where "@tauri-apps/api/core" is asked for. An answer that comes
// while a new page moves in waits until the page stands (calm.ts), so no page has to think of it.
import { invoke as ask, type InvokeArgs, type InvokeOptions } from "../../node_modules/@tauri-apps/api/core.js";
import { calm } from "./calm";

export * from "../../node_modules/@tauri-apps/api/core.js";
export const invoke = <T>(cmd: string, args?: InvokeArgs, options?: InvokeOptions): Promise<T> => calm(ask<T>(cmd, args, options));
