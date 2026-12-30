// Small helpers for what moves on the page Updates.
/** True when Windows asks for less motion: then things on this page change at once. */
export const calm = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
