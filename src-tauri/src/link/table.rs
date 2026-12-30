//! The commands a paired phone may call, and nothing else. A command that is not here is refused,
//! so a new command stays on the laptop until someone adds it on purpose.
//!
//! Kept off on purpose: machine tasks, install and admin, opening programs and folders, anything that
//! runs a program or code (convert, YouTube, trailers, Code, the terminal of Jarvis), app updates and removal, sign-in and sign-out, backups,
//! settings that send data out, the private folder and its PIN, covers that fetch from a web address,
//! the dictation words, the microphone, and the phone link itself.
//! Jarvis is on it: he only reads the Life OS folder, never a name that starts with `_`, and a change shows as a card.
//! What now?, Plan my day and the small list too, once the laptop said yes to them. A picture is not, also not for Shopping.

use serde::Serialize;
use serde_json::Value;

use crate::*;
use crate::apps::{installed, playtime, updates, used};
use crate::covers::blurb;
use crate::dictation::words;
use crate::learning::own;
use crate::learning::theory;
use crate::pc::{activity, storage};
use crate::shopping::{advice, find};
use crate::updates::rows;
use crate::updates::{self as news, fresh};

/// What a command said: its value, or its own error, both as the window would get them.
pub type Said = Result<Value, Value>;

/// Reads one argument by its Rust name; the pages send camelCase, as Tauri expects.
fn arg<T: serde::de::DeserializeOwned>(args: &Value, name: &str) -> Result<T, Value> {
    let key = camel(name);
    serde_json::from_value(args.get(&key).cloned().unwrap_or(Value::Null)).map_err(|e| Value::String(format!("Bad value for {key}: {e}")))
}

fn camel(name: &str) -> String {
    let mut up = false;
    name.chars().filter_map(|c| {
        if c == '_' { up = true; return None; }
        Some(if std::mem::take(&mut up) { c.to_ascii_uppercase() } else { c })
    }).collect()
}

// A command returns `Result<T, E>` or a plain value. These two traits tell them apart by type.
struct Ret<T>(Option<T>);
trait ViaResult { fn said(&mut self) -> Said; }
impl<T: Serialize, E: Serialize> ViaResult for Ret<Result<T, E>> {
    fn said(&mut self) -> Said {
        match self.0.take().expect("said once") { Ok(v) => json(v), Err(e) => Err(json(e)?) }
    }
}
trait ViaPlain { fn said(&mut self) -> Said; }
impl<T: Serialize> ViaPlain for &mut Ret<T> {
    fn said(&mut self) -> Said { json(self.0.take().expect("said once")) }
}
fn json<T: Serialize>(v: T) -> Said { serde_json::to_value(v).map_err(|e| Value::String(e.to_string())) }

macro_rules! table {
    (
        plain { $($m:ident { $($f:ident($($a:ident),*)),* $(,)? })* }
        with_app { $($wm:ident { $($wf:ident($($wa:ident),*)),* $(,)? })* }
    ) => {
        /// Every command name a phone may call.
        pub const ALLOWED: &[&str] = &[$($(stringify!($f),)*)* $($(stringify!($wf),)*)*];

        /// Runs an allowed command. None: the name is not on the list.
        #[allow(unused_variables)]
        pub fn call(app: &tauri::AppHandle, cmd: &str, args: &Value) -> Option<Said> {
            let run = || -> Option<Result<Said, Value>> {
                $($(
                    if cmd == stringify!($f) {
                        return Some((|| Ok((&mut Ret(Some($m::$f($(arg(args, stringify!($a))?),*)))).said()))());
                    }
                )*)*
                $($(
                    if cmd == stringify!($wf) {
                        return Some((|| Ok((&mut Ret(Some($wm::$wf(app.clone(), $(arg(args, stringify!($wa))?),*)))).said()))());
                    }
                )*)*
                None
            };
            run().map(|r| r.and_then(|said| said))
        }
    };
}

