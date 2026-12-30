// A made-up Claude for the checks of the tools of /jarvis. The test window asks it at 127.0.0.1 on the port of launch.sh, and asks nobody else.
// A question of the chat gets one call of build_tool with its words, then a last line. Each other question takes the next answer of `acts`: { text, stop } streams the text, "hang" begins and never ends.
import http from "node:http";

export async function claude(port, acts) {
  const asked = [], talks = [], open = new Set();
  const line = (d) => `event: ${d.type}\ndata: ${JSON.stringify(d)}\n\n`;
  const server = http.createServer(async (q, r) => {
    let body = "";
    for await (const c of q) body += c;
    const ask = JSON.parse(body || "{}"), chat = ask.tools?.some((t) => t.name === "build_tool");
    if (chat) { talks.push(ask); return jarvis(r, ask, line); }
    asked.push(ask);
    const a = acts.shift() ?? { text: "I have nothing more to say." };
    r.writeHead(200, { "content-type": "text/event-stream" });
    r.write(line({ type: "message_start", message: { id: "msg_1", type: "message", role: "assistant", content: [], model: asked.at(-1).model, stop_reason: null, usage: { input_tokens: 900, output_tokens: 1 } } }));
    r.write(line({ type: "content_block_start", index: 0, content_block: { type: "text", text: "" } }));
    open.add(r); r.on("close", () => open.delete(r));
    const text = a === "hang" ? "<!doctype html><title>E2E never" : a.text, n = 12, size = Math.ceil(text.length / n);
    for (let i = 0; i < n && !r.destroyed; i++) {
      r.write(line({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: text.slice(i * size, (i + 1) * size) } }));
      await new Promise((done) => setTimeout(done, a.slow ?? 60));
    }
    if (a === "hang") return;
    r.write(line({ type: "content_block_stop", index: 0 }));
    r.write(line({ type: "message_delta", delta: { stop_reason: a.stop ?? "end_turn", stop_sequence: null }, usage: { output_tokens: 2400 } }));
    r.end(line({ type: "message_stop" }));
  });
  await new Promise((done, no) => server.once("error", no).listen(port, "127.0.0.1", done));
  return { asked, talks, close: () => { for (const r of open) r.destroy(); server.closeAllConnections(); return new Promise((done) => server.close(done)); } };
}

/** The chat builds what it was asked, and says so. "use add_list {...}" calls that tool with these words instead, and "use a {...} then use b {...}" both in one answer. */
function jarvis(r, ask, line) {
  const last = ask.messages.at(-1).content, words = last.findLast((b) => b.type === "text")?.text.split("]\n").at(-1), told = last.some((b) => b.type === "tool_result");
  const spoken = !told && last.some((b) => b.text?.includes("They spoke this")); // a talk gets a short answer
  const calls = (words ?? "").split(" then ").map((w) => /^use (\w+) (\{.*\})$/s.exec(w)?.slice(1));
  if (!calls[0]) calls.splice(0, calls.length, ["build_tool", JSON.stringify({ wish: words })]);
  r.writeHead(200, { "content-type": "text/event-stream" });
  r.write(line({ type: "message_start", message: { id: "msg_2", type: "message", role: "assistant", content: [], model: ask.model, stop_reason: null, usage: { input_tokens: 900, output_tokens: 1 } } }));
  const block = (index, content_block, delta) => { r.write(line({ type: "content_block_start", index, content_block })); r.write(line({ type: "content_block_delta", index, delta })); r.write(line({ type: "content_block_stop", index })); };
  if (spoken) block(0, { type: "text", text: "" }, { type: "text_delta", text: "Two things stand on it. Milk is one of them." });
  else if (told) block(0, { type: "text", text: "" }, { type: "text_delta", text: calls[0][0] === "build_tool" && !last.some((b) => /^Done|Not done/.test(b.content)) ? "It is being built." : "Look at the card." });
  else calls.forEach(([name, input], i) => block(i, { type: "tool_use", id: `toolu_e2e${i}`, name, input: {} }, { type: "input_json_delta", partial_json: input }));
  r.write(line({ type: "message_delta", delta: { stop_reason: told || spoken ? "end_turn" : "tool_use", stop_sequence: null }, usage: { output_tokens: 40 } }));
  r.end(line({ type: "message_stop" }));
}

/** A tool as Claude would write one. `more` goes in as a script. */
export const tool = (title, about, { big = 80, more = "" } = {}) => `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>${title}</title><meta name="description" content="${about}">
<style>body { margin: 0; padding: 20px; background: var(--bg); color: var(--ink); font: 17px/1.45 var(--font); } .big { font: 400 ${big}px/1 var(--serif); } button, input { min-height: 44px; padding: 8px 20px; border: 1px solid var(--line); border-radius: 999px; background: none; color: inherit; font: inherit; } :focus-visible { outline: 2px solid var(--accent); }</style></head>
<body><div class="big" id="n" role="status">0</div><label>Step <input id="s" value="1"></label> <button id="b">Count</button>
<script>let n = 0; lifeos.kept().then((k) => { n = +k || 0; document.getElementById("n").textContent = n; });
b.onclick = () => { n += Number(s.value) || 0; document.getElementById("n").textContent = n; lifeos.keep(String(n)); };${more}</script></body></html>`;
