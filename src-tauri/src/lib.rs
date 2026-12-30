mod calendar;
mod capture;
mod notes;
mod plan;
mod projects;
mod mind;
mod dump;
mod search;
mod ask;
mod library;
mod captures;
mod link;
mod convert;
mod youtube;
mod channels;
mod photos;
mod previews;
mod media;
mod history;
mod home;
mod homedir;
mod life;
mod claude;
mod code;
mod learning;
mod perf;
mod pet;
mod phone;
mod pictures;
mod devices;
mod gym;
mod money;
mod overview;
mod dictation;
mod documents;
mod away;
mod pill;
mod games;
mod discover;
mod endless;
mod recipes;
mod recipe_link;
mod freegames;
mod sponsor;
mod private;
mod vault;
mod hide;
mod hook;
mod covers;
mod recycle;
mod review;
mod remind;
mod health;
mod settings;
mod shopping;
mod shelf;
mod picker;
mod addfiles;
mod albums;
mod stream;
mod glass;
mod goals;
mod menu;
mod tasks;
mod volume;
mod weather;
mod wellbeing;
mod foryou;
mod spell;
mod apps;
mod jarvis;
mod voice;
mod online;
mod travel;
mod dates;
mod jarvis_more;
mod jarvis_read;
mod jarvis_do;
mod jarvis_tools;
mod pc;
mod updates;
mod wall;
mod services;
mod papers;
mod near;
mod faces;
mod things;
mod turns;
mod doubles;
mod cut;
mod fault;
mod photoadd;
mod intro;
mod shop;
mod place;
mod music;
mod make;
mod closing;
mod term;
mod scan;
mod here;
mod places;
mod brain;
mod scanner;
mod clipedit;
mod clock;
mod ytpost;
mod crash;
mod sections;
mod thin;

use std::process::{Child, Command};
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Listener, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder,
};

// Two processes from one exe. The background one holds the tray, the task runner and,
// later, hotkeys and the pill, with no web view. The window runs as `--ui`; closing it
// ends that process, so the web engine's memory goes with it.

/// Set in the window's process, however it started. Work that clears things away runs only there: the background
/// process answers the same commands for the phone, which never empties anything.
static IS_WINDOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(crate) fn in_window() -> bool { IS_WINDOW.load(std::sync::atomic::Ordering::Relaxed) }

#[test]
fn only_the_window_process_clears_things_away() {
    assert!(!in_window());
    let lib = include_str!("lib.rs");
    let ui = &lib[lib.find("\nfn run_ui() {").unwrap()..];
    assert!(ui.lines().nth(2).unwrap().contains("IS_WINDOW.store(true"), "before anything else in the window process");
    assert_eq!(lib.matches(concat!("IS_WINDOW", ".store(true")).count(), 2, "set in one place, and named in this test");
    for (file, before) in [(include_str!("recycle.rs"), "fn bin_list"), (include_str!("library.rs"), "fn library_scan")] {
        let f = &file[file.find(before).unwrap()..];
        assert!(f[..f.find("\n}").unwrap()].contains("in_window()"), "{before}");
    }
}

/// One copy of the packed pages for every way the exe starts.
fn context() -> tauri::Context {
    tauri::generate_context!()
}

/// The same, for the two starts that work on his files. A test window (LIFEOS_CALENDAR_MOCK), a build with another name and a
/// debug build stop here on the real OneDrive folder: a test plays, moves and deletes files.
fn data_context() -> tauri::Context {
    let mut c = context();
    if let Some(name) = test_name(&c.config().identifier, std::env::var("LIFEOS_E2E_ID").ok().as_deref()) { c.config_mut().identifier = name; }
    let test = cfg!(debug_assertions) || c.config().identifier != "app.lifeos.desktop" || std::env::var_os("LIFEOS_CALENDAR_MOCK").is_some();
    if on_real_data(test, &library::onedrive()) {
        eprintln!("This is a test start of Life OS. Set OneDrive to a copy of tests/sample, as scripts/e2e/launch.sh does.");
        std::process::exit(2);
    }
    if !test { homedir::follow(); }
    apps::PRETEND.store(test, std::sync::atomic::Ordering::Relaxed);
    c
}
/// Several windows of one test build at the same time: `LIFEOS_E2E_ID=2` makes `com.lifeos.e2e` into `com.lifeos.e2e2`. The name
/// gives a window its own single-instance lock and its own web data folder. No other build looks at it, the user's app least of all.
fn test_name(built_in: &str, id: Option<&str>) -> Option<String> {
    let id = id.filter(|i| matches!(i.as_bytes(), [b'1'..=b'9']))?;
    built_in.starts_with("com.lifeos.e2e").then(|| format!("{built_in}{id}"))
}

