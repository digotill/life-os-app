/** How many Windows file windows are open: the idle screen waits for them. */
export const dialogs = { open: 0 };
/** Counts a call that opens one: `inDialog(invoke(...))`. */
export const inDialog = <T>(call: Promise<T>) => { dialogs.open++; return call.finally(() => dialogs.open--); };