table! {
    plain {
        notes { read_day(date), write_day(date, day, was), read_goals(), goals_add(name, target), goals_set(old, name, target), goals_remove(name), append_inbox(text) }
        calendar {
            calendar_list(), calendar_events(calendars, from, to), calendar_saved(from, to), calendar_cached_at(),
            calendar_create(calendar_id, title, start, end, all_day, location, more),
            calendar_update(calendar_id, id, title, start, end, all_day, location, move_to, more, later),
            calendar_repeat(calendar_id, id), calendar_repeat_end(calendar_id, id, until),
            calendar_delete(calendar_id, id, later), calendar_delete_later(calendar_id, id), calendar_undelete(calendar_id, id),
            calendar_pauses(calendar_id, id), calendar_pause(calendar_id, id, from, to), calendar_pause_off(calendar_id, id, from, to), calendar_left_out(calendar_id, id),
            calendar_add(name, color), calendar_rename(id, name), calendar_remove(id), calendar_home(),
        }
        search { search_data(query) }
        overview { overview_summary(date), low_days(from, to), low_day_set(date, on), low_day_tick(date, text, done) }
        gym { gym_routines(), gym_save_routines(routines, since), gym_sessions(), gym_save_session(session, was), gym_summary(), gym_review(names), gym_rename(all), gym_renamed(), gym_rename_back(kept) }
        storage { storage_state(disk), storage_open(disk, at) }
        settings { settings_get(), settings_set(key, value, was), settings_info() }
        words { dict_words() }
        money {
            money_plan(), money_plan_add(section, line), money_plan_edit(line, raw, text), money_plan_remove(line, raw),
            money_all(), money_remove(month, line, raw), money_set_cat(month, line, raw, cat, pattern), money_accounts(), money_balance_set(name, month, amount),
            money_more(), money_back_set(name, what, date), money_import(lines, seen), money_balance_drop(name, month), money_account_words(name, words), money_twice_set(from, to, once),
            money_account_add(name, day, amount), money_account_drop(name), money_account_rename(name, to), money_edit(month, line, raw, to),
        }
        clock { clock_get(), clock_alarm_save(line, raw, alarm), clock_alarm_on(line, raw, on), clock_alarm_skip(line, raw, on), clock_alarm_remove(line, raw), clock_timer(act, secs, name), clock_quiet() }
        plan {
            plan_todos(), plan_item_add(file, text, date),
            plan_item_set(file, line, raw, text, date), plan_item_treat(file, line, raw, treat), plan_item_done(file, line, raw, done), plan_item_remove(file, line, raw),
            day_look(date), day_cooked(name, on), plan_habits(), plan_habit_add(name), plan_habit_remove(name), plan_habit_rename(old, new), plan_habit_move(name, before), plan_habit_ticks(from, to), plan_habit_set(date, name, done),
            plan_focus(), plan_focus_log(date, time, minutes, what), plan_focus_edit(date, time, minutes, what), plan_focus_remove(date, time), plan_year(year), plan_year_save(year, word, note, since),
        }
        library { clips_recycle(kind, paths), clip_delete(kind, path, key), youtube_delete(path), progress_list(), progress_set(rel, pos, done), progress_seen(rels), progress_unseen(seen), library_subs(path), library_pages(path), show_kind(name, anime) }
        recycle { bin_list(), bin_restore(kept) }
        previews { previews_back(keys) }
        photos { photos_recycle(paths), photo_preview(path, key, full), photos_review(rels, keep), media_title(kind, path), media_rename(kind, path, name), media_game(kind, path, game) }
        photoadd { photos_day(paths, day, back) }
        media {
            media_tidy(file), media_done(file, line, raw, date), media_undone(file, ticked), media_list(file), media_add(file, title, tag), media_move(file, line, raw, to, date),
            media_step(file, line, raw, kind), media_rate(file, line, raw, rating), media_hours(file, line, raw, hours), media_remove(file, line, raw),
        }
        history {
            history_list(kind), history_add(kind, title, tag, rating, date, note), history_edit(kind, line, raw, title, tag, rating, date, note),
            history_rate(kind, line, raw, rating), history_remove(kind, line, raw),
        }
        wellbeing {
            wb_selfcare(date), wb_selfcare_tick(date, key, done), wb_sc_add(section, text), wb_sc_remove(section, text), wb_sc_rename(section, old, new), wb_sc_move(section, text, before),
            wb_sc_routine_add(name), wb_sc_routine_drop(name), wb_idea_away(text, away),
            wb_food(), wb_food_add(meal, text), wb_food_set(meal, text, done), wb_food_remove(meal, text), wb_food_clear(),
            wb_recipes(), wb_recipe_create(name, tags, time, ingredients, method), wb_recipe_save(file, name, tags, time, ingredients, method, since), wb_recipe_remove(file),
            wb_groceries(), wb_grocery_add(items), wb_grocery_set(aisle, text, done), wb_grocery_clear(), wb_grocery_remove(items), wb_put_away(), wb_put_back(away),
            wb_usual(), wb_usual_add(items), wb_usual_remove(items), wb_reword(list, aisle, text, to), wb_aisles(),
        }
        projects { proj_list(folder, archived), proj_create(folder, title, fields), proj_set(file, key, value), proj_archive(file), proj_move(file, line, raw, to, above) }
        mind {
            journal_list(since), journal_find(query), journal_read(date), journal_save(date, text, grateful, since), notes_list(), notes_save(file, title, body, pinned, since),
            notes_mtime(file), notes_archive(file), reset_read(date), reset_tick(date, name, done, since), reset_save(date, wins, hard, next, since),
            reset_step_add(name), reset_step_rename(old, new), reset_step_remove(name),
        }
        sections {
            section_list(), section_make(name, under, icon, parts), section_set(id, name, under, icon), section_away(id), section_part_add(id, title, kind), section_part_set(id, line, raw, title), section_part_move(id, line, raw, down), section_part_cut(id, line, raw),
            section_row_add(id, line, raw, fields), section_row_set(id, line, raw, fields, done), section_row_cut(id, line, raw), section_notes(id, line, raw, was, text), section_file_cut(id, line, raw, name)
        }
        dump { dump_list(), dump_save(file, body, since), dump_delete(file), dump_sort(file), dump_do(file, text, given), dump_undo(file, text), dump_move(file, text, from, to, at) }
        home {
            home_cleaning(), home_job_add(room, name, n, unit), home_job_set(line, raw, room, name, n, unit, last), home_job_done(line, raw, today), home_job_remove(line, raw),
            home_job_undone(line, raw, was), home_room_rename(old, new),
        }
        learning { learning_index(), learning_lesson(key), learning_mark(kind, key), learning_time(key, min) }
        theory { theory_state(), theory_save(answers, test) }
        own { learning_course_new(name, section), learning_course_set(id, name, section), learning_course_remove(id), learning_lesson_save(key, words, since), learning_lesson_move(key, by), learning_lesson_remove(key) }
        code { code_load(lang, id), code_skipped(), code_skip(id) }
        life {
            life_people(), life_person_add(name, born), life_person_set(line, raw, name, born), life_person_remove(line, raw), life_trips(), life_trip_create(name, from, to), life_trip_archive(file),
            life_trip_plan(file, plan, since), life_trip_back(file, things), life_trip_steps_add(file, steps), life_trip_step_set(file, line, raw, step), life_trip_place(file, place, gone), life_lists(), life_list_create(name), life_list_archive(file),
            life_check_add(file, text), life_check_set(file, line, raw, done), life_check_remove(file, line, raw),
            life_person_back(line, raw, was), life_trip_set(file, name, from, to), life_list_rename(file, name), life_check_edit(file, line, raw, text), life_put_back(kept, file),
            life_list_pin(file, on), life_list_clear(file), life_swap(file),
            life_person_tag(line, raw, tag), life_person_new(name), life_person_note(name, text, since), life_gift_add(name, text, done, at), life_gift_set(name, text, new, done), life_gift_remove(name, text),
        }
        near { near_dates(), near_remove(name, date) }
        online { online_doing(id), online_so_far(id), online_stop(id) }
        find { shopping_find(id, album, wish), protein_find(id, what) }
        here { here_now(), here_seen(code), here_of(town) }
        brain { me_list(), me_set(old, new) }
        travel { travel_plan(id, file, place, from, to, wish, ideas), travel_zone(place) }
        dates { date_ideas(id, free, seen) }
        shopping {
            shopping(), shopping_add(album, thing), shopping_set(line, raw, thing), shopping_move(line, raw, to, above), shopping_remove(line, raw, groceries), shopping_read_link(line, raw),
            shopping_got(line, raw), shopping_let_go(line, raw), shopping_again(line, raw), shopping_back(line, now, was),
            shopping_album_add(name), shopping_album_rename(name, to), shopping_album_move(name, above), shopping_album_remove(name, to), shopping_album_back(away),
            shopping_photo_add(name, data), shopping_photo(file),
        }
        advice { shopping_facts(line, raw), shopping_regret(line, raw), shopping_next() }
        albums { albums_list(), album_add(name, rels), album_take(name, rels), album_cover(name, rel), album_rename(name, to), album_delete(name) }
        weather { weather() }
        ask { ask_notes(question), ask_examples() }
        foryou { foryou_refuse(title, kind, back), foryou_status() }
        recipes { recipes_find(q), recipes_kind(kind), recipes_show(id), recipes_ask(id, q), recipes_add(recipe), wb_recipe_star(file, on) }
        recipe_link { recipes_link(url), recipes_ask_link(id, url, words) }
        discover { discover_fresh(), discover_kind(tag), discover_find(q), discover_game(id), discover_picture(id, what) }
        endless { endless_picture(id) }
        channels { channels_now() }
        shelf { shelf_list(), shelf_restore(file) }
        jarvis { jarvis_stop(), jarvis_chats(), jarvis_open(id), jarvis_card(chat, card, yes), jarvis_rename(id, name), jarvis_delete(id), jarvis_undelete(id) }
        jarvis_more { jarvis_list(), jarvis_list_set(old, new), jarvis_now(skip), jarvis_plan() }
        updates { updates_last() }
        news { updates_more(id), updates_less(topic, back), updates_keep(id) }
        fresh { updates_cities() }
        playtime { playtime_list() }
        used { apps_used() }
        music { music_song_name(song, name), music_start_add(name, url), music_start_picture(url), music_rename(line, raw, name), music_move(line, raw, to, to_raw), music_remove(line, raw), music_playlists(), music_playlist_make(name, songs, from), music_playlist_add(id, songs), music_playlist_out(id, gone), music_playlist_rename(id, name), music_playlist_move(id, line, raw, to, to_raw), music_playlist_take(id, line, raw), music_playlist_delete(id) }
        blurb { title_blurb(title, kind) }
        services { services_saved(title, kind), services_find(title, kind, id), services_search(text, page), services_picture(id), services_places(), services_place_set(title, kind, season, number, service, date) }
    }
    with_app {
        library { library_scan(part), clips_scan(kind), focus_beats() }
        games { games_installed() }
        installed { apps_list() }
        activity { activity_now(rest), activity_pulse() }
        covers { covers_list() }
        photos { photos_cached(), photos_scan(mark) }
        foryou { foryou_list(page) }
        discover { discover_list() }
        endless { endless_rows(page, from), endless_find(text, page) }
        recipes { recipes_picture(id, pic) }
        freegames { free_games() }
        channels { channels_list() }
        jarvis { jarvis_send(chat, text, model), jarvis_ask(chat, text, model, near) }
        news { updates_today(opened) }
        fresh { updates_weather() }
        rows { airing_today(fresh) }
        music { music_lists(), music_songs() }
    }
}

