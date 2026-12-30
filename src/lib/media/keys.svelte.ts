// Whose sound the play and pause key of the keyboard means: the one of ours that began last. Windows hears it through the page's Media Session.
// The button beside Stop in Focus is the same key on the screen, so the two can never say different things.

const ALL: MediaSessionAction[] = ["play", "pause", "stop", "previoustrack", "nexttrack", "seekto"];

/** One that makes sound here. `more`: the keys it knows besides play and pause. */
export type Tune = {
  readonly playing: boolean;
  play(): void;
  pause(): void;
  about(): MediaMetadataInit;
  more?(): Partial<Record<MediaSessionAction, (d: MediaSessionActionDetails) => void>>;
};

class Keys {
  #list = $state.raw<Tune[]>([]); // the last one has the keys, the ones before get them back when it lets go

  get tune(): Tune | undefined { return this.#list.at(-1); }

  /** It begins, or what it plays changed: the keys are its own now. */
  take(t: Tune) { this.#list = [...this.#list.filter((x) => x !== t), t]; this.#tell(true); }
  /** It is over. */
  drop(t: Tune) { const had = this.tune === t; this.#list = this.#list.filter((x) => x !== t); if (had) this.#tell(true); }
  /** A film has them: the browser does that by itself once nobody here holds on. */
  free() { this.#list = []; this.#tell(true); }
  /** It plays or stands now. */
  state(t: Tune) { if (this.tune === t) this.#tell(false); }

  #tell(all: boolean) {
    const m = typeof navigator === "undefined" ? undefined : navigator.mediaSession, t = this.tune;
    if (!m) return;
    if (all) {
      const about = t?.about(), can: ReturnType<NonNullable<Tune["more"]>> = t ? { play: () => t.play(), pause: () => t.pause(), stop: () => t.pause(), ...t.more?.() } : {};
      m.metadata = about ? new MediaMetadata(about) : null;
      for (const what of ALL) try { m.setActionHandler(what, can[what] ?? null); } catch { /* this window has no such key */ }
    }
    m.playbackState = !t ? "none" : t.playing ? "playing" : "paused";
  }
}
export const keys = new Keys();
