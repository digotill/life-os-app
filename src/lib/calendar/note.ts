// The note of an event. One that came from Google holds HTML as soon as it has a link or a list.

const MARKS = /<\/?[a-z][^>]*>|&(?:#\d+|#x[\da-f]+|[a-z]+\d*);/i;
const NAMED: Record<string, string> = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " " };

/** The words of a note with such marks in it, one line for each line of it, a link with its address; null for a plain note. */
export function plain(note: string): string | null {
  if (!MARKS.test(note)) return null;
  return note
    .replace(/<a\s[^>]*?href="([^"]*)"[^>]*>(.*?)<\/a>/gis, (_, to: string, says: string) => (says.includes(to) || !/^(https?|mailto):/i.test(to) ? says : `${says} (${to.replace(/^mailto:/i, "")})`))
    .replace(/<li[^>]*>/gi, "\n- ")
    .replace(/<br\s*\/?>|<\/(?:p|div|ul|ol|h\d)>/gi, "\n")
    .replace(/<\/?[a-z][^>]*>/gi, "")
    .replace(/&(#x?[\da-f]+|[a-z]+\d*);/gi, (all, k: string) => {
      const n = k[0] === "#" ? (/^#x/i.test(k) ? parseInt(k.slice(2), 16) : Number(k.slice(1))) : NaN;
      return Number.isNaN(n) ? (NAMED[k.toLowerCase()] ?? all) : n > 0 && n < 0x110000 ? String.fromCodePoint(n) : "";
    })
    .replace(/\n{3,}/g, "\n\n")
    .trim();
}
