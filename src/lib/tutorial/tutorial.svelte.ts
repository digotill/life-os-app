// Start tutorial: Settings, Start and Search switch it on, the layout shows Guide.svelte.
// `bars`: it points at the bars, so a phone shows them. `h`: the height of the guide, the room a page leaves under itself.
export const tutorial = $state({ on: false, bars: false, h: 0 });

export const startTutorial = () => { tutorial.on = true; };
