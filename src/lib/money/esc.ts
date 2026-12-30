/** Escape closes a small form, and the button that opened it has the focus again. A list or calendar open over it takes the key first. */
export const esc = (close: () => void) => (e: KeyboardEvent) => {
  if (e.key !== "Escape" || e.defaultPrevented) return;
  e.stopPropagation();
  const opener = (e.currentTarget as HTMLElement).closest("section")?.querySelector<HTMLElement>('button[aria-expanded="true"]');
  close();
  opener?.focus();
};