#[test]
fn only_a_test_build_takes_another_name() {
    assert_eq!(test_name("com.lifeos.e2e", Some("2")).as_deref(), Some("com.lifeos.e2e2"));
    assert_eq!(test_name("com.lifeos.e2e", None), None);
    for bad in ["", "0", "10", "-1", "a", " 2", "2 ", "../x", "\u{662}"] { assert_eq!(test_name("com.lifeos.e2e", Some(bad)), None, "{bad:?}"); }
    for app in ["app.lifeos.desktop", "app.lifeos.desktop.tour", "x.com.lifeos.e2e"] { assert_eq!(test_name(app, Some("2")), None, "{app}"); }
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    assert_eq!(test_name(conf["identifier"].as_str().unwrap(), Some("2")), None, "the app as it is built for every day");
}

pub(crate) fn on_real_data(test: bool, onedrive: &std::path::Path) -> bool { test && !onedrive.join("test-data.txt").is_file() }

/// The first thing of every start, before anything is written: LIFEOS_CALENDAR_MOCK switches on all that is made up (the calendar, updates,
/// For you, YouTube, Claude's answers, the PIN), so both folders must be a test's own. The folder is looked at before anything made up is written.
fn no_mock_on_real_data() {
    if std::env::var_os("LIFEOS_CALENDAR_MOCK").is_none() { return; }
    let local = |p: std::path::PathBuf| p.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase();
    let real = tasks::known(&windows::Win32::UI::Shell::FOLDERID_LocalAppData).map(local);
    let mine = std::env::var_os("LOCALAPPDATA").map(|p| local(p.into()));
    if on_real_data(true, &library::onedrive()) || mine.is_none() || mine == real {
        eprintln!("LIFEOS_CALENDAR_MOCK is only for a test: set OneDrive to a copy of tests/sample and LOCALAPPDATA to a folder in it, as scripts/e2e/launch.sh does.");
        std::process::exit(2);
    }
}

/// No start may reach made-up data before that look.
#[test]
fn the_look_at_the_folder_comes_before_anything_made_up() {
    let all = include_str!("lib.rs");
    let run = &all[all.find("pub fn run() {").unwrap()..];
    assert!(run.find("no_mock_on_real_data();").unwrap() < run.find("match arg").unwrap());
}

#[test]
fn a_test_start_never_opens_on_real_data() {
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/sample");
    assert!(!on_real_data(true, &sample) && on_real_data(true, &sample.join("02_Files")) && !on_real_data(false, &sample.join("02_Files")));
}

/// Wry's own flags, plus the network service inside the browser process: one process fewer, about 25 MB. The same for each
/// window: WebView2 opens no second one with other flags. The last two are limits for pictures already seen and for the page as it lies
/// on the graphics chip: without them both grow very large on a chip that takes its memory from the RAM.
pub(crate) const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --enable-features=NetworkServiceInProcess2,SpellCheckCustomDictionaryAPI --force-gpu-mem-discardable-limit-mb=96 --force-gpu-mem-available-mb=256";

