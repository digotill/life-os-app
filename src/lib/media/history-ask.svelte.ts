// A library button ("Mark as watched") asks the history list on the same page to open its add form with a title filled in.
export const ask = $state<{ kind: string; title: string; tag: string; /** its files, marked as done with it */ rels: string[]; n: number }>({ kind: "", title: "", tag: "", rels: [], n: 0 });
export const askHistory = (kind: string, title: string, tag = "", rels: string[] = []) => { ask.kind = kind; ask.title = title; ask.tag = tag; ask.rels = rels; ask.n++; };
