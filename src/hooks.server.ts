import type { Handle } from "@sveltejs/kit";

// Runs once at build time for index.html. The three Latin font files load with the HTML,
// so the first layout already has them: no second layout and no font swap after the window shows.
const font = /\/(inter-latin-wght-normal|instrument-serif-latin-400-(normal|italic))\.[^/]+\.woff2$/;

export const handle: Handle = ({ event, resolve }) =>
  resolve(event, { preload: ({ type, path }) => type === "js" || type === "css" || (type === "font" && font.test(path)) });
