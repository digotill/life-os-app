# Life OS

[![checks](https://github.com/digotill/life-os-app/actions/workflows/checks.yml/badge.svg)](https://github.com/digotill/life-os-app/actions/workflows/checks.yml)

**One calm desktop app for the whole of a life:** calendar, plans, money, habits, food, fitness, journal, photos, films and games. Everything you write is a plain Markdown file in your own folder. No account, no server, no tracking.

![The Overview page](docs/pictures/overview.jpg)

| | |
|---|---|
| ![A week in the calendar](docs/pictures/calendar.jpg) | ![Money, from a bank statement](docs/pictures/money.jpg) |
| ![Plan: to-dos, projects and goals](docs/pictures/plan.jpg) | ![The wallpaper editor](docs/pictures/wallpapers.jpg) |

![The first start: five questions over a paper land that grows with each answer](docs/pictures/first-start.jpg)

*All names, sums and events in these pictures are made up.*

## What it does

- **Start in a minute.** Five short questions set it up: your name, where your files live, a look, the pages you want and your country.
- **Plan the day.** To-dos that understand "essay friday 15:00 for 45m", projects, goals, habits, a focus clock and a calendar with drag and drop, repeats and time zones.
- **See where the money went.** It reads the statements of a bank, PDF or CSV, on your own computer, sorts each payment by rules you can edit, and checks that the balances add up.
- **Live well.** Meals and groceries, cleaning, workouts, self-care, and a journal.
- **Learn.** Write courses and lessons with questions, and see how far you are.
- **Enjoy your things.** Your films, series, manga, music and games as shelves, and your photos by month with a review for doubles.
- **Talk instead of type.** Hold Alt+Space in any app. The speech model runs on your computer.
- **Keep papers safe.** Documents are encrypted with AES-256-GCM behind a PIN.
- **Make it yours.** Wallpapers, frosted or liquid glass, ten colours, a choice of fonts, light and dark, cards you move where you want them, and news and film services for 11 countries.

An assistant, news picks and shopping advice can use Claude with your own key. They are optional, and all else works without it.

## How it is built

| Part | With |
|---|---|
| Window, files, Windows features | Rust and Tauri 2 (`src-tauri/src`) |
| Pages | Svelte 5 and SvelteKit, no component library (`src/lib`, `src/routes`) |
| Data | Markdown files, one line for each thing |
| Speech | sherpa-onnx with Parakeet |
| Faces in photos | two small ONNX models, run in Rust |

Three ideas run through the code:

1. **Your file is the truth.** A write changes only its own line, first checks that the line still reads as the page saw it, and keeps what it does not understand. You can edit any file by hand.
2. **Nothing is lost.** What you delete goes to a bin with Undo, and closing the window saves each typed word first.
3. **Private by default.** [What leaves this PC](docs/reference.md#what-leaves-this-pc) lists every address the app talks to, and why.

[The reference](docs/reference.md) has every data file and feature, and [the design notes](docs/design.md) say how a page should look and move.

## Try it

**In a browser, with made-up data**, on any system with Node 22 or newer:

```bash
npm ci
npm run dev -- --port 1493
```

Then open http://127.0.0.1:1493.

**The real app** needs Windows 11, [Rust](https://rustup.rs) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/). It asks where your files should live at the first start, and Settings can change it. To try it on made-up data, point `OneDrive` at a copy of the sample folder first (PowerShell):

```powershell
Copy-Item tests\sample $env:TEMP\life-os-sample -Recurse
$env:OneDrive = "$env:TEMP\life-os-sample"
npm ci
npm run tauri dev
```

## Tests

```bash
npm run check                 # types
node --test tests/*.test.mjs  # the logic of the pages
cargo test --lib --manifest-path src-tauri/Cargo.toml   # Windows only
```

`scripts/e2e` drives the real app with a real mouse on a copy of the sample data.

## State of it

Made by one person for daily use, on Windows, in English. There is no installer to download yet, so you build it yourself. Money counts in pounds, the week starts on Monday, and bank statements of other countries may need a CSV.

## Licence

[MIT](LICENSE). The fonts Gaegu and Instrument Serif have the [SIL Open Font License](src/lib/fonts/LICENSE).
