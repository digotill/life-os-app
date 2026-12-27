// The demo on the website: the made-up data of mock.ts, in a visitor's browser. What only a real PC can do says so in a line at the bottom.
// scripts/demo.mjs builds it, and has the first lines that run (START).

type Invoke = (cmd: string, args?: unknown, options?: unknown) => Promise<unknown>;

/** What needs the real PC. A picker gets the answer of a press on Cancel, the rest goes on with made-up data. */
const PICK = /_pick$|_folder_add$/;
const PC = /^(app_open|app_uninstall|updates_run|bin_open_windows|storage_show|show_kind|settings_open|settings_startup|startup_set|capture_open|make_open|music_open|term_open|yt_start|channels_get|post_connect|post_start|calendar_sign_in|link_pair|link_set|backup_now|convert_start|documents_copy_out|jarvis_mic_start|activity_close|activity_force|photos_add|clip_edit|pill_over_set)$/;
const WINDOW = /^plugin:window\|(close|minimize|toggle_maximize|set_fullscreen)$/;
export const needsPc = (cmd: string) => PICK.test(cmd) || PC.test(cmd) || WINDOW.test(cmd);

let note: HTMLElement | undefined, timer: ReturnType<typeof setTimeout>;
function say(text: string) {
  note ??= Object.assign(document.body.appendChild(document.createElement("div")), { className: "demo-note" });
  note.setAttribute("role", "status");
  note.style.cssText = "position:fixed;z-index:99999;left:50%;bottom:22px;transform:translateX(-50%);max-width:calc(100% - 32px);padding:10px 20px;border-radius:22px;background:#2a1a1d;color:#fff6ec;font:16px/1.35 var(--sans,system-ui);box-shadow:0 12px 32px -10px #0008;pointer-events:none;transition:opacity .2s;opacity:1";
  note.textContent = text;
  clearTimeout(timer);
  timer = setTimeout(() => { note!.style.opacity = "0"; }, 3600);
}

export function install() {
  const inside = (window as unknown as { __TAURI_INTERNALS__: { invoke: Invoke } }).__TAURI_INTERNALS__, { invoke } = inside;
  inside.invoke = (cmd, args, options) => {
    if (!needsPc(cmd)) return invoke(cmd, args, options);
    say(WINDOW.test(cmd) ? "In the real app this button is for the window." : "This is a demo. The real app does this on your own PC.");
    return PICK.test(cmd) || WINDOW.test(cmd) ? Promise.resolve(null) : invoke(cmd, args, options);
  };
}
