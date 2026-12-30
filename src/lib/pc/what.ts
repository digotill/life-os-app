// "What is this app?": one plain line for each, and whether it is safe to turn off at sign-in. A list inside the app, no internet.
// A key matches whole words of the name, the longest one wins. "=" in front: the name is only this.
// `off`: what happens when it does not start by itself. `stay`: why it is better to leave it on.
type What = { line: string; off?: string; stay?: string };

const safe = (line: string, off = "It starts when you open it."): What => ({ line, off });

const APPS: Record<string, What> = {
  "life os": { line: "This app: the tray, Alt + Space and the reminders.", stay: "Without it there is no dictation and no reminder until you open it." },
  // Files in the cloud
  "onedrive": { line: "Keeps your OneDrive files the same on every computer.", stay: "Your Life OS files go through it." },
  "dropbox": { line: "Keeps your Dropbox files the same on every computer.", stay: "Without it new files wait until you open it." },
  "google drive": { line: "Keeps your Google Drive files the same on every computer.", stay: "Without it new files wait until you open it." },
  "icloud": { line: "Keeps your iCloud files and photos the same on every computer.", stay: "Without it new files wait until you open it." },
  // Talk
  "discord": safe("Chat and calls with friends."), "slack": safe("Chat for work."), "whatsapp": safe("Chat from your phone, on this PC."), "telegram": safe("Chat."), "signal": safe("Private chat."),
  "zoom": safe("Video calls."), "teams": safe("Chat and video calls from Microsoft."), "skype": safe("Calls and chat from Microsoft."),
  // Games
  "steam": safe("Buys and starts games, and updates them."), "epic games launcher": safe("Buys and starts games from Epic."), "ea app": safe("Buys and starts games from EA."), "ubisoft connect": safe("Buys and starts games from Ubisoft."),
  "battle net": safe("Buys and starts games from Blizzard."), "gog galaxy": safe("Buys and starts games from GOG."), "riot client": safe("Starts League of Legends and Valorant."), "xbox": safe("Buys and starts games from Microsoft."),
  "riot vanguard": { line: "Riot's guard against cheating.", stay: "Without it Valorant asks you to restart the PC." },
  "wallpaper engine": safe("Moving pictures for the desktop.", "The desktop then shows a still picture."), "valheim": safe("A Viking game."), "erakantos": safe("An online game."), "punexgames": safe("An online game with Pokémon."), "roblox": safe("Many small games from other players."), "minecraft": safe("A game of blocks."),
  "geforce experience": safe("Updates and settings for a graphics card from NVIDIA."),
  // Browsers
  "microsoft edge": safe("The web browser of Windows. It starts early so that it opens faster."), "google chrome": safe("A web browser."), "firefox": safe("A web browser."), "brave": safe("A web browser."), "opera": safe("A web browser."), "vivaldi": safe("A web browser."),
  // Programs that keep others up to date
  "google updater": { line: "Keeps Chrome and other Google apps up to date.", stay: "They get their safety updates through it." }, "google update": { line: "Keeps Chrome and other Google apps up to date.", stay: "They get their safety updates through it." },
  "microsoft edge update": { line: "Keeps Microsoft Edge up to date.", stay: "Edge gets its safety updates through it." },
  "dropbox updater": { line: "Keeps Dropbox up to date.", stay: "Dropbox gets its safety updates through it. A new version of it is on again." }, "dropbox update": { line: "Keeps Dropbox up to date.", stay: "Dropbox gets its safety updates through it." }, "onedrive standalone update": { line: "Keeps OneDrive up to date.", stay: "OneDrive gets its safety updates through it." }, "onedrive reporting": { line: "Tells Microsoft how OneDrive works on this PC." },
  // Claude, code and tools
  "claude": safe("Talks with Claude, writes and builds."), "coworkvmservice": { line: "The closed room that Claude works in, for Cowork." }, "claude code": { line: "Claude in the terminal, for code." }, "visual studio code": safe("Writes code."), "visual studio": safe("Writes and builds programs."), "github desktop": safe("Keeps versions of code, and sends them to GitHub."),
  "github cli": { line: "GitHub from the terminal." }, "=git": { line: "Keeps versions of code." }, "node js": { line: "Runs programs written in JavaScript." }, "python": { line: "Runs programs written in Python." }, "deno": { line: "Runs programs written in JavaScript." }, "=uv": { line: "Installs parts for Python programs." },
  "rustup": { line: "Installs and updates the tools for Rust." }, "ffmpeg": { line: "Changes and cuts video and sound. Other apps use it." }, "yt dlp": { line: "Downloads videos. Life OS uses it." },
  "windows terminal": safe("A window for typed commands."), "=terminal": safe("A window for typed commands."), "docker desktop": safe("Runs programs in closed boxes, for code."), "powershell": safe("A window for typed commands."),
  "windhawk": { line: "Changes how parts of Windows look and work.", stay: "Without it those changes are gone until you open it." }, "powertoys": { line: "Small extra tools for Windows, such as keys and window places.", stay: "Without it its keys do not work." }, "autohotkey": { line: "Runs your own keys and small scripts.", stay: "Without it those keys do not work." },
  "custom cursor": safe("Changes how the mouse arrow looks.", "Windows then shows its own arrow."), "rainmeter": safe("Shows small boxes on the desktop."), "translucenttb": safe("Makes the taskbar see-through."),
  "bitwarden": safe("Keeps your passwords."), "1password": safe("Keeps your passwords."), "everything": safe("Finds files by name, very fast.", "The first search after you open it takes a little longer."), "7 zip": safe("Opens and makes zip files."), "winrar": safe("Opens and makes zip files."), "notepad++": safe("Writes plain text."),
  // Music, video, pictures
  "spotify": safe("Music and podcasts."), "obs studio": safe("Records the screen."), "vlc": safe("Plays video and music."), "stremio": safe("Plays films and series."), "itunes": safe("Music, and copies of an iPhone."), "blender": safe("Makes 3D pictures and films."), "krita": safe("Draws and paints."), "gimp": safe("Changes pictures."), "davinci resolve": safe("Cuts films."), "capcut": safe("Cuts short films."),
  "creative cloud": safe("Installs and updates the apps from Adobe."), "adobe acrobat": safe("Opens PDF files."), "=paint": safe("Draws, and changes pictures."), "=photos": safe("Shows your pictures."), "=files": safe("Shows your folders, in place of the one from Windows."), "=notepad": safe("Writes plain text."), "snipping tool": safe("Takes a picture of the screen."),
  "=calculator": safe("Does sums."), "phone link": safe("Shows your phone's messages and calls on this PC."), "sticky notes": safe("Small notes on the desktop."), "outlook": safe("Email and calendar from Microsoft."), "copilot": safe("Microsoft's own helper to ask things."), "clipchamp": safe("Cuts films."), "microsoft to do": safe("To-do lists from Microsoft."), "=camera": safe("Takes a picture with the camera of this PC."), "media player": safe("Plays video and music."),
  // What belongs to the computer
  "windows security": { line: "Shows by the clock if Windows guards this PC.", stay: "It tells you when something is wrong." }, "microsoft defender": { line: "Guards this PC against viruses.", stay: "It keeps this PC safe." }, "noise suppression": { line: "Takes noise out of your microphone." }, "radeon software": { line: "Settings of the graphics card." }, "audio universal service": { line: "Helps the sound of this PC, and sees when headphones go in." },
  "lenovo vantage": { line: "Settings, battery and updates of a Lenovo laptop.", stay: "It looks after the battery and the keys of the laptop." }, "lenovo": { line: "A part of the Lenovo laptop: its keys, battery or updates.", stay: "Some keys of the laptop may not work without it." },
  "realtek": { line: "Settings for the sound of this PC.", stay: "It sees when headphones go in." }, "nvidia": { line: "A part of the graphics card.", stay: "Games may need it." }, "amd": { line: "A part of the graphics card or the processor.", stay: "Games may need it." }, "synaptics": { line: "A part of the touchpad.", stay: "The touchpad may lose its gestures." },
  "g hub": { line: "Lights and buttons of a Logitech mouse or keyboard.", stay: "Without it your own buttons do not work." }, "logi options": { line: "Buttons of a Logitech mouse or keyboard.", stay: "Without it your own buttons do not work." }, "razer synapse": { line: "Lights and buttons of a Razer mouse or keyboard.", stay: "Without it your own buttons do not work." }, "icue": { line: "Lights and buttons of a Corsair mouse or keyboard.", stay: "Without it your own buttons do not work." },
};

