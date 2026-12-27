// A library button ("Mark as watched") asks the history list on the same page to open its add form with a title filled in.
export const ask = $state<{ kind: string; title: string; tag: string; /** its file, marked as done with it */ rel: string; n: number }>({ kind: "", title: "", tag: "", rel: "", n: 0 });
export const askHistory = (kind: string, title: string, tag = "", rel = "") => { ask.kind = kind; ask.title = title; ask.tag = tag; ask.rel = rel; ask.n++; };