/// What the test build without a window answers to besides (`--link-test`): its own pages come over the link there too.
mod trial {
    use super::*;
    use crate::brain::{self, memory};
    use crate::claude::key;
    use crate::money::{papers, waiting};
    table! {
        plain {
            review { review_state(), review_start(), review_stop(), review_add(), review_add_stop(), review_add_back(), review_came() }
            faces { faces_strangers() }
            private { private_state(), private_set_pin(old, new) }
            key { claude_key_set(key) }
            make { make_stop() }
            brain { brain_list(), brain_read(file), brain_find(words), brain_map() }
            memory { memory_read(name), memory_save(name, text, since), memory_new(name, text), memory_rename(name, to), memory_remove(name), memory_take(paths) }
            scan { scan_state(), scan_start(), scan_stop(), scan_speed(to), scan_auto(on) }
            waiting { money_waiting(), money_waiting_read(id), money_waiting_said(looks) }
            papers { money_papers(), money_paper_keep(name, data), money_papers_told(facts), money_paper_read(id), money_paper_pages(id), money_paper_drop(id) }
            doubles { doubles_state(), doubles_hold(on), doubles_list(), doubles_moments(), doubles_count(), doubles_keep(keys, undo), doubles_clean(picks, part), doubles_back(kept, added) }
        }
        with_app {}
    }
}