/// The window process. Its own single-instance lock means a second `--ui` only
/// brings the open window forward.
fn run_ui() {
    IS_WINDOW.store(true, std::sync::atomic::Ordering::Relaxed);
    pill::post::keep_page(std::env::args());
    pc::keep_clip(std::env::args());
    tauri::Builder::default()
        .register_asynchronous_uri_scheme_protocol("stream", stream::handle)
        .register_asynchronous_uri_scheme_protocol("tool", make::frame::handle)
        // Tauri's own bridge to the commands, but for the page alone: on Windows it would reach into every frame.
        .invoke_system(make::frame::BRIDGE)
        .register_asynchronous_uri_scheme_protocol("bin", pc::bin::serve::handle)
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            // A click on the pill asks for a page: the window takes it with `pill_page`.
            pill::post::keep_page(args.clone());
            // A press on a screenshot, clip or recording: its page takes the file with `clip_to_open`.
            if pc::keep_clip(args) { let _ = app.emit("clip-open", ()); }
            closing::back();
            let _ = app.emit("go", ());
            closing::front(app);
        }))
        // Closing the window ends this process, and the web engine's memory with it. The typed words are saved first.
        .on_window_event(|w, e| match e {
            // Alt+F4 on a small window, such as the pill, is not the end of Life OS.
            tauri::WindowEvent::CloseRequested { api, .. } if w.label() != "main" => api.prevent_close(),
            tauri::WindowEvent::CloseRequested { api, .. } => { api.prevent_close(); closing::ask(w.app_handle()) }
            tauri::WindowEvent::Resized(_) if w.label() == "main" => {
                // Made small, the web view gives memory back (away.rs, `spare`); restored, it comes back.
                let (low, was) = (w.is_minimized().unwrap_or(false), away::SMALL.load(std::sync::atomic::Ordering::Relaxed));
                // The page is not told that it cannot be seen, so what is behind the PIN locks from here.
                if low && !was { private::shut(Some(w.app_handle().clone()), false); }
                if was != low
                    && let Some(v) = w.app_handle().get_webview_window("main")
                {
                    away::spare(&v, &away::SMALL, low);
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            calendar::calendar_list,
            calendar::calendar_events,
            calendar::calendar_saved,
            calendar::calendar_cached_at,
            calendar::calendar_create,
            calendar::calendar_update,
            calendar::calendar_delete,
            calendar::calendar_sign_in,
            notes::read_day,
            notes::write_day,
            addfiles::media_add_files, shelf::shelf_list, shelf::shelf_restore, notes::read_goals, notes::goals_add, notes::goals_set, notes::goals_remove,
            notes::append_inbox,
            search::search_data,
            overview::overview_summary,
            gym::gym_routines, gym::gym_save_routines, gym::gym_sessions, gym::gym_save_session, gym::gym_summary, gym::gym_review, gym::gym_rename, gym::gym_renamed, gym::gym_rename_back,
            settings::settings_get, settings::settings_set, settings::settings_info, settings::settings_open, tasks::task_decide, tasks::task_admin_approve, tasks::tasks_admin_info, tasks::tasks_admin_setup, tasks::tasks_waiting, phone::phone_info, phone::phone_create, health::backup_info, health::backup_now, health::backup_pick, health::health_check, health::health_fix, glass::window_glass,
            dictation::words::dict_words, dictation::words::dict_learn,
            money::money_plan, money::money_plan_add, money::money_plan_edit, money::money_plan_remove, money::money_all, money::money_remove, money::money_set_cat, money::money_accounts, money::money_balance_set, money::money_more, money::money_back_set,
            plan::plan_todos, plan::plan_item_add, plan::plan_item_set, plan::plan_item_done, plan::plan_item_remove, library::library_scan, library::show_kind, library::clips_scan, library::thumb_save, library::clip_delete, library::youtube_delete, recycle::bin_list, recycle::bin_restore, games::games_installed, games::games_launch, private::private_state, private::private_set_pin, private::private_unlock, private::private_lock, private::private_list, private::private_hide, private::private_restore, covers::covers_list, covers::cover_thumb, covers::cover_steam, covers::cover_search, covers::cover_web, covers::cover_save, covers::cover_save_bytes, covers::cover_remove, library::clips_recycle, library::progress_list, library::progress_set, library::library_subs, convert::convert_start, convert::convert_cancel, convert::convert_status, youtube::yt_start, youtube::yt_cancel, youtube::yt_status, youtube::yt_check, library::focus_beats,
            photos::photos_scan, photos::photos_cached, photos::photos_review, photos::photos_recycle, previews::photo_preview, photos::media_rename, photos::media_title, photos::media_copy,
            media::media_list, media::media_add, media::media_move, media::media_step, media::media_rate, media::media_hours, media::media_remove, media::media_tidy, media::media_done, history::history_list, history::history_add, history::history_edit, history::history_rate, history::history_remove,
            wellbeing::wb_selfcare, wellbeing::wb_selfcare_tick, wellbeing::wb_sc_add, wellbeing::wb_sc_remove, wellbeing::wb_sc_rename, wellbeing::wb_sc_routine_add, wellbeing::wb_sc_routine_drop,
            wellbeing::wb_recipes, wellbeing::wb_recipe_create, wellbeing::wb_recipe_save, wellbeing::wb_groceries, wellbeing::wb_grocery_add, wellbeing::wb_grocery_set, wellbeing::wb_grocery_clear,
            projects::proj_list, projects::proj_create, projects::proj_set, projects::proj_archive,
            mind::journal_list, mind::journal_read, mind::journal_save, mind::notes_list, mind::notes_save, mind::notes_mtime, mind::notes_archive, mind::reset_read, mind::reset_tick, mind::reset_save, mind::reset_step_add, mind::reset_step_rename, mind::reset_step_remove,
            home::home_cleaning, home::home_job_add, home::home_job_set, home::home_job_done, home::home_job_remove, home::open_link,
            learning::learning_index, learning::learning_lesson, learning::learning_mark,
            code::code_load, code::code_save, code::code_skipped, code::code_skip, code::code_run, code::code_ask,
            life::life_people, life::life_person_add, life::life_person_set, life::life_person_remove, life::life_trips, life::life_trip_create, life::life_trip_archive, life::life_trip_plan,
            life::life_lists, life::life_list_create, life::life_list_archive, life::life_check_add, life::life_check_set, life::life_check_remove,
            plan::plan_habits, plan::plan_habit_add, plan::plan_habit_remove, plan::plan_habit_ticks, plan::plan_habit_set, plan::plan_focus, plan::plan_focus_log, plan::plan_year, plan::plan_year_save,
            albums::albums_list, albums::album_add, albums::album_take, albums::album_cover, albums::album_rename, albums::album_delete,
            weather::weather,
            ask::ask_notes, ask::ask_examples,
            dictation::mic::dictation_recording,
            foryou::foryou_list, foryou::foryou_refuse, foryou::foryou_fresh, foryou::foryou_status, foryou::foryou_playing, covers::cover_keep,
            youtube::trailer_find,
            covers::cover_steam_art,
            life::life_trip_back,
            wellbeing::wb_food, wellbeing::wb_food_add, wellbeing::wb_food_set, wellbeing::wb_food_remove, wellbeing::wb_food_clear, wellbeing::wb_idea_away,
            spell::spell_other, dictation::words::dict_spell_add,
            link::link_info, link::link_set, link::link_pair, link::link_pair_stop, link::link_remove,
            apps::installed::apps_list, apps::installed::apps_measure, apps::installed::app_open, apps::installed::app_uninstall, apps::installed::apps_settings,
            apps::updates::updates_last, apps::updates::updates_check, apps::updates::updates_run, apps::updates::updates_hold, apps::playtime::playtime_list,
            jarvis::jarvis_send, jarvis::jarvis_stop, jarvis::jarvis_chats, jarvis::jarvis_open, jarvis::jarvis_card,
            pc::capture_state, pc::capture_last, pc::capture_open,
            pc::startup::startup_list, pc::startup::startup_set,
            pill::post::pill_say, pill::post::pill_unsay, pill::post::pill_page, pill::said::pill_said,
            projects::proj_move,
            apps::icons::app_icons, apps::installed::apps_mark, apps::installed::apps_folders, apps::installed::apps_folder_add, apps::installed::apps_folder_remove,
            pc::startup::startup_take_out, pc::startup::startup_undo,
            home::home_job_undone, life::life_person_back, calendar::calendar_delete_later, calendar::calendar_undelete,
            life::life_trip_set, life::life_list_rename, life::life_check_edit, wellbeing::wb_recipe_remove,
            channels::channels_list, channels::channels_look, channels::channels_add, channels::channels_set, channels::channels_remove, channels::channels_here, channels::channels_get, channels::channels_all, channels::channels_stop, channels::channels_now, channels::channels_drop, channels::channels_keep, channels::work::channels_check,
            updates::updates_today, updates::updates_make, updates::updates_more, updates::updates_less, updates::updates_keep,
            updates::fresh::updates_weather, updates::fresh::updates_cities, updates::fresh::updates_set_cities,
            pc::clip_to_open,
            services::services_saved, services::services_find, services::services_search, services::services_picture, services::services_places, services::services_place_set, services::services_key, services::services_key_set,
            near::near_dates,
            life::life_put_back,
            overview::low_days, overview::low_day_set, overview::low_day_tick,
            calendar::calendar_repeat,
            calendar::calendar_repeat_end,
            calendar::calendar_pauses, calendar::calendar_pause, calendar::calendar_pause_off, calendar::calendar_add, calendar::calendar_rename,
            calendar::calendar_home, calendar::calendar_copy, calendar::calendar_start_empty,
            previews::previews_rest,
            library::library_pages, games::games_store,
            wall::walls_list, wall::wall_save,
            intro::intro_find,
            life::life_list_pin, life::life_list_clear, life::life_swap,
            mind::journal_find,
            wellbeing::wb_grocery_remove, wellbeing::wb_put_away, wellbeing::wb_put_back, wellbeing::wb_usual, wellbeing::wb_usual_add, wellbeing::wb_usual_remove,
            jarvis::jarvis_send_picture, jarvis_more::jarvis_list, jarvis_more::jarvis_list_set, jarvis_more::jarvis_now, jarvis_more::jarvis_plan,
            private::private_undo, private::private_album_hide, private::private_album_show, private::private_album_delete, private::private_album_edit,
            covers::cover_move,
            covers::cover_key, covers::cover_key_set,
            cut::media_cut,
            money::money_import,
            money::money_balance_drop, money::money_account_words, money::money_twice_set,
            documents::documents_list, documents::documents_add, documents::documents_set, documents::documents_small, documents::documents_picture, documents::documents_pages, documents::documents_copy_out, documents::documents_delete, documents::documents_undelete, documents::documents_due, documents::documents_screen,
            private::private_shut, private::private_rescue_save, private::private_rescue_use,
            claude::key::claude_key, claude::key::claude_key_set, claude::key::claude_key_check,
            calendar::calendar_left_out,
            place::window_show, place::window_text,
            spell::spell_suggest,
            plan::day_look, plan::day_cooked,
            pc::activity::activity_now, pc::activity::activity_close, pc::activity::activity_force,
            pc::storage::storage_state, pc::storage::storage_open, pc::storage::storage_look, pc::storage::storage_stop, pc::storage::storage_ask, pc::storage::storage_bin, pc::storage::storage_show,
            jarvis::jarvis_rename, jarvis::jarvis_delete, jarvis::jarvis_undelete,
            photoadd::photos_add, photoadd::photos_add_pick, photoadd::photos_add_stop, photoadd::photos_add_undo, photoadd::photos_add_date, photoadd::preview_shapes,
            photoadd::photos_add_heard,
            dictation::ear::jarvis_mic_start, dictation::ear::jarvis_mic_stop,
            music::music_lists, music::music_start_add, music::music_start_picture, music::music_rename, music::music_move, music::music_remove, music::music_open,
            music::music_folders, music::music_folder_add, music::music_folder_remove, music::music_songs,
            music::music_now, music::music_now_stop, music::music_now_cover, music::music_now_do,
            shopping::shopping, shopping::shopping_add, shopping::shopping_set, shopping::shopping_move, shopping::shopping_remove, shopping::shopping_read_link, shopping::shopping_got, shopping::shopping_let_go, shopping::shopping_back,
            shopping::shopping_album_add, shopping::shopping_album_rename, shopping::shopping_album_move, shopping::shopping_album_remove, shopping::shopping_album_back, shopping::shopping_photo_add, shopping::shopping_photo,
            wellbeing::wb_aisles,
            shopping::advice::shopping_facts, shopping::advice::shopping_regret, shopping::advice::shopping_regret_picture, shopping::advice::shopping_next,
            make::make_list,
            make::make_job,
            make::make_send,
            make::make_stop,
            make::make_looked,
            make::make_show,
            make::make_kept,
            make::make_keep,
            make::make_step,
            make::make_rename,
            make::make_copy,
            make::make_remove,
            make::make_apps,
            make::make_folder_pick,
            make::make_open,
            pc::bin::bin_windows, pc::bin::bin_private, pc::bin::bin_peek, pc::bin::bin_back,
            closing::window_closing,
            away::window_seen, away::window_rest,
            review::review_state, review::review_start, review::review_stop,
            previews::previews_back,
            photos::photos_ready,
            near::near_remove,
            captures::capture_folder, captures::capture_folder_drop,
            youtube::yt_forget,
            dictation::words::dict_mine_set, dictation::words::dict_mine_remove,
            term::term_apps, term::term_open, term::term_write, term::term_size, term::term_end,
            life::life_person_tag, life::life_person_new, life::life_person_note, life::life_gift_add, life::life_gift_set, life::life_gift_remove,
            faces::faces_state, faces::faces_clear, faces::faces_page, faces::faces_photos, faces::faces_face, faces::faces_name, faces::faces_same, faces::faces_not, faces::faces_hide, faces::faces_unname, faces::faces_back,
            pill::over::pill_over, pill::over::pill_over_set,
            money::waiting::money_waiting, money::waiting::money_waiting_read, money::waiting::money_waiting_said,
            faces::faces_named, faces::faces_in, faces::faces_who,
            money::money_account_add, money::money_account_drop,
            money::papers::money_papers, money::papers::money_paper_keep, money::papers::money_papers_told, money::papers::money_paper_read, money::papers::money_paper_pages, money::papers::money_paper_page, money::papers::money_paper_drop,
            clipedit::clip_edit, clipedit::clip_edit_pct, clipedit::clip_edit_stop,
            ytpost::post_state, ytpost::post_job, ytpost::post_app, ytpost::post_connect, ytpost::post_connect_stop, ytpost::post_off, ytpost::post_start, ytpost::post_stop,
            things::things_find, things::things_top, things::things_of,
            homedir::home_folder, homedir::home_folder_set, homedir::home_folder_pick,
            learning::own::learning_course_new, learning::own::learning_course_set, learning::own::learning_course_remove, learning::own::learning_lesson_save, learning::own::learning_lesson_move, learning::own::learning_lesson_remove,
            media::media_undone,
            review::review_add, review::review_add_stop, review::review_add_back, review::review_came,
            faces::faces_strangers,
            recycle::bin_restore_many,
            pc::bin::bin_empty,
            cut::media_uncut,
            doubles::doubles_state, doubles::doubles_hold, doubles::doubles_list, doubles::doubles_moments, doubles::doubles_count, doubles::doubles_keep, doubles::doubles_clean, doubles::doubles_back,
            photos::photos_long,
            pet::pet_state, pet::pet_set, pet::pet_faces, pet::pet_do, pet::pet_scene, pet::pet_still,
            learning::theory::theory_state, learning::theory::theory_save,
            music::music_lyrics,
            discover::discover_list, discover::discover_fresh, discover::discover_kind, discover::discover_find, discover::discover_game, discover::discover_picture,
            covers::blurb::title_blurb,
            apps::used::apps_used,
            freegames::free_games,
            sponsor::sponsor_find,
            scan::scan_state, scan::scan_start, scan::scan_stop, scan::scan_speed, scan::scan_auto,
            things::things_groups,
            online::online_doing, online::online_so_far, online::online_stop,
            shopping::find::shopping_find,
            shopping::find::protein_find,
            travel::travel_plan, travel::travel_zone, life::life_trip_steps_add, life::life_trip_step_set, life::life_trip_place,
            here::here_now, here::here_seen, here::here_of, here::here_windows, brain::brain_list, brain::brain_read, brain::brain_find, brain::me_list, brain::me_set,
            brain::brain_map, brain::memory::memory_read, brain::memory::memory_save, brain::memory::memory_new, brain::memory::memory_rename, brain::memory::memory_remove, brain::memory::memory_take,
            dates::date_ideas,
            music::music_import, music::music_link_look, music::music_spotify_file, music::music_playlists, music::music_playlist_make, music::music_playlist_add, music::music_playlist_out, music::music_playlist_rename, music::music_playlist_move, music::music_playlist_take, music::music_playlist_delete, music::music_ideas,
            home::home_room_rename,
            recipes::recipes_find, recipes::recipes_kind, recipes::recipes_show, recipes::recipes_picture, recipes::recipes_ask, recipes::recipes_add, recipes::wb_recipe_star, recipe_link::recipes_link, recipe_link::recipes_ask_link,
            plan::plan_habit_rename, wellbeing::wb_reword, calendar::calendar_remove, money::money_edit, money::money_account_rename,
            plan::plan_habit_move, plan::plan_focus_edit, plan::plan_focus_remove, music::music_song_name, photoadd::photos_day, photos::media_game,
            dump::dump_list, dump::dump_save, dump::dump_delete, dump::dump_sort, dump::dump_do, dump::dump_undo, dump::dump_move, dictation::flow::dump_mic_start, dictation::flow::cook_mic_start, dictation::flow::dump_mic_stop, dictation::flow::dump_heard, dictation::flow::dump_left, dictation::flow::dump_forget,
            pc::activity::activity_end, pc::activity::activity_quit,
            crash::page_error, crash::page_here,
            endless::endless_rows, endless::endless_picture, endless::endless_find,
            places::places_list, places::places_set, places::places_remove, places::places_event, places::places_way, places::places_days, places::places_find, places::places_look, places::map_piece,
            clock::clock_get, clock::clock_alarm_save, clock::clock_alarm_on, clock::clock_alarm_skip, clock::clock_alarm_remove, clock::clock_timer, clock::clock_quiet,
            sections::section_list, sections::section_make, sections::section_set, sections::section_away, sections::section_part_add, sections::section_part_set, sections::section_part_move, sections::section_part_cut, sections::section_row_add, sections::section_row_set, sections::section_row_cut, sections::section_notes, sections::section_file_pick, sections::section_file_drop, sections::section_file_open, sections::section_file_cut,
            learning::learning_time,
            plan::plan_item_treat,
            pc::activity::activity_pulse,
            updates::rows::airing_today,
            jarvis::jarvis_ask,
            voice::voice_say, voice::voice_hush, voice::voice_state, voice::voice_get, dictation::ear::jarvis_mic_go,
            library::progress_seen, library::progress_unseen,
            shopping::shopping_again,
            photos::media_copy_many,
            wellbeing::wb_sc_move,
            dictation::words::dict_mine_back,
            closing::typed_left, closing::typed_keep,
        ])
        .setup(|app| {
            wall::ready(app.handle());
            perf::mark("setup");
            // Hidden until the page has painted (the page calls show), so no white flash.
            let mut w = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Life OS")
                .inner_size(1280.0, 820.0)
                .decorations(false)
                .transparent(true) // the page covers it, or lets Mica through (glass.rs)
                // Windows paints the new window white once, and under a see-through page that white stays: night looked grey. Black has no alpha here.
                .background_color(tauri::window::Color(0, 0, 0, 0))
                .visible(false)
                // No browser keys (find, print, reload, zoom, devtools) in a release build; the page handles Ctrl+F itself.
                .browser_accelerator_keys(cfg!(debug_assertions))
                .zoom_hotkeys_enabled(false)
                // Ctrl, Shift or middle click on a link would open a bare browser window: links stay in this one.
                .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
                .additional_browser_args(BROWSER_ARGS)
                // Paste in the right-click menu reads the clipboard: without this WebView2 asks first.
                .enable_clipboard_access()
                .center();
            if perf::on() {
                w = w.initialization_script(perf::PAGE_SCRIPT).on_page_load(|_, p| perf::mark(&format!("page_{:?}", p.event())));
                app.listen_any("perf", |e| perf::write(&format!("js\t{}", e.payload())));
            }
            let w = w.build()?;
            menu::off(&w);
            away::watch(&w);
            place::start(&w);
            closing::watch(&w);
            crash::opened(&w);
            make::watch(w.app_handle());
            review::follow();
            perf::mark("built");
            // No Windows fade when the window opens or closes: it is there at once.
            if let Ok(h) = w.hwnd() {
                use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED};
                let off = windows::core::BOOL(1);
                let _ = unsafe { DwmSetWindowAttribute(h, DWMWA_TRANSITIONS_FORCEDISABLED, &off as *const _ as _, 4) };
            }
            Ok(())
        })
        .run(data_context())
        .expect("error while running the Life OS window");
}

