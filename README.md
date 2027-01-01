# Life OS

[![checks](https://github.com/digotill/life-os-app/actions/workflows/checks.yml/badge.svg)](https://github.com/digotill/life-os-app/actions/workflows/checks.yml)

**One calm desktop app for the whole of a life:** calendar, plans, money, habits, food, fitness, journal, photos, films and games. Everything you write is a plain Markdown file in your own folder. No account, no server, no tracking.

## [▶ Try the demo in your browser](https://digotill.github.io/life-os-app/)

Nothing to install. It has made-up data, and what you change stays in your own tab.

[![The Overview page. Press it to try the demo](docs/pictures/overview.jpg)](https://digotill.github.io/life-os-app/)

| | |
|---|---|
| ![A week in the calendar](docs/pictures/calendar.jpg) | ![Money, from a bank statement](docs/pictures/money.jpg) |
| ![Plan: to-dos and projects](docs/pictures/plan.jpg) | ![The wallpaper editor](docs/pictures/wallpapers.jpg) |

| | |
|---|---|
| ![Fitness: the workouts of the week](docs/pictures/fitness.jpg) | ![The driving theory course](docs/pictures/driving.jpg) |
| ![A trip with its plan by day](docs/pictures/travel.jpg) | ![The notes as a map](docs/pictures/brain.jpg) |

![The first start: five questions over a paper land that grows with each answer](docs/pictures/first-start.jpg)

*All names, sums and events in these pictures are made up.*

## What it does

- **Start in a minute.** Five short questions set it up: your name, where your files live, a look, the pages you want and your country.
- **Plan the day.** To-dos that understand "essay friday 15:00 for 45m", projects, notes, lists, a brain dump that sorts itself, a focus clock, alarms, and a calendar with drag and drop, repeats and time zones.
- **See where the money went.** It reads the statements of a bank, PDF or CSV, on your own computer, sorts each payment by rules you can edit, and checks that the balances add up.
- **Train and eat.** 680 exercises in 3D, workouts with sets and timers, recipes, groceries, and self-care that comes back on its day.
- **Learn.** Write courses and lessons with questions. A whole driving theory course for the UK is built in, with mock tests and hazard practice.
- **Travel.** Trips with a plan by day, packing lists, a map of your places, and when it is time to leave.
- **Enjoy your things.** Films, series, manga, music with lyrics and games as shelves. Photos by month, with albums, an editor, people, search by what is in the picture, and a finder for doubles.
- **Two pages at once.** Drag a name of the menu to a side of the window.
- **Talk instead of type.** Hold Alt+Space in any app. The speech model runs on your computer.
- **Keep papers safe.** Documents and private photos are behind a PIN, and encrypted once you save a rescue file.
- **Make it yours.** Wallpapers, frosted or liquid glass, ten colours, a choice of fonts, light and dark, cards you move where you want them, and pages of your own.

An assistant, news picks and shopping advice can use Claude with your own key. They are optional, and all else works without it.

## How it is built

| Part | With |
|---|---|
| Window, files, Windows features | Rust and Tauri 2 (`src-tauri/src`) |
| Pages | Svelte 5 and SvelteKit, no component library (`src/lib`, `src/routes`) |
| Data | Markdown files, one line for each thing |
| Speech | sherpa-onnx with Parakeet |
| Faces in photos | YuNet and SFace, two small ONNX models, run in Rust |
| Words for photos | SigLIP 2, run in Rust |

Three ideas run through the code:

1. **Your file is the truth.** A write changes only its own line, first checks that the line still reads as the page saw it, and keeps what it does not understand. You can edit any file by hand.
2. **Nothing is lost.** What you delete goes to a bin with Undo, and closing the window saves each typed word first.
3. **Private by default.** [What leaves this PC](docs/reference.md#what-leaves-this-pc) lists every address the app talks to, and why.

[The reference](docs/reference.md) has every data file and feature, and [the design notes](docs/design.md) say how a page should look and move.

## Build it yourself

To look around, use [the demo](https://digotill.github.io/life-os-app/). To run the code on your own computer, there are three ways. The first two show made-up data and never open your own files.

| Way | Good for | You need | First time |
|---|---|---|---|
| 1. In your browser | the code on any computer | Node | 2 minutes |
| 2. The real app, made-up data | seeing the real window | Windows 11, Node, Rust, Build Tools | about 30 minutes |
| 3. The real app, your own data | using it every day | the same as 2 | about 30 minutes |

### 1. In your browser

1. Install [Node](https://nodejs.org) (the button "LTS", 22 or newer). Press Next until it is done.
2. On this page press the green button **Code**, then **Download ZIP**. In Downloads, right-click the file and choose **Extract All**.
3. Open the new folder until you see `package.json`. Click once in the address bar at the top of that window, type `cmd` and press Enter. A black window opens: the commands go there.
4. Type these two lines, with Enter after each:

| Type this | What it does | What you see |
|---|---|---|
| `npm ci` | downloads the parts Life OS is made of, into this folder | some lines, and at the end "added … packages" |
| `npm run demo` | starts Life OS and opens it in your browser | your browser opens with the Overview page |

**To stop:** press Ctrl+C in the black window. **To open it again:** only the second line. **To remove it:** delete the folder.

If the browser does not open by itself, go to http://localhost:1493.

In the browser you see every page, but there is no speech, no volume pill and no real files.

### 2. The real app, with made-up data

1. Do steps 1 to 3 above.
2. Type these two lines in the black window. Windows asks for permission, and the second one downloads some gigabytes.

| Type this | What it does |
|---|---|
| `winget install Rustlang.Rustup` | installs Rust, which builds the app |
| `winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"` | installs Microsoft's Build Tools, which Rust needs |

3. Close the black window and open a new one, as in step 3 above. Otherwise it does not know Rust yet.
4. Type these two lines:

| Type this | What it does | What you see |
|---|---|---|
| `npm ci` | downloads the parts, if you did not do it yet | "added … packages" |
| `npm run try` | builds the app and opens it on made-up data | many lines for 5 to 15 minutes, then the Life OS window with its first questions |

**To stop:** close the Life OS window. The made-up data goes away with it. The next `npm run try` takes about a minute.

### 3. The real app, for yourself

1. Do steps 1 to 3 of way 2, and `npm ci`.
2. Type `npm run tauri -- build --no-bundle`. It builds the app for daily use, in 10 to 25 minutes.
3. Open `src-tauri\target\release\life-os.exe`. It asks five questions, and one of them is where your files should live.

**To stop:** right-click its icon near the clock, then **Quit**. Closing the window alone leaves the icon there. **To remove it:** Quit, then delete the folder. Your files stay where you chose. Its settings are in `%LOCALAPPDATA%\LifeOSDesktop`.

### If something goes wrong

- **"npm is not recognized"**: Node is not installed yet, or the black window was open before. Open a new one.
- **"no such file … package.json"**: the black window is in the wrong folder. Do step 3 of way 1 again.
- **"linker link.exe not found"**: the Build Tools are missing. Do step 2 of way 2 again.
- **"Port 1493 is already in use"**: it runs already. Look for another black window.

## Tests

```bash
npm run check                 # types
node --test tests/*.test.mjs  # the logic of the pages
cargo test --lib --manifest-path src-tauri/Cargo.toml   # Windows only
```

`scripts/e2e` drives the real app with a real mouse on a copy of the sample data.

## State of it

Made by one person for daily use, on Windows, in English. I built it with AI-assisted development, using Claude. There is no installer to download yet, so you build it yourself. Money counts in pounds, the week starts on Monday, and bank statements of other countries may need a CSV.

## Licence

[MIT](LICENSE) for the code of Life OS. Some parts come from others and keep their own licence: the fonts, the towns, the 3D exercises and the pictures of the driving course. [Licences of others](docs/reference.md#licences-of-others) names each one.

Some models are not in this repository. The app downloads them when you turn the feature on: YuNet (MIT) and SFace (Apache 2.0) for faces, SigLIP 2 (Apache 2.0) for the search in photos, and Supertonic 3 (OpenRAIL-M) for the voice.
