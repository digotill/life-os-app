// A step of an upload. The laptop answers the same question twice with the same, so a phone that heard nothing asks again.
type Reply = { ok?: unknown; err?: string };

/** `ask` gives null when no answer came. Six times in all, `rest` ms apart, then the laptop counts as away. An error of the laptop is thrown at once. */
export async function sure(ask: () => Promise<Reply | null>, rest = 2000): Promise<any> {
  for (let tries = 0; ; ) {
    const r = await ask();
    if (r?.err != null) throw r.err;
    if (r) return r.ok;
    if (++tries > 5) throw "The laptop went away. Add the file again when it is back.";
    await new Promise((ok) => setTimeout(ok, rest));
  }
}