/// The app icon at the exact pixels Windows draws for `size` (16 in the tray, 24 on the taskbar) at this screen's scale.
/// Tauri's own icon is one fixed size, which Windows stretched: the tray icon looked blurred at 175%.
fn icon(size: u32) -> tauri::image::Image<'static> {
    let px = size * unsafe { windows::Win32::UI::HiDpi::GetDpiForSystem() } / 96;
    macro_rules! at { ($($s:literal $file:literal)+) => { $( if px <= $s { return tauri::include_image!($file); } )+ } }
    at!(16 "icons/tray/16.png" 20 "icons/tray/20.png" 24 "icons/tray/24.png" 28 "icons/tray/28.png" 32 "icons/tray/32.png" 36 "icons/tray/36.png" 42 "icons/tray/42.png" 48 "icons/tray/48.png" 56 "icons/tray/56.png");
    tauri::include_image!("icons/tray/64.png")
}

pub(crate) fn open_ui(more: &[&str]) -> std::io::Result<()> {
    let mut c = OPENED.lock().unwrap_or_else(|e| e.into_inner());
    // A running window gets the request through its single-instance lock and comes forward.
    let new = Command::new(std::env::current_exe()?).arg("--ui").args(more).spawn()?;
    if c.as_mut().is_none_or(|old| old.try_wait().ok().flatten().is_some()) {
        *c = Some(new);
    }
    Ok(())
}

