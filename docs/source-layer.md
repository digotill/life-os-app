# The source layer

What Life OS brings in from outside, and the names other code may count on. Read this before touching any of it.

## Public sources without a key

Each one may stop without a word. The page then stands without it, and nothing else fails.

| Source | For | Code | Kept in `%LOCALAPPDATA%\LifeOSDesktop` |
|---|---|---|---|
| Epic `freeGamesPromotions` | Free to play, in Games > Discover | `freegames.rs` | `free\games.json`, `free\pictures` |
| `freetogame.com/api` (asks to be named on the page) | Free to play, in Games > Discover | `freegames.rs` | the same |
| SponsorBlock `skipSegments` (free for private use, asks to be named) | Skip sponsor, in the player | `sponsor.rs` | `sponsor\<video id>.json`, `sponsor\ids.json` |
| MusicBrainz and the Cover Art Archive (once a second at most) | Covers for own albums without one | `music/sleeves.rs` | `music\sleeves.json`: what was asked. The picture is in `media\covers`, as `album-<artist>-<album>` |
| AniList, the plan of a day | Airing today, in Updates, while the topic Anime is on | `updates/rows.rs` | the day's page in `updates` |
| TheMealDB, with its public test key `1` (asks to be named) | Discover, in Meals | `recipes.rs` | `recipes\pictures`. The picture of a recipe that was added is in `media\covers` |
| Any recipe page (its JSON-LD), and yt-dlp for the words of a TikTok or YouTube video | A recipe from a link, in Meals > Discover | `recipe_link.rs` | `recipes\pictures` |
| Openverse, `api.openverse.org/v1/images` (few questions a day without a key) | Free pictures in the picture picker, with maker and licence | `covers/openverse.rs` | the chosen one in `media\covers` |
| Steam `IStoreQueryService`, the store list for programs | For you and Games > Discover | `foryou.rs`, `discover.rs` | `foryou.md`, `discover` |
| Anthropic's sitemap, and the head of each new post | AI, in Updates | `updates/ai.rs` | the day's page in `updates` |
| open-meteo.com, weather by the hour | Travel plans, and three ideas for a date in Self-care | `travel.rs`, `dates.rs` | nothing |
| The feeds in `rss_feeds`, over https | From your feeds, in Updates | `updates/rows.rs` | the same |

## Settings keys

All 95 keys of `settings.json`, at version 23.4.5. Each one is on the allowlist in `settings.rs` `merge()`, with a check of its value. A key that is missing there is refused, so a key that is lost there stops its switch. `tests/settings-keys.test.mjs` holds this list and the allowlist together.

| Key | What it holds |
|---|---|
| **The app** | |
| `user_name`, `text_size`, `menu` | The name in the greeting, how large the text is, the menu at the top or the side |
| `hidden_pages`, `pages_away` | Pages that were hidden, and pages that were put away after long without use |
| `cards`, `today_order`, `today_hidden` | The cards of each page in their order, and the parts of Overview from before that |
| `home_dir`, `backup_dir` | The folder in the place of OneDrive, the folder backups go to |
| `evening_at`, `evening_done` | When the evening page asks, and when it was done last |
| `sounds`, `autocorrect` | The small sounds, words put right while typing |
| `make_folders` | The folders Claude and OpenCode may be opened in |
| **Looks** | |
| `background`, `wall_own`, `wall_tune`, `wall_edges` | The wallpaper, the owner's own one, its sliders, the dark edges |
| `glass`, `glass_kind`, `glass_clear` | Glass on or off, frosted or liquid, how clear |
| `font`, `word_glow`, `anim_speed` | The font, the light behind words, how quick things move |
| `idle`, `idle_minutes`, `idle_every`, `idle_out`, `idle_off` | The idle screen: on, after how long, minutes between scenes, scenes and animals taken out |
| **Calendar, clock, Map** | |
| `calendars_hidden`, `calendar_kinds_hidden`, `calendar_colors`, `calendar_scroll` | What Calendar shows, its colours, the wheel goes to the next day, week or month |
| `countdown` | The event the countdown goes to |
| `alarm_loud`, `alarm_awake` | An alarm rings when the sound is off, and the laptop stays awake for it while it is plugged in |
| `position`, `say_leave`, `map_no_place` | May Windows say where the laptop is, "Time to leave", events that need no place |
| **Updates and weather** | |
| `updates_topics`, `updates_cities`, `weather_town` | The parts of Updates, the cities, the town for the weather |
| `news_likes`, `news_countries`, `rss_feeds` | What the owner likes, one to three countries, up to 20 own feeds over https |
| **Media and Photos** | |
| `services`, `services_country` | The streaming services the owner has, and the country they are asked for |
| `media_off` | Series taken off "Continue watching", until their place changes |
| `media_folders`, `music_folders`, `music_lately` | Other folders for screenshots and clips, for own songs, and the row of songs played lately |
| `phone_photos` | New photos in the phone's folder come in by themselves |
| **Jarvis and what may go to Claude** | |
| `jarvis_claude`, `jarvis_model`, `jarvis_voice` | Jarvis may ask Claude, which model, which voice |
| `jarvis_calendar`, `jarvis_picture`, `jarvis_memory`, `jarvis_now`, `jarvis_plan` | One switch for each more thing that he may see or do |
| `brain_folders`, `brain_shut` | More folders of the second brain, and what of it he does not see |
| `foryou_claude`, `shopping_claude` | For you and Shopping may ask Claude |
| **Dictation** | |
| `dictation_claude`, `dictation_live`, `dictation_commands` | The clean-up with Claude, words that come while speaking, spoken slash commands |
| **PC, pill, cat** | |
| `capture`, `playtime`, `updates_auto` | Screenshots, clips and recording; the time in games; apps that update by themselves |
| `pill`, `pill_blur`, `pill_says` | The colours of the pill, the blur behind it, what it says |
| `pet_on`, `pet`, `pet_size`, `pet_solid`, `pet_own` | The cat: on, which animal, how large, how solid, an own one |
| `pet_collar`, `pet_wear`, `pet_dye`, `pet_daily` | Its collar, clothes and their colour, another one each day |
| `pet_pace`, `pet_ball`, `pet_off`, `pet_games` | Its mood, the ball as pointer, moves that are off, whether it goes away in games |
| **Of older versions** | Nothing reads them, and an old file with them is no error |
| `daylight`, `daylight_sun`, `delight`, `updates_claude`, `jarvis_quick`, `tab_icons`, `tab_icons_phone`, `shopping_wait` | |

## Caches

- No image cache is wiped or made invalid as a whole. `covers-small` is made again when it is needed.
- `media\covers` files stay until the owner picks another picture. `media\covers\off.md` is honoured by every source of covers.
- A new source of covers only adds, in the names that are there already.
