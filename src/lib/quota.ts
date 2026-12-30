// The page may keep 5 MB between two starts (localStorage). All of it is a help for the next start: how tall a list was, which tab was open.
// When it is full, a write fails, and the code after that write never ran: the page Watch stayed half empty.

/** What takes the most room and is learned again by itself. */
const BIG = ["lifeos.photos.ratio", "lifeos.photos.ratio.wide", "lifeos.clips.boxes.clips", "cover.tints", "media.blurbs"];

/** A write into a full store makes room and tries once more. Still full: it is not kept, and nothing stops. */
export function neverFull(kind: { prototype: Storage }) {
  const set = kind.prototype.setItem;
  kind.prototype.setItem = function (this: Storage, key: string, value: string) {
    try { set.call(this, key, value); } catch (e) {
      if (key.startsWith("life.")) throw e; // the phone's changes on their way to the laptop: losing one must be said
      for (const k of BIG) if (k !== key) this.removeItem(k);
      try { set.call(this, key, value); } catch { /* not kept */ }
    }
  };
}

/** The last `most` of a map: what was learned last stays. */
export function newestOf<T>(map: Record<string, T>, most: number): Record<string, T> {
  const all = Object.entries(map);
  return all.length > most ? Object.fromEntries(all.slice(-most)) : map;
}