/// The window this background process opened. Quit closes it.
static OPENED: Mutex<Option<Child>> = Mutex::new(None);

/// Held by the background process while it runs.
pub(crate) const BACKGROUND_LOCK: &str = "Local\\LifeOSDesktop.Background\0";

/// True when this is the only background process. The lock lives until the process ends.
fn first_background(lock: &str) -> bool {
    use windows_sys::Win32::{Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS}, System::Threading::CreateMutexW};
    let name: Vec<u16> = lock.encode_utf16().collect();
    unsafe {
        let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if !h.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            // Not ours: holding it would keep the lock alive after the real background quits.
            CloseHandle(h);
            return false;
        }
        !h.is_null()
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    perf::mark("main");
    let arg = std::env::args().nth(1);
    // Only the name of the way, never what follows it: that can be a file of his.
    crash::listen(arg.as_deref().filter(|a| a.starts_with("--")).unwrap_or("background"));
    no_mock_on_real_data();
    match arg.as_deref() {
        Some("--ui") => { calendar::start_test(); return run_ui() }
        Some("--pill-demo") => return pill::demo(),
        Some("--pill-time") => return pill::time(),
        Some("--pet-time") => return pet::time(),
        Some("--pill-over-set" | "--pill-over-drop") => {
            let done = if arg.as_deref() == Some("--pill-over-set") { pill::over::install() } else { pill::over::remove() };
            if let Err(e) = done { eprintln!("Failed: {e}"); std::process::exit(1) }
            return;
        }
        Some("--pill-blur-test") => return pill::probe::run(),
        Some("--photos-wait" | "--photos-in" | "--photos-back") => std::process::exit(review::outside(&std::env::args().skip(1).collect::<Vec<_>>())),
        Some("--scan") => { let _ = data_context(); return scanner::run() }
        Some("--dictate-file") => return dictation::dictate_file(std::env::args().nth(2)),
        Some("--link-test") => { calendar::start_test(); if std::env::var_os("LIFEOS_SCAN_TEST").is_some() { scanner::keep(); } return link::test_run(std::env::args().nth(2)) }
        // The elevated task runner, and its one-time install.
        Some("--admin-tasks") => return tasks::admin_main(),
        Some("--install-admin") => {
            match tasks::install_admin() {
                Ok(()) => println!("Created {}", tasks::ADMIN_TASK),
                Err(e) => { eprintln!("Failed: {e}"); std::process::exit(1) }
            }
            return;
        }
        Some("--startup-set") => {
            let a: Vec<String> = std::env::args().skip(2).collect();
            std::process::exit(if a.len() == 2 { pc::startup::admin_main(&a[0], &a[1]) } else { 1 });
        }
        Some("--end-task") => std::process::exit(std::env::args().nth(2).map_or(1, |ids| pc::activity::admin_main(&ids))),
        Some("--approve-admin") => {
            let a: Vec<String> = std::env::args().skip(2).collect();
            std::process::exit(if a.len() == 3 { tasks::approve_admin(&a[0], &a[1], &a[2]) } else { 1 });
        }
        _ => {}
    }
    // Launched again while the background runs: just open the window.
    if !first_background(BACKGROUND_LOCK) {
        return run_ui();
    }
    let quiet = arg.as_deref() == Some("--background"); // sign-in start: no window

    let app = tauri::Builder::default()
        .setup(move |app| {
            let open = MenuItem::with_id(app, "open", "Open Life OS", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            TrayIconBuilder::new()
                .icon(icon(16))
                .tooltip("Life OS")
                .menu(&Menu::with_items(app, &[&open, &quit])?)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => { let _ = open_ui(&[]); },
                    "quit" => quit_all(app),
                    _ => {}
                })
                .on_tray_icon_event(|_, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        let _ = open_ui(&[]);
                    }
                })
                .build(app)?;
            goals::start();
            tasks::start();
            phone::start();
            pill::start();
            pill::levels::start();
            // Two programs must not both take the volume keys: a test build leaves them to the installed app.
            if !apps::PRETEND.load(std::sync::atomic::Ordering::Relaxed) { volume::start(); }
            devices::start();
            foryou::start();
            discover::start();
            freegames::start();
            channels::start();
            shopping::start();
            updates::start();
            link::start(app.handle().clone());
            jarvis::start();
            // Only the installed app holds keys, updates apps, counts playtime, reminds, listens for Alt+Space, finishes deletes in the calendar and makes better previews by itself. A test build does not.
            if !apps::PRETEND.load(std::sync::atomic::Ordering::Relaxed) { settings::start_with_windows(); dictation::start(); pc::start(); health::start(); apps::start(); remind::start(); clock::ring::start(); calendar::start(); previews::start(); faces::start(); scanner::keep(); private::start(); }
            else { calendar::start_test(); }
            if !apps::PRETEND.load(std::sync::atomic::Ordering::Relaxed) { pet::start(); }
            if !apps::PRETEND.load(std::sync::atomic::Ordering::Relaxed) { doubles::start(); }
            if !quiet {
                let _ = open_ui(&[]);
            }
            Ok(())
        })
        .build(data_context())
        .expect("error while building Life OS");

    let _ = BACK.set(app.handle().clone());
    // No windows live here, so Tauri would end at once: keep running until Quit.
    app.run(|_, e| {
        if let RunEvent::ExitRequested { code: None, api, .. } = e {
            api.prevent_exit();
        }
    });
}

