// The name of a file in sections\: any word, as you make them yourself. Nothing else lives under /own.
export const match = (p: string) => /^[^./\\][^/\\]*$/.test(p);
