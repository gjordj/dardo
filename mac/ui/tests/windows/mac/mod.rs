mod app;
mod corners;
mod hotkeys;
mod list;
mod look;
mod mirror;
mod pages;
mod run;
mod seconds;
mod sheet;
mod speed;
mod stage;
mod whole;

use std::env;

use objc2::MainThreadMarker;
use objc2::rc::autoreleasepool;

type Test = (&'static str, fn(MainThreadMarker));

macro_rules! tests {
    ($($module:ident: $($test:ident)*;)*) => {
        &[$($((stringify!($test), $module::$test)),*),*]
    };
}

const TESTS: &[Test] = tests! {
    sheet:
        a_field_keeps_its_text_its_selection_and_the_keyboard
        a_hint_is_as_high_as_what_is_written_in_its_place
        a_cleared_field_is_empty
        what_comes_into_a_field_is_there_to_go_on_with
        who_writes_keeps_the_keyboard_while_the_pointer_is_over_a_row
        a_field_on_the_window_itself_is_as_wide_as_the_plates
        what_the_user_does_reaches_the_page
        what_is_written_through_accessibility_reaches_the_page
        a_control_shows_what_the_user_did_until_there_is_news
        two_options_may_have_the_same_name
        keys_to_press_are_seen_as_a_picture_and_heard_as_words
        a_row_with_keys_is_as_high_as_the_others_and_touches_none
        keys_among_the_words_of_a_row_are_seen_and_heard_where_they_belong
        a_picture_is_small_and_upright_and_a_lost_one_takes_no_room
        a_row_that_is_one_button_has_all_that_others_have
        what_has_no_room_on_a_line_goes_on_in_the_next_one
        there_is_more_under_the_pointer_and_for_who_hears_it
        more_of_a_row_is_the_help_of_what_one_uses_in_it
        every_note_ends_at_the_edge
        every_control_has_a_name_to_be_spoken
        a_line_with_nothing_to_press_is_a_text_for_who_hears_it;
    seconds:
        a_click_on_a_sign_takes_a_second_away_or_adds_one
        the_arrows_set_the_seconds_and_other_keys_go_on
        voice_over_says_the_seconds_and_sets_them
        who_reads_from_the_right_has_more_at_the_left
        a_sign_that_leads_nowhere_is_grey
        both_signs_are_sharp_also_with_few_pixels
        the_seconds_stay_as_the_user_set_them_until_there_is_news;
    list:
        a_long_list_makes_only_the_rows_one_sees
        the_arrows_go_from_one_to_the_next_that_can_be_pressed
        a_list_stays_where_one_scrolled_it
        a_line_of_the_history_fits_wherever_it_stands;
    whole:
        nothing_is_cut_off
        nothing_of_ours_is_cut_off_in_the_box
        voice_over_has_something_to_say_wherever_it_stops
        none_of_them_calls_itself_a_question
        a_window_is_as_high_as_its_page;
    pages:
        every_part_is_where_the_drawing_has_it
        a_click_opens_a_page_and_the_window_stays
        the_settings_open_where_they_were_the_last_time
        the_arrows_go_from_page_to_page_and_esc_closes_the_window
        the_field_to_look_for_something_is_a_key_and_a_click_away
        what_holds_of_three_is_seen_heard_and_a_key_away
        the_button_that_closes_it_stays_on_the_plate_of_the_list
        it_gets_higher_and_no_wider
        a_page_begins_at_its_top_and_a_long_one_stays_where_it_was;
    mirror:
        all_of_a_window_stands_as_in_a_mirror
        the_language_says_from_where_one_reads_and_the_window_stays
        the_box_opens_with_its_dart_under_the_one_in_the_menu_bar
        what_is_drawn_is_there_too
        a_hint_and_what_one_writes_begin_at_the_right
        the_arrow_to_the_left_goes_on;
    corners:
        the_line_around_the_box_follows_its_corners;
    app:
        the_shortcut_opens_the_box_under_the_menu_bar_and_closes_it
        the_box_grows_downwards_for_what_is_wrong
        the_arrows_and_return_do_what_they_do_in_a_menu
        the_box_closes_with_esc_and_when_they_go_elsewhere
        the_click_that_closes_the_box_does_not_open_it_again
        the_app_behind_gets_the_keyboard_after_the_last_of_ours
        the_menus_have_the_keys_that_one_expects_in_a_field
        a_window_shows_what_is_new_only_while_it_is_open
        others_see_all_of_them_until_the_user_turns_that_off
        the_settings_find_out_what_they_show
        what_takes_a_moment_comes_later
        permissions_are_looked_at_for_as_long_as_they_show
        the_first_steps_open_by_themselves_and_go
        the_agent_opens_a_window_and_hears_its_number
        a_window_behind_takes_nothing_from_the_user
        what_a_window_asks_goes_away_when_they_cancel
        esc_keeps_what_a_window_asks_about
        what_is_missing_leads_to_them_again
        the_app_hears_that_there_is_no_icon
        the_next_keys_are_the_new_shortcut
        it_does_not_go_on_listening_when_the_keys_they_hold_change
        the_app_hears_that_macos_dictates_with_the_same_keys
        the_app_hears_that_somebody_else_has_our_keys
        what_is_sent_is_there_to_read_again
        the_history_opens_at_what_they_click
        nobody_wishes_for_anything_after_they_quit;
    hotkeys:
        a_key_of_ours_is_told_when_it_goes_down_and_up
        a_key_may_change_the_keys;
    run:
        the_program_ends_once_the_app_has_put_everything_back
        the_program_does_not_wait_forever_for_the_app
        the_program_ends_with_the_app
        the_agent_opens_a_window_while_the_program_runs
        the_app_opens_again_when_system_settings_quits_it;
};

const MEASURES: &[Test] = tests! {
    speed:
        how_long_the_box_takes_to_open
        how_long_a_long_history_takes_to_open
        what_runs_while_nothing_changes;
};

pub fn main() {
    let words: Vec<String> = env::args().skip(1).collect();
    let mtm = MainThreadMarker::new().expect("a program begins on its main thread");
    run::as_a_child(&words, mtm);
    let tests = match words.iter().any(|word| word == "--ignored") {
        true => MEASURES,
        false => TESTS,
    };
    let wanted = words.iter().find(|word| !word.starts_with('-'));
    for (name, test) in tests {
        if wanted.is_none_or(|wanted| name.contains(wanted)) {
            autoreleasepool(|_| test(mtm));
            println!("{name}: ok");
        }
    }
}
