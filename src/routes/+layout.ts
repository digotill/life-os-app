// Tauri doesn't have a Node.js server to do proper SSR
// so we use adapter-static with a fallback to index.html to put the site in SPA mode
// See: https://svelte.dev/docs/kit/single-page-apps
// See: https://v2.tauri.app/start/frontend/sveltekit/ for more info
export const ssr = false;

// The page's own code, read beside the router, so that it can also stand beside another page (lib/shell/routes.ts).
import { readyOwn } from "$lib/shell/routes";
export const load = ({ route }: { route: { id: string | null } }) => readyOwn(route.id);