/** The name as whole words, "(x64)" and the version left out. */
const plain = (name: string) => name.toLowerCase().replace(/\([^)]*\)|\bv?\d+(\.\d+)+\S*|\bx64\b/g, " ").replace(/[^\p{L}\p{N}+]+/gu, " ").trim();

const known = new Map<string, What | null>(); // a search asks for hundreds of names with each letter
export function whatIs(name: string, maker = ""): What | null {
  const id = `${name}\n${maker}`, old = known.get(id);
  if (old !== undefined) return old;
  const all = plain(name), apart = plain(name.replace(/(\p{Ll})(?=\p{Lu})/gu, "$1 ")), first = plain(maker).split(" ")[0];
  const bare = first && all.startsWith(first + " ") ? all.slice(first.length + 1) : all;
  let best = "";
  for (const key of Object.keys(APPS)) {
    const hit = key[0] === "=" ? key.slice(1) === all || key.slice(1) === bare : ` ${all} | ${apart} `.includes(` ${key} `); // "EdgeUpdateTask" is three words too
    if (hit && key.replace("=", "").length > best.replace("=", "").length) best = key;
  }
  const what = best ? APPS[best] : null;
  known.set(id, what);
  return what;
}

/** The line under a name. An app the list does not know says who made it, or that nobody here knows it. */
export const sayWhat = (name: string, maker = "") => whatIs(name, maker)?.line ?? (maker ? `Made by ${maker.replace(/\.$/, "")}.` : "Life OS does not know this one.");