/// May a page that comes over the link call it?
pub fn allowed(cmd: &str) -> bool { ALLOWED.contains(&cmd) || crate::review::trial() && trial::ALLOWED.contains(&cmd) }
/// Runs it. None: it is not on the list.
pub fn answer(app: &tauri::AppHandle, cmd: &str, args: &Value) -> Option<Said> { call(app, cmd, args).or_else(|| if crate::review::trial() { trial::call(app, cmd, args) } else { None }) }

#[cfg(test)]
mod tests {
    use super::*;

    fn registered() -> Vec<&'static str> {
        let lib = include_str!("../lib.rs");
        let list = &lib[lib.find("generate_handler![").unwrap() + 18..];
        list[..list.find("])").unwrap()].split(',').filter_map(|s| s.trim().rsplit("::").next()).filter(|s| !s.is_empty()).collect()
    }

    #[test]
    fn every_allowed_name_is_a_command_of_the_window() {
        let all = registered();
        assert!(all.len() > 200, "{}", all.len());
        for c in ALLOWED { assert!(all.contains(c), "{c} is not a command"); }
        let mut once = ALLOWED.to_vec();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), ALLOWED.len(), "a name is listed twice");
    }

    #[test]
    fn nothing_dangerous_is_on_the_list() {
        for c in [
            // machine tasks, install and admin
            "tasks_waiting", "task_decide", "task_admin_approve", "tasks_admin_info", "tasks_admin_setup", "pill_over", "pill_over_set",
            "pet_state", "pet_set", "pet_faces", "pet_do", "pet_scene", "pet_still",
            "music_lyrics",
            "sponsor_find",
            // programs, folders, web pages, code
            "capture_state", "capture_last", "capture_open", "capture_folder", "capture_folder_drop", "clip_to_open", "startup_list", "startup_set", "startup_take_out", "startup_undo", "apps_measure", "apps_mark", "apps_folder_add", "apps_folder_remove", "app_icons", "app_open", "app_uninstall", "apps_settings",
            "activity_close", "activity_force", "activity_end", "activity_quit", "storage_look", "storage_stop", "storage_ask", "storage_bin", "storage_show", "window_seen", "window_rest", "page_error", "page_here",
            "updates_check", "updates_run", "updates_hold", "jarvis_mic_start", "jarvis_mic_stop", "jarvis_mic_go", "voice_say", "voice_hush", "voice_state", "voice_get", "dump_mic_start", "cook_mic_start", "dump_mic_stop", "dump_heard", "dump_left", "dump_forget", "jarvis_send_picture", "games_launch", "games_store", "settings_open", "open_link",
            "code_run", "code_ask", "code_save", "convert_start", "yt_start", "yt_forget", "trailer_find", "intro_find", "foryou_fresh", "media_copy", "media_copy_many", "media_add_files", "backup_pick", "section_file_pick", "section_file_drop", "section_file_open",
            // what plays on the laptop, its folders with songs
            "music_now", "music_now_stop", "music_now_cover", "music_now_do", "music_open", "music_folders", "music_folder_add", "music_folder_remove", "music_import", "music_link_look", "music_spotify_file", "music_ideas",
            // weaken safety or send data out
            "calendar_sign_in", "calendar_copy", "calendar_start_empty", "backup_now", "backup_info", "health_fix", "home_folder", "home_folder_set", "home_folder_pick",
            "dict_mine_set", "dict_mine_remove", "dict_mine_back", "dict_learn", "dict_spell_add",
            // The user's own keys for TMDB and Brave
            "services_key", "services_key_set", "cover_key", "cover_key_set", "claude_key", "claude_key_set", "claude_key_check",
            // the private folder
            "private_state", "private_set_pin", "private_unlock", "private_lock", "private_list", "private_hide", "private_restore", "private_undo", "private_album_hide", "private_album_show", "private_album_delete", "private_album_edit", "private_shut", "private_rescue_save", "private_rescue_use",
            // files of the laptop that go into Photos: the phone sends its own (upload.rs)
            "photos_add", "photos_add_pick", "photos_add_stop", "photos_add_undo", "photos_add_date", "photos_add_heard", "preview_shapes", "photos_long",
            // the Recycle Bin of Windows: a phone sees the bin of Life OS and no other
            "bin_restore_many", "bin_windows", "bin_private", "bin_peek", "bin_back", "bin_empty",
            // the photos that wait for a look: they are on this computer and nowhere else
            "review_state", "review_start", "review_stop", "review_add", "review_add_stop", "review_add_back", "review_came", "faces_strangers",
            "doubles_state", "doubles_hold", "doubles_list", "doubles_moments", "doubles_count", "doubles_keep", "doubles_clean", "doubles_back",
            // new clips, and what leaves the laptop for YouTube
            "clip_edit", "clip_edit_pct", "clip_edit_stop", "post_state", "post_job", "post_app", "post_connect", "post_connect_stop", "post_off", "post_start", "post_stop",
            // the documents, and their days in the bell
            "documents_list", "documents_add", "documents_set", "documents_small", "documents_picture", "documents_pages", "documents_copy_out", "documents_delete", "documents_undelete", "documents_due", "documents_screen", 
            // fetch from a web address, raw bytes
            "cover_search", "cover_web", "cover_thumb", "cover_save", "cover_save_bytes", "cover_move", "cover_steam", "cover_steam_art", "thumb_save", "media_cut", "media_uncut",
            // the wallpapers lie on the laptop, and so does the one in use
            "walls_list", "wall_save",
            // the link itself, and anything else
            "link_info", "link_set", "link_pair", "link_pair_stop", "link_remove",
            "plugin:shell|execute", "bin_empty", "", "READ_DAY", "notes::read_day",
        ] {
            assert!(!ALLOWED.contains(&c), "{c} must stay on the laptop");
        }
        // Whole families that work the laptop itself: only their three lists may be read. The news is read on the phone, made on the laptop.
        for c in registered().iter().filter(|c| ["pill_", "apps_", "app_", "updates_", "capture_", "startup_", "playtime_"].iter().any(|f| c.starts_with(f))) {
            assert_eq!(ALLOWED.contains(c), ["apps_list", "apps_used", "updates_last", "playtime_list", "updates_today", "updates_more", "updates_less", "updates_keep", "updates_weather", "updates_cities"].contains(c), "{c}");
        }
        for c in ALLOWED { assert!(!["private", "document", "task", "admin", "link_", "convert", "yt_", "empty"].iter().any(|w| c.contains(w)), "{c}"); }
    }

    #[test]
    fn arguments_come_by_their_camel_names() {
        assert_eq!(camel("calendar_id"), "calendarId");
        assert_eq!(camel("date"), "date");
        let a = serde_json::json!({ "allDay": true });
        assert_eq!(arg::<bool>(&a, "all_day"), Ok(true));
        assert_eq!(arg::<Option<u64>>(&a, "since"), Ok(None));
        assert!(arg::<String>(&a, "date").is_err());
    }

    #[test]
    fn a_result_and_a_plain_value_both_answer() {
        let ok: Result<(), String> = Ok(());
        assert_eq!((&mut Ret(Some(ok))).said(), Ok(Value::Null));
        let no: Result<u8, String> = Err("No.".into());
        assert_eq!((&mut Ret(Some(no))).said(), Err(Value::String("No.".into())));
        assert_eq!((&mut Ret(Some(7u8))).said(), Ok(Value::from(7)));
    }
}
