// A bank file by its name: a statement as a PDF, or a list of payments as a CSV. Both readers come only when a file does.
import type { Statement } from "./statement";

/** Throws one line for the page when it cannot be read. */
export async function readFile(name: string, bytes: Uint8Array): Promise<Statement> {
  if (/\.csv$/i.test(name)) return (await import("./csv")).csv(new TextDecoder().decode(bytes));
  const [{ words }, { statement }] = await Promise.all([import("./pdf"), import("./statement")]);
  return statement(await words(bytes));
}
