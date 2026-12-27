mod calendar;
mod capture;
mod notes;
mod plan;
mod projects;
mod vision;
mod mind;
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
mod phone;
mod devices;
mod gym;
mod money;
mod overview;
mod dictation;
mod documents;
mod away;
mod pill;
mod games;
mod private;
mod hide;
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
mod menu;
mod tasks;
mod volume;
mod weather;
mod wellbeing;
mod foryou;
mod spell;
mod apps;
mod jarvis;
mod jarvis_more;
mod jarvis_read;
mod jarvis_tools;
mod pc;
mod updates;
mod wall;
mod services;
mod papers;
mod near;
mod faces;
mod things;
mod cut;
mod photoadd;
mod intro;
mod shop;
mod place;
mod music;
mod make;
mod closing;
mod term;
mod clipedit;
mod ytpost;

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

fn on_real_data(test: bool, onedrive: &std::path::Path) -> bool { test && !onedrive.join("test-data.txt").is_file() }

#[test]
fn a_test_start_never_opens_on_real_data() {
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/sample");
    assert!(!on_real_data(true, &sample) && on_real_data(true, &sample.join("02_Files")) && !on_real_data(false, &sample.join("02_Files")));
}

/// Wry's own flags, plus the network service inside the browser process: one process fewer, about 25 MB. The same for each
/// window: WebView2 opens no second one with other flags.
pub(crate) const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --enable-features=NetworkServiceInProcess2,SpellCheckCustomDictionaryAPI";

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
            gym::gym_routines, gym::gym_save_routines, gym::gym_sessions, gym::gym_save_session, gym::gym_summary,
            settings::settings_get, settings::settings_set, settings::settings_info, settings::settings_open, settings::settings_startup, tasks::task_decide, tasks::task_admin_approve, tasks::tasks_admin_info, tasks::tasks_admin_setup, tasks::tasks_waiting, phone::phone_info, phone::phone_create, health::backup_info, health::backup_now, health::backup_pick, health::health_check, health::health_fix, glass::window_glass,
            dictation::words::dict_words, dictation::words::dict_learn,
            money::money_plan, money::money_plan_add, money::money_plan_edit, money::money_plan_remove, money::money_savings, money::money_all, money::money_remove, money::money_set_cat, money::money_accounts, money::money_balance_set, money::money_more, money::money_answer, money::money_back_set,
            plan::plan_goals, plan::plan_goal_create, plan::plan_goal_archive, plan::plan_todos, plan::plan_item_add, plan::plan_item_set, plan::plan_item_done, plan::plan_item_remove, library::library_scan, library::show_kind, library::clips_scan, library::thumb_save, library::clip_delete, library::youtube_delete, recycle::bin_list, recycle::bin_restore, games::games_installed, games::games_launch, private::private_state, private::private_set_pin, private::private_unlock, private::private_lock, private::private_list, private::private_hide, private::private_restore, covers::covers_list, covers::cover_thumb, covers::cover_steam, covers::cover_search, covers::cover_web, covers::cover_save, covers::cover_save_bytes, covers::cover_remove, library::clips_recycle, library::progress_list, library::progress_set, library::library_subs, convert::convert_start, convert::convert_cancel, convert::convert_status, youtube::yt_start, youtube::yt_cancel, youtube::yt_status, youtube::yt_check, library::focus_beats,
            photos::photos_scan, photos::photos_cached, photos::photos_review, photos::photos_recycle, previews::photo_preview, photos::media_rename, photos::media_title, photos::media_copy,
            media::media_list, media::media_add, media::media_move, media::media_step, media::media_rate, media::media_hours, media::media_remove, media::media_tidy, media::media_done, history::history_list, history::history_add, history::history_edit, history::history_rate, history::history_remove,
            wellbeing::wb_selfcare, wellbeing::wb_selfcare_tick, wellbeing::wb_sc_add, wellbeing::wb_sc_remove, wellbeing::wb_sc_rename, wellbeing::wb_sc_routine_add, wellbeing::wb_sc_routine_drop,
            wellbeing::wb_recipes, wellbeing::wb_recipe_create, wellbeing::wb_recipe_save, wellbeing::wb_groceries, wellbeing::wb_grocery_add, wellbeing::wb_grocery_set, wellbeing::wb_grocery_clear,
            projects::proj_list, projects::proj_create, projects::proj_set, projects::proj_archive,
            vision::vision_board, vision::vision_add_words, vision::vision_add_photo, vision::vision_add_from_photos, vision::vision_photo, vision::vision_remove,
            mind::journal_list, mind::journal_read, mind::journal_save, mind::notes_list, mind::notes_save, mind::notes_mtime, mind::notes_archive, mind::reset_read, mind::reset_tick, mind::reset_save, mind::reset_step_add, mind::reset_step_rename, mind::reset_step_remove,
            home::home_cleaning, home::home_job_add, home::home_job_set, home::home_job_done, home::home_job_remove, home::home_closet, home::home_closet_add, home::home_closet_remove, home::home_closet_photo_add, home::home_closet_photo, home::open_link,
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
            life::life_trip_set, life::life_list_rename, life::life_check_edit, plan::plan_goal_set, wellbeing::wb_recipe_remove,
            channels::channels_list, channels::channels_look, channels::channels_add, channels::channels_set, channels::channels_remove, channels::channels_here, channels::channels_get, channels::channels_all, channels::channels_stop, channels::channels_now, channels::channels_drop, channels::channels_keep, channels::work::channels_check,
            updates::updates_today, updates::updates_make, updates::updates_more, updates::updates_less, updates::updates_keep,
            updates::fresh::updates_weather, updates::fresh::updates_cities, updates::fresh::updates_set_cities,
            pc::clip_to_open,
            home::home_closet_set,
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
            updates::small::updates_driver,
            money::money_import,
            money::money_balance_drop, money::money_account_words, money::money_twice_set,
            documents::documents_state, documents::documents_list, documents::documents_add, documents::documents_set, documents::documents_small, documents::documents_picture, documents::documents_pages, documents::documents_copy_out, documents::documents_delete, documents::documents_undelete, documents::documents_code, documents::documents_code_use, documents::documents_due, documents::documents_screen,
            private::private_shut, documents::documents_code_kept, documents::documents_code_save,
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
            music::music_lists, music::music_start_add, music::music_start_picture, music::music_station_add, music::music_rename, music::music_move, music::music_remove, music::music_open,
            music::music_folders, music::music_folder_add, music::music_folder_remove, music::music_songs, music::music_radio_find,
            music::music_now, music::music_now_stop, music::music_now_cover, music::music_now_do,
            shopping::shopping, shopping::shopping_add, shopping::shopping_set, shopping::shopping_move, shopping::shopping_remove, shopping::shopping_read_link, shopping::shopping_got, shopping::shopping_ungot, shopping::shopping_let_go, shopping::shopping_back,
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
            pc::bin::bin_windows, pc::bin::bin_private, pc::bin::bin_peek, pc::bin::bin_back, pc::bin::bin_open_windows,
            closing::window_closing,
            away::window_seen, away::window_rest,
            vision::vision_places,
            review::review_state, review::review_start, review::review_stop, review::review_list, review::review_have, review::review_twin, previews::review_small, review::review_keep, review::review_delete, review::review_hide, review::review_undo,
            previews::previews_back,
            photos::photos_ready,
            near::near_remove,
            captures::capture_folder, captures::capture_folder_drop,
            youtube::yt_forget,
            dictation::words::dict_mine_set, dictation::words::dict_mine_remove,
            term::term_apps, term::term_open, term::term_write, term::term_size, term::term_end,
            life::life_person_tag, life::life_person_new, life::life_person_note, life::life_gift_add, life::life_gift_set, life::life_gift_remove,
            faces::faces_state, faces::faces_start, faces::faces_stop, faces::faces_clear, faces::faces_page, faces::faces_photos, faces::faces_face, faces::faces_name, faces::faces_same, faces::faces_not, faces::faces_hide, faces::faces_unname, faces::faces_back,
            review::review_better, review::review_replace,
            pill::over::pill_over, pill::over::pill_over_set,
            money::waiting::money_waiting, money::waiting::money_waiting_read, money::waiting::money_waiting_said,
            faces::faces_named,
            money::money_account_add, money::money_account_drop,
            clipedit::clip_edit, clipedit::clip_edit_pct, clipedit::clip_edit_stop,
            ytpost::post_state, ytpost::post_job, ytpost::post_app, ytpost::post_connect, ytpost::post_connect_stop, ytpost::post_off, ytpost::post_start, ytpost::post_stop,
            things::things_state, things::things_start, things::things_stop, things::things_find, things::things_top, things::things_of,
            homedir::home_folder, homedir::home_folder_set, homedir::home_folder_pick,
            learning::own::learning_course_new, learning::own::learning_course_set, learning::own::learning_course_remove, learning::own::learning_lesson_save, learning::own::learning_lesson_move, learning::own::learning_lesson_remove,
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
            make::watch(w.app_handle());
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
    match arg.as_deref() {
        Some("--ui") => { calendar::start_test(); return run_ui() }
        Some("--pill-demo") => return pill::demo(),
        Some("--pill-time") => return pill::time(),
        Some("--pill-over") => return pill::over::run(std::env::args().nth(2)),
        Some("--pill-over-set" | "--pill-over-drop") => {
            let done = if arg.as_deref() == Some("--pill-over-set") { pill::over::install() } else { pill::over::remove() };
            if let Err(e) = done { eprintln!("Failed: {e}"); std::process::exit(1) }
            return;
        }
        Some("--pill-blur-test") => return pill::probe::run(),
        Some("--dictate-file") => return dictation::dictate_file(std::env::args().nth(2)),
        Some("--link-test") => { calendar::start_test(); return link::test_run(std::env::args().nth(2)) }
        // The elevated task runner, and its one-time install.
        Some("--admin-tasks") => return tasks::admin_main(),
        Some("--install-admin") => {
            match tasks::install_admin() {
                Ok(()) => println!("Created {}", tasks::ADMIN_TASK),
                Err(e) => { eprintln!("Failed: {e}"); std::process::exit(1) }
            }
            return;
        }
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
            tasks::start();
            phone::start();
            pill::start();
            pill::levels::start();
            volume::start();
            devices::start();
            foryou::start();
            channels::start();
            shopping::start();
            updates::start();
            link::start(app.handle().clone());
            jarvis::start();
            // Only the installed app holds keys, updates apps, counts playtime, reminds, listens for Alt+Space, finishes deletes in the calendar and makes better previews by itself. A test build does not.
            if !apps::PRETEND.load(std::sync::atomic::Ordering::Relaxed) { dictation::start(); pc::start(); apps::start(); remind::start(); calendar::start(); previews::start(); faces::start(); things::start(); }
            else { calendar::start_test(); }
            if !quiet {
                let _ = open_ui(&[]);
            }
            Ok(())
        })
        .build(data_context())
        .expect("error while building Life OS");

    // No windows live here, so Tauri would end at once: keep running until Quit.
    app.run(|_, e| {
        if let RunEvent::ExitRequested { code: None, api, .. } = e {
            api.prevent_exit();
        }
    });
}

/// The window saves and closes first. One that stays open, because some words are in no file, keeps Life OS running.
fn quit_all(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if !closing::close_windows() { return; }
        if let Some(mut c) = OPENED.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = c.kill(); // one that has no window yet
        }
        claude::used::settle();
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