/// The background process, for a way out that does not come from the clock.
static BACK: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();
pub(crate) fn quit() -> bool { BACK.get().map(quit_all).is_some() }

/// The window saves and closes first. One that stays open, because some words are in no file, keeps Life OS running.
fn quit_all(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if !closing::close_windows() { return; }
        if let Some(mut c) = OPENED.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = c.kill(); // one that has no window yet
        }
        claude::used::settle();
        pet::window::stop();
        app.exit(0);
    });
}

#[cfg(test)]
mod tests {
    /// A command without `(async)` runs on the window's own thread: one that waits for the save lock there would freeze the window.
    #[test]
    fn no_save_waits_on_the_windows_thread() {
        fn look(d: &std::path::Path, bad: &mut Vec<String>) {
            for p in std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()) {
                if p.is_dir() { look(&p, bad); continue; }
                if p.extension().is_none_or(|x| x != "rs") { continue; }
                let text = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
                bad.extend(text.split("\n#[tauri::command]\n").skip(1).filter_map(|c| {
                    let body = c.split("\n}\n").next()?.split("\n#[").next()?;
                    body.contains("saving()").then(|| format!("{}: {}", p.display(), body.lines().next().unwrap_or_default()))
                }));
            }
        }
        let mut bad = vec![];
        look(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut bad);
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn second_launch_lets_go_of_the_lock() {
        use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::{CreateMutexW, OpenMutexW}};
        let lock = format!("Local\\LifeOSDesktop.Test.{}\0", std::process::id());
        let name: Vec<u16> = lock.encode_utf16().collect();
        unsafe {
            let running = CreateMutexW(std::ptr::null(), 0, name.as_ptr()); // the background process
            assert!(!running.is_null());
            assert!(!super::first_background(&lock));
            CloseHandle(running);
            // The background quit: no handle is left, so the next launch is the background again.
            assert!(OpenMutexW(0x0010_0000, 0, name.as_ptr()).is_null()); // SYNCHRONIZE
        }
    }
}

#[cfg(test)]
mod ownfolders;
#[cfg(test)]
mod fuzz;
