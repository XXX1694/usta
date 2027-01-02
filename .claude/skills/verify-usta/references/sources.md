# Where the features live

For the upkeep of the [feature map](features/README.md), not for driving. Every sub-feature has the version that brought it and the test that holds it.

- `Since` is the version of `CHANGELOG.md`. Where a door keeps a part out of a release, the name of the door stands there instead.
- `Test` is a file under `crates/` and a function in it. The test holds the core of the sentence in the map, seldom all of it. `none` is a gap.
- `Code` is where to begin to read, under `crates/`, not a full list.

## first-start

Code: `ade-ui/src/home/welcome`, `ade-ui/src/readiness`, `ade-ui/src/first_tasks.rs`, `ade-ui/src/tips.rs`, `ade-bridge/src/readiness`, `ade-project/src/first_tasks.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `start-install` | 0.2.0 | `ade-ui/tests/all/first_run.rs::each_missing_thing_shows_its_own_button_and_goes_when_it_is_there` |
| `start-old-claude` | 0.2.0 | `ade-ui/tests/all/readiness.rs::an_old_claude_code_is_named_and_not_asked_for_the_account` |
| `start-sign-in` | 0.2.0 | `ade-ui/tests/all/readiness_steps.rs::signing_in_leaves_by_itself_even_while_the_command_still_waits` |
| `start-company` | 0.2.0 | `ade-ui/tests/all/first_run.rs::who_signs_in_elsewhere_is_not_held_at_the_sign_in` |
| `start-folder` | 0.2.0 | `ade-ui/tests/all/first_run.rs::a_folder_dropped_on_the_window_is_chosen` |
| `start-trust` | 0.2.0 | `ade-ui/tests/all/starts.rs::a_question_about_trust_is_told_and_nothing_is_typed_into_it` |
| `start-examples` | 0.2.0 | `ade-ui/tests/all/first_examples.rs::an_example_lands_in_the_message_box_and_is_not_sent` |
| `start-home-asks` | 0.9.0 | `ade-ui/tests/all/first_day.rs::an_example_on_the_first_home_opens_a_new_session` |
| `start-hints` | 0.7.0 | `ade-ui/tests/all/tips.rs::one_hint_at_a_time_and_each_only_once` |

## demo

Code: `ade-ui/src/demo.rs`, `ade-ui/src/stage`, `ade-ui/src/demo_ground`, `ade-core/src/demo`

| Sub-feature | Since | Test |
| - | - | - |
| `demo-open` | 0.2.0 | `ade-ui/tests/all/first_run.rs::the_demo_opens_beside_and_its_window_says_how_to_leave` |
| `demo-story` | 0.7.0 | `ade-ui/tests/all/minute.rs::the_demo_waits_for_the_two_things_a_person_decides` |
| `demo-alone` | 0.9.0 | `ade-ui/tests/all/minute.rs::a_demo_nobody_touches_begins_by_itself` |
| `demo-three` | 0.13.0 | `ade-ui/tests/all/minute.rs::the_overview_the_phone_and_the_night_are_seen_in_a_minute_nobody_touches` |
| `demo-places` | 0.15.0 | `ade-ui/tests/all/minute_places.rs::a_project_of_the_demo_says_nothing_untrue_about_its_folder` |
| `demo-tongue` | 0.9.0 | `ade-core/tests/all/minute.rs::the_minute_is_told_in_the_tongue_of_the_window` |

## window-frame

Code: `ade-ui/src/shell`, `ade-ui/src/strip`, `ade-ui/src/cockpit/frame.rs`, `ade-ui/src/layout_memory.rs`, `ade-ui/src/panel/apart.rs`, `ade-ui/src/instance.rs`, `ade-ui/src/shortcuts/menu.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `frame-strip` | 0.13.0 | `ade-ui/tests/all/strip.rs::the_strip_gives_way_by_the_width_of_the_window` |
| `frame-columns` | 0.2.0 | `ade-ui/tests/all/frame.rs::the_panel_stays_beside_the_chat_down_to_the_least_window` |
| `frame-memory` | 0.2.0 | `ade-ui/tests/all/layout_memory.rs::a_new_window_takes_up_what_the_last_one_left` |
| `frame-quiet-panel` | 0.9.0 | `ade-ui/tests/all/side_panel.rs::an_empty_panel_is_folded_at_every_width_until_the_first_change` |
| `frame-panel-window` | 0.6.2 | `ade-ui/tests/all/panel_window.rs::the_panel_goes_to_a_window_of_its_own_and_comes_back` |
| `frame-panel-stays` | 0.6.2 | `ade-ui/tests/all/panel_window.rs::the_panel_in_its_window_stays_with_the_session_it_was_left_with` |
| `frame-menu-bar` | 0.2.0 | `ade-ui/tests/all/menu.rs::the_menu_bar_has_the_standard_menus` |
| `frame-one-usta` | 0.2.0 | `ade-ui/tests/all/instance.rs::a_second_usta_says_why_it_does_not_start_and_offers_to_quit` |

## status-bar

Code: `ade-ui/src/bar`, `ade-ui/src/shortcuts/bar.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `bar-cells` | 0.7.0 | `ade-ui/tests/all/bar/keys.rs::each_cell_opens_its_own_place` |
| `bar-keys` | 0.7.0 | `ade-ui/tests/all/bar/keys.rs::f6_leads_into_the_bar_and_escape_back` |
| `bar-limits` | 0.7.0 | `ade-ui/tests/all/settings_usage.rs::the_limit_in_the_strip_leads_to_where_it_went` |
| `bar-context` | 0.7.0 | `ade-ui/tests/all/bar/told.rs::the_bar_says_where_i_am_and_how_the_machine_is` |
| `bar-hide` | 0.7.0 | `ade-ui/tests/all/bar/fit.rs::a_hidden_bar_leaves_the_gear_to_the_projects_and_the_counter_to_the_strip` |
| `bar-code` | 0.8.0 | `ade-ui/tests/all/tongues.rs::the_bar_below_hears_where_the_cursor_is_and_what_the_server_found` |
| `bar-missed` | 0.13.0 | `ade-ui/tests/all/window_feed.rs::a_window_that_falls_behind_says_how_much_it_missed` |

## command-palette

Code: `ade-ui/src/command_palette`, `ade-ui/src/shortcuts/command.rs`, `ade-core/src/store`, `ade-files/src/search.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `palette-open` | 0.1.0 | `ade-ui/tests/all/palette.rs::the_search_row_opens_the_palette_and_what_is_first_is_what_enter_opens` |
| `palette-grows` | 0.13.0 | `ade-ui/tests/all/palette_comes.rs::on_home_the_pointer_lets_the_palette_grow_out_of_the_island` |
| `palette-tell` | 0.13.0 | `ade-ui/tests/all/command_island.rs::the_send_of_the_island_and_the_words_of_the_palette_lead_to_a_new_session` |
| `palette-commands` | 0.1.0 | `ade-ui/tests/all/keys.rs::the_palette_lists_sessions_projects_and_every_command` |
| `palette-steps` | 0.5.1 | `ade-ui/tests/all/palette.rs::only_the_steps_that_are_possible_now_are_offered` |
| `palette-files` | 0.8.0 | `ade-ui/tests/all/finder.rs::a_few_letters_and_enter_open_a_file` |
| `palette-signs` | 0.8.0 | `ade-ui/tests/all/finder.rs::a_line_after_the_name_and_a_line_alone` |
| `palette-best` | 0.15.0 | `ade-ui/src/command_palette/arranged.rs::the_row_that_leads_stands_under_its_own_heading` |
| `palette-text` | 0.9.0 | `ade-ui/tests/all/finder.rs::a_word_that_stands_only_in_the_text_is_shown_at_once` |
| `palette-talks` | 0.6.1 | `ade-ui/tests/all/spoken_search.rs::a_found_word_opens_the_chat_at_its_place_and_escape_leads_back` |
| `palette-decisions` | 0.7.0 | `ade-ui/tests/all/decided.rs::a_decision_is_found_by_a_russian_word_and_leads_to_its_place` |
| `palette-servers` | 0.7.0 | `ade-ui/tests/all/servers.rs::a_server_is_found_by_its_name_and_opens_in_a_terminal` |

## shortcuts

Code: `ade-ui/src/shortcuts`, `ade-ui/src/settings/keys`, `docs/KEYS.md`

| Sub-feature | Since | Test |
| - | - | - |
| `keys-list` | 0.7.0 | `ade-ui/tests/all/own_keys_list.rs::the_list_is_searched_by_name_and_by_keys` |
| `keys-record` | 0.7.0 | `ade-ui/tests/all/own_keys_list.rs::new_keys_are_recorded_in_the_list_and_survive_a_restart` |
| `keys-taken` | 0.7.0 | `ade-ui/tests/all/own_keys_list.rs::a_taken_key_is_moved_only_after_a_yes` |
| `keys-refused` | 0.7.0 | `ade-ui/tests/all/own_keys.rs::what_macos_the_terminal_and_the_fields_need_is_refused` |
| `keys-no-mouse` | 0.2.0 | `ade-ui/tests/all/without_a_mouse.rs::no_control_of_any_scene_is_without_a_name` |

## quitting

Code: `ade-ui/src/quit`, `ade-ui/src/quit.rs`, `ade-host/src`

| Sub-feature | Since | Test |
| - | - | - |
| `quit-asks` | 0.2.0 | `ade-ui/src/quit/words/tests.rs::quitting_and_the_dock_ask_the_same` |
| `quit-goes-on` | 0.7.0 | `ade-host/tests/all/guests.rs::an_agent_of_the_host_goes_on_when_its_window_is_gone` |
| `quit-system` | 0.5.1 | `ade-ui/tests/all/quit_system.rs::a_running_terminal_makes_the_mac_wait_for_the_answer` |
| `quit-git` | 0.5.1 | `ade-ui/tests/all/quit_git.rs::a_commit_that_is_being_made_makes_the_mac_wait` |
| `quit-unsaved` | 0.8.0 | `ade-ui/tests/all/editor_leave.rs::quitting_asks_to_save_a_text_that_is_kept_nowhere` |
| `quit-limit` | 0.9.0 | `ade-ui/tests/all/quit_question.rs::a_task_that_waits_for_the_limit_is_not_stopped_without_a_word` |

## home

Code: `ade-ui/src/home`, `ade-ui/src/cockpit/state`, `ade-core/src/rested.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `home-sentence` | 0.6.0 | `ade-ui/src/home/stand.rs::one_sentence_says_how_things_stand` |
| `home-lanes` | 0.13.0 | `ade-ui/tests/all/home_islands.rs::every_session_is_an_island_of_its_own_in_the_lane_of_its_state` |
| `home-overview` | 0.13.0 | `ade-ui/tests/all/home_overview.rs::the_overview_says_what_the_sessions_of_home_stand_at` |
| `home-command` | 0.13.0 | `ade-ui/tests/all/command_island.rs::the_command_island_lies_under_the_lanes_as_one_flat_sheet_of_chrome` |
| `home-answer` | 0.4.0 | `ade-ui/src/home/tests/allow.rs::a_number_answers_a_question_that_has_stood_and_only_once` |
| `home-grant` | 0.6.1 | `ade-ui/src/home/wants.rs::only_a_whole_command_that_can_be_undone_is_granted_on_home` |
| `home-rows` | 0.6.0 | `ade-ui/src/home/tests/stands.rs::a_row_of_who_works_tells_the_step_and_what_is_left` |
| `home-review` | 0.1.0 | `ade-ui/tests/all/window.rs::review_opens_the_session_with_the_changes_panel` |
| `home-send` | 0.11.0 | `ade-ui/src/home/tests/unsent.rs::checked_work_that_was_not_sent_is_named_and_one_press_leads_to_sending_it` |
| `home-away` | 0.6.1 | `ade-ui/src/home/tests/away.rs::what_ended_while_nobody_looked_stands_apart_until_it_is_seen` |
| `home-repair` | 0.2.0 | `ade-ui/tests/all/ground.rs::a_folder_that_comes_back_is_noticed_without_a_restart` |
| `home-sent-nowhere` | 0.10.0 | `ade-ui/tests/all/nowhere.rs::home_names_the_commits_that_are_only_here_and_leads_to_them` |

## triage

Code: `ade-ui/src/triage`, `ade-ui/src/cockpit/waits.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `triage-next` | 0.9.0 | `ade-ui/tests/all/triage.rs::ten_matters_of_five_projects_are_gone_through_without_a_mouse` |
| `triage-later` | 0.9.0 | `ade-ui/tests/all/triage.rs::what_comes_meanwhile_waits_at_the_end` |
| `triage-stop` | 0.9.0 | `ade-ui/tests/all/triage.rs::escape_ends_it_where_one_stands_and_so_does_going_elsewhere` |
| `triage-safe` | 0.9.0 | `ade-ui/tests/all/triage.rs::a_held_enter_answers_one_card_and_no_other` |

## queue

Code: `ade-ui/src/home/queue`, `ade-ui/src/new_task`, `ade-ui/src/queue`, `ade-host/src/queue`, `ade-core/src/queue`

| Sub-feature | Since | Test |
| - | - | - |
| `queue-add` | 0.7.0 | `ade-ui/tests/all/queue_form.rs::five_tasks_go_into_the_queue_with_the_keyboard_alone` |
| `queue-issue` | 0.13.0 | `ade-ui/tests/all/queue_issue.rs::a_link_and_a_number_show_the_title_and_the_branch` |
| `queue-list` | 0.13.0 | `ade-ui/tests/all/queue_list.rs::five_pasted_lines_are_five_tasks_in_their_order` |
| `queue-start` | 0.7.0 | `ade-ui/tests/all/queue_form.rs::the_hour_of_a_task_is_a_value_and_not_a_hint` |
| `queue-two` | 0.7.0 | `ade-host/tests/all/queue.rs::two_work_at_once_and_the_third_comes_when_one_is_done` |
| `queue-forecast` | 0.13.0 | `ade-ui/tests/all/queue_forecast.rs::the_head_of_the_queue_tells_the_forecast_of_the_history` |
| `queue-reserve` | 0.7.0 | `ade-host/src/queue/places/tests.rs::the_reserve_is_kept_until_the_person_spends_it` |
| `queue-same-copy` | 0.7.0 | `ade-host/tests/all/same_copy.rs::the_next_task_goes_on_in_the_copy_with_what_was_done_there` |
| `queue-check` | 0.7.0 | `ade-host/tests/all/queue.rs::a_task_goes_to_its_own_copy_and_is_done_without_a_hand` |
| `queue-order` | 0.7.0 | `ade-ui/tests/all/queue.rs::a_task_taken_out_by_mistake_comes_back` |
| `queue-pause` | 0.7.0 | `ade-ui/src/queue/head/tests.rs::the_most_important_line_wins_and_offers_what_to_do` |
| `queue-recovers` | 0.7.0 | `ade-host/tests/all/night.rs::a_night_of_eight_tasks_and_every_trouble_ends_with_a_true_morning` |
| `queue-awake` | 0.7.0 | `ade-host/tests/all/awake.rs::a_host_with_an_agent_at_work_keeps_the_mac_awake_and_a_killed_one_does_not` |
| `queue-lid` | 0.13.0 | `ade-host/tests/all/lid.rs::the_switch_of_a_window_holds_the_lid_while_an_agent_works_and_off_gives_it_back` |
| `queue-trust` | 0.7.0 | `ade-ui/tests/all/unopened.rs::a_project_nobody_opened_claude_in_says_so_before_the_night` |

## morning

Code: `ade-ui/src/home/night`, `ade-ui/src/queue/morning.rs`, `ade-ui/src/home/summary.rs`, `ade-ui/src/home/night/picture.rs`, `ade-draw/src/card.rs`, `ade-host/src/queue`

| Sub-feature | Since | Test |
| - | - | - |
| `morning-ladder` | 0.7.0 | `ade-ui/src/home/tests/night.rs::the_night_is_a_ladder_in_the_order_of_time` |
| `morning-result` | 0.7.0 | `ade-ui/src/home/tests/night.rs::a_task_of_the_night_unfolds_in_its_place` |
| `morning-found` | 0.7.0 | `ade-ui/tests/all/schedule.rs::a_finding_is_read_in_the_morning` |
| `morning-secret` | 0.7.0 | `ade-git/tests/all/staged.rs::what_goes_into_a_commit_is_told_without_the_secret_files` |
| `morning-again` | 0.7.0 | `ade-host/tests/all/same_copy.rs::a_task_done_once_more_finds_its_copy_again` |
| `morning-summary` | 0.13.0 | `ade-ui/src/home/tests/summary.rs::the_summary_says_by_project_what_the_ladder_shows_and_no_secret` |
| `morning-picture` | 0.15.0 | `ade-ui/src/home/tests/picture.rs::nothing_of_a_project_a_task_or_a_person_reaches_the_picture` |
| `morning-window-killed` | 0.7.0 | `ade-ui/tests/all/far_queue.rs::sharp_a_task_put_ahead_outlives_a_killed_window_and_waits_in_the_morning` |

## schedules

Code: `ade-ui/src/new_task/routine.rs`, `ade-ui/src/home/queue`, `ade-core/src/queue/routine.rs`, `ade-host/src/queue/routines.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `schedule-set` | 0.10.0 | `ade-ui/tests/all/schedule.rs::a_task_is_put_on_a_schedule_in_the_form_of_a_task` |
| `schedule-switch` | 0.10.0 | `ade-ui/tests/all/schedule.rs::a_schedule_is_turned_off_with_one_click_and_changed_with_enter` |
| `schedule-now` | 0.10.0 | none |
| `schedule-undo` | 0.10.0 | `ade-ui/tests/all/schedule.rs::a_schedule_taken_out_by_mistake_comes_back` |
| `schedule-missed` | 0.10.0 | `ade-host/tests/all/routines.rs::what_was_due_while_nobody_was_there_is_told_once_and_not_caught_up_with` |
| `schedule-one` | 0.10.0 | `ade-host/tests/all/routines.rs::a_run_does_not_begin_while_the_one_before_it_goes` |

## new-session

Code: `ade-ui/src/new_session`, `ade-ui/src/cockpit/start.rs`, `ade-host/src/launch`

| Sub-feature | Since | Test |
| - | - | - |
| `new-task` | 0.5.1 | `ade-ui/tests/all/new_session_task.rs::a_new_session_begins_with_its_task` |
| `new-choices` | 0.2.0 | `ade-ui/tests/all/new_session.rs::the_rare_choices_are_folded_into_one_line_and_stay_as_left` |
| `new-worktree` | 0.1.0 | `ade-ui/tests/all/new_session_task.rs::a_task_goes_with_its_session_into_a_new_worktree` |
| `new-setup` | 0.5.1 | `ade-ui/tests/all/new_session_task.rs::the_first_task_waits_until_the_setup_is_done` |
| `new-issue` | 0.7.0 | `ade-ui/tests/all/new_session_issue.rs::a_number_becomes_a_phrase_with_the_text_beside_it` |
| `new-issue-list` | 0.7.0 | `ade-ui/tests/all/new_session_issue.rs::my_issues_are_listed_narrowed_and_taken_with_the_keys` |
| `new-task-link` | 0.7.0 | `ade-ui/tests/all/task_links.rs::a_link_says_whether_claude_can_open_it` |
| `new-in-the-way` | 0.2.0 | `ade-ui/tests/all/new_session.rs::a_missing_claude_code_can_be_installed_from_here_and_start_comes_alive` |
| `new-kept` | 0.5.1 | `ade-ui/tests/all/new_session_task.rs::what_was_written_is_still_there_when_the_form_was_left` |

## session-list

Code: `ade-ui/src/strip` (the pills), `ade-ui/src/sidebar` and `ade-ui/src/shell/projects.rs` (the list of projects), `ade-ui/src/session_menu`, `ade-ui/src/cockpit/manage.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `list-pills` | 0.13.0 | `ade-ui/tests/all/strip_pills.rs::every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first` |
| `list-projects` | 0.13.0 | `ade-ui/tests/all/projects_keys.rs::cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back` |
| `list-groups` | 0.5.1 | `ade-ui/tests/all/window.rs::the_strip_lists_the_sessions_a_project_folds_its_own_and_a_pin_goes_first` |
| `list-row` | 0.5.1 | `ade-ui/tests/all/look.rs::a_row_of_the_projects_takes_two_lines_and_a_pill_one` |
| `list-asks` | 0.11.0 | `ade-ui/tests/all/asks_at_rest.rs::an_answer_that_ends_with_a_question_waits_in_every_place` |
| `list-step` | 0.2.0 | `ade-ui/tests/all/keys.rs::keys_step_through_the_sessions_in_the_order_of_the_strip` |
| `list-pin` | 0.1.0 | `ade-ui/tests/all/sessions_manage.rs::a_pinned_session_is_listed_once_and_survives_being_outside_the_window` |
| `list-rename` | 0.2.0 | `ade-ui/tests/all/sessions_manage.rs::a_name_given_in_the_menu_is_kept_over_what_the_agent_says` |
| `list-archive` | 0.2.0 | `ade-ui/tests/all/sessions_manage.rs::an_archived_session_waits_on_its_own_line_and_comes_back` |
| `list-delete` | 0.2.0 | `ade-ui/tests/all/sessions_manage.rs::delete_asks_first_and_takes_the_session_out_of_the_window_and_the_store` |
| `list-end` | 0.2.0 | `ade-ui/tests/all/sessions_manage.rs::ending_a_working_session_asks_and_leaves_it_done` |
| `list-resume` | 0.1.0 | `ade-ui/tests/all/projects.rs::an_ended_session_is_read_from_home_and_resumed_only_by_its_button` |
| `list-earlier` | 0.2.0 | `ade-ui/tests/all/sessions_manage.rs::earlier_sessions_unfold_from_the_store_a_page_at_a_time` |
| `list-link` | 0.15.0 | `ade-ui/tests/all/addresses.rs::a_link_from_the_menu_opens_its_session_again` |
| `list-back` | 0.3.0 | `ade-ui/tests/all/left_open.rs::sessions_that_were_open_yesterday_stand_in_their_place` |

## two-sessions

Code: `ade-ui/src/session/beside.rs`, `ade-ui/src/session/pair.rs`, `ade-ui/src/shortcuts/beside.rs`, `ade-ui/src/cockpit/pair.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `two-open` | 0.6.2 | `ade-ui/tests/all/two_sessions.rs::a_session_opens_beside_from_its_menu_and_by_a_click_with_option` |
| `two-active` | 0.6.2 | `ade-ui/tests/all/two_sessions.rs::enter_and_stop_reach_only_the_active_agent` |
| `two-close` | 0.6.2 | `ade-ui/tests/all/two_sessions.rs::a_column_closes_with_its_session_and_the_other_stays` |
| `two-restart` | 0.6.2 | `ade-ui/tests/all/two_sessions.rs::two_sessions_are_there_again_after_a_restart` |
| `two-sheet` | 0.13.0 | `ade-ui/tests/all/chat_sheets.rs::two_chats_are_one_sheet_with_a_seam` |

## other-agents

Code: `ade-acp`, `ade-ui/src/session/guests.rs`, `ade-ui/src/new_session/guests.rs`, `ade-host/src/guests.rs`, `ade-core/src/guest`

| Sub-feature | Since | Test |
| - | - | - |
| `agent-shell` | 0.1.0 | `ade-ui/tests/all/terminals.rs::a_new_session_runs_its_program_in_the_terminal_tab` |
| `agent-codex` | 0.1.0 | `ade-bridge/src/readiness/claude.rs::codex_is_known_once_the_shell_is_up` |
| `agent-gemini` | 0.10.0 | `ade-acp/tests/all/as_gemini.rs::every_command_of_the_guard_is_known_by_its_title` |
| `agent-own` | 0.10.0 | `ade-ui/tests/all/guests_chosen.rs::an_agent_of_ones_own_is_added_once_and_kept` |
| `agent-lacks` | 0.10.0 | `ade-ui/tests/all/guests.rs::what_an_agent_cannot_is_nowhere_and_nothing_is_greyed_for_it` |
| `agent-unasked` | 0.10.0 | `ade-acp/tests/all/as_gemini.rs::a_dangerous_command_it_ran_by_itself_is_stopped` |
| `agent-checked` | 0.10.0 | `ade-acp/tests/all/checked.rs::the_checks_send_another_agent_back_and_its_proof_is_the_same` |

## variants

Code: `ade-ui/src/variants`, `ade-ui/src/new_session/several.rs`, `ade-core/src/variants`, `ade-host/src/queue/variants`, `ade-git/src/retire.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `variants-start` | 0.10.0 | `ade-ui/tests/all/variants_form.rs::a_task_is_tried_in_three_ways_from_the_form` |
| `variants-forecast` | 0.10.0 | `ade-core/src/forecast/tests.rs::what_may_reach_the_reserve_is_told_and_the_nearer_window_speaks` |
| `variants-compare` | 0.10.0 | `ade-ui/tests/all/variants.rs::the_columns_stand_side_by_side_at_every_width` |
| `variants-take` | 0.10.0 | `ade-ui/tests/all/variants.rs::take_this_asks_only_while_somebody_works_and_takes_one` |
| `variants-kept` | 0.10.0 | `ade-git/tests/all/retire.rs::an_untouched_copy_leaves_and_its_work_comes_back_byte_for_byte` |
| `variants-one-line` | 0.10.0 | `ade-ui/tests/all/variants.rs::three_variants_are_one_line_and_one_who_needs_you` |

## phone

Code: `ade-ui/src/phone`, `ade-ui/src/cockpit/phone.rs`, `ade-bridge/src/phone`, `ade-host/src/phone`, `ade-core/src/phone`

| Sub-feature | Since | Test |
| - | - | - |
| `phone-send` | 0.10.0 | `ade-ui/tests/all/phone.rs::a_session_is_sent_to_the_phone_and_the_wish_can_be_taken_back` |
| `phone-code` | 0.10.0 | `ade-ui/tests/all/phone.rs::a_linked_session_shows_its_link_as_a_picture_and_to_copy` |
| `phone-lacks` | 0.10.0 | `ade-ui/tests/all/phone.rs::what_is_missing_stands_in_the_place_of_the_invitation` |
| `phone-race` | 0.10.0 | `ade-bridge/tests/all/phone_race.rs::an_answer_from_elsewhere_closes_the_card_and_a_late_allow_changes_nothing` |
| `phone-denied-ran` | 0.10.0 | `ade-ui/tests/all/phone.rs::a_denial_that_did_not_hold_is_seen_without_opening_anything` |
| `phone-night` | 0.10.0 | `ade-ui/tests/all/phone_night.rs::the_queue_says_that_the_night_goes_without_the_phone_and_why` |
| `phone-disconnect` | 0.10.0 | `ade-ui/tests/all/phone_leaves.rs::a_phone_is_disconnected_after_the_turn_and_not_in_it` |

## message-box

Code: `ade-ui/src/session/composer.rs`, `ade-ui/src/session/island.rs`, `ade-ui/src/session/spoken.rs`, `ade-ui/src/session/queue`, `ade-ui/src/session/shelf`, `ade-ui/src/session/slash.rs`, `ade-ui/src/session/goal.rs`, `ade-ui/src/carried`, `ade-ui/src/outbox.rs`, `ade-voice`

| Sub-feature | Since | Test |
| - | - | - |
| `box-island` | 0.13.0 | `ade-ui/tests/all/composer_island.rs::the_composer_is_an_island_of_its_own_as_wide_as_the_chat` |
| `box-send` | 0.1.0 | `ade-ui/tests/all/shelf.rs::a_message_goes_with_its_files_and_the_shelf_is_empty_again` |
| `box-queue` | 0.2.0 | `ade-ui/tests/all/composer_keys.rs::a_message_written_while_the_agent_works_waits_in_the_queue` |
| `box-saved` | 0.13.0 | `ade-ui/tests/all/saved_prompts.rs::a_saved_request_is_put_in_beside_the_draft_and_nothing_is_sent` |
| `box-force` | 0.13.0 | `ade-ui/tests/all/composer_force.rs::a_forced_message_enters_the_turn_and_the_queue_stays` |
| `box-draft` | 0.2.0 | `ade-ui/tests/all/unsent.rs::a_draft_and_the_queue_come_back_with_their_session` |
| `box-recall` | 0.2.0 | `ade-ui/tests/all/composer_recall.rs::arrows_walk_the_earlier_prompts_and_come_back_to_empty` |
| `box-change` | 0.6.2 | `ade-ui/tests/all/message_change.rs::the_agent_is_stopped_first_and_the_message_goes_once` |
| `box-stop` | 0.2.0 | `ade-ui/tests/all/composer_stop.rs::stop_sends_one_escape_and_not_twice_within_a_second` |
| `box-files` | 0.5.0 | `ade-ui/tests/all/drop.rs::dropped_files_stand_above_the_words_and_go_with_them` |
| `box-slash` | 0.1.0 | `ade-ui/tests/all/composer_commands.rs::a_slash_opens_the_command_list_and_enter_runs_the_chosen_command` |
| `box-choices` | 0.7.0 | `ade-ui/tests/all/composer_keys.rs::keys_open_the_effort_switch_the_model_and_the_mode` |
| `box-goal` | 0.1.0 | `ade-ui/tests/all/composer_commands.rs::a_goal_is_written_in_goal_mode_and_shown_until_it_is_stopped` |
| `box-clear` | 0.1.0 | `ade-ui/tests/all/composer_targets.rs::clear_goes_to_the_session_whose_dialog_was_open` |
| `box-voice` | 0.13.0 | `ade-ui/tests/all/voice.rs::without_a_microphone_the_composer_stays_alive` |

## voice

Code: `ade-ui/src/voice`, `ade-ui/src/session/spoken.rs`, `ade-ui/src/folio.rs`, `ade-voice`

| Sub-feature | Since | Test |
| - | - | - |
| `voice-press` | 0.13.1 | `ade-ui/tests/all/voice_press.rs::a_key_that_is_kept_down_does_not_stop_what_it_began` |
| `voice-live` | 0.13.1 | `ade-ui/tests/all/voice_press.rs::the_words_change_in_the_field_while_the_person_speaks` |
| `voice-language` | 0.13.1 | `ade-voice/tests/all/follow.rs::the_language_is_heard_whatever_the_window_speaks` |
| `voice-forms` | 0.13.0 | `ade-ui/tests/all/voice.rs::the_task_of_the_queue_is_dictated_and_not_sent` |
| `voice-searches` | 0.13.0 | `ade-ui/tests/all/voice.rs::a_search_hears_words_without_the_end_of_a_sentence` |
| `voice-code` | 0.13.0 | `ade-ui/tests/all/voice.rs::a_word_is_found_in_the_project_by_voice` |
| `voice-why` | 0.13.0 | `ade-ui/tests/all/voice.rs::a_reason_is_told_beside_the_field_and_goes_by_itself` |
| `voice-stays` | 0.13.0 | `ade-ui/tests/all/voice.rs::words_come_to_the_chat_they_were_said_in` |

## chat

Code: `ade-ui/src/session`, `ade-core/src/timeline`, `ade-core/src/deeds`, `ade-bridge/src/describe`

| Sub-feature | Since | Test |
| - | - | - |
| `chat-text` | 0.1.0 | `ade-ui/tests/all/said.rs::agent_text_with_markdown_takes_its_place_in_the_timeline` |
| `chat-steps` | 0.1.0 | `ade-ui/tests/all/window.rs::a_tool_row_expands_inline_and_collapses_again` |
| `chat-line` | 0.4.0 | `ade-ui/tests/all/motion.rs::a_working_agent_breathes_in_its_session_until_motion_is_reduced` |
| `chat-helpers` | 0.2.0 | `ade-ui/tests/all/window_subagents.rs::a_click_unfolds_the_steps_and_the_report_of_one_subagent` |
| `chat-tasks` | 0.1.0 | `ade-bridge/tests/all/tasks.rs::created_and_completed_tasks_become_the_checklist` |
| `chat-long` | 0.5.1 | `ade-ui/tests/all/pages.rs::a_long_chat_opens_with_its_end_and_the_rest_comes_with_scrolling` |
| `chat-mcp` | 0.13.0 | `ade-ui/tests/all/server_calls.rs::a_call_alone_says_its_server_tool_state_and_time` |
| `chat-calls` | 0.15.0 | `ade-ui/tests/all/chat_calls.rs::the_feed_holds_every_call_of_a_recorded_session` |
| `chat-find` | 0.13.0 | `ade-ui/tests/all/chat_find.rs::a_word_is_walked_through_the_whole_chat_in_a_circle` |
| `chat-as-text` | 0.13.0 | `ade-ui/tests/all/chat_text.rs::a_long_old_chat_is_copied_whole_and_without_keys` |
| `chat-still` | 0.5.1 | `ade-ui/tests/all/still_text.rs::an_answer_to_the_main_agent_does_not_move_the_text` |
| `chat-pictures` | 0.5.0 | `ade-ui/tests/all/shelf.rs::a_picture_opens_large_and_the_arrows_go_through_them` |
| `chat-paths` | 0.8.0 | `ade-ui/tests/all/output_paths.rs::a_file_in_the_output_of_a_command_opens_with_a_press` |
| `chat-copy` | 0.6.2 | `ade-ui/tests/all/message_change.rs::a_sent_message_is_selected_with_the_mouse_and_copied` |
| `chat-goal-reached` | 0.8.0 | `ade-ui/tests/all/win.rs::a_goal_that_is_reached_is_a_victory_told_once_until_the_next_turn` |

## line-of-work

Code: `ade-core/src/line_of_work`, `ade-core/src/store/line.rs`, `ade-ui/src/workline`, `ade-ui/src/session/workline.rs`, `ade-ui/src/cockpit/worklines.rs`, `ade-ui/src/cockpit/of_request.rs`, `ade-ui/src/panel/of_request.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `line-signs` | 0.11.0 | `ade-ui/tests/all/workline.rs::every_request_is_a_sign_of_what_came_of_it` |
| `line-count` | 0.15.0 | `ade-ui/tests/all/workline_count.rs::the_head_of_a_chat_counts_the_requests_of_its_line_in_words` |
| `line-state` | 0.11.0 | `ade-ui/tests/all/workline.rs::the_last_sign_is_the_word_of_the_state` |
| `line-turn` | 0.11.0 | `ade-ui/tests/all/workline.rs::a_turn_grows_by_its_plan_or_by_its_steps` |
| `line-hint` | 0.11.0 | `ade-ui/tests/all/workline.rs::the_hint_tells_the_request_and_its_facts` |
| `line-go` | 0.11.0 | `ade-ui/tests/all/workline.rs::a_click_leads_the_chat_and_the_end_brings_it_back` |
| `line-lead` | 0.11.0 | `ade-ui/tests/all/workline.rs::the_chat_goes_with_the_pointer` |
| `line-keys` | 0.11.0 | `ade-ui/tests/all/workline.rs::the_line_is_one_stop_of_the_keyboard` |
| `line-long` | 0.11.0 | `ade-ui/src/workline/lay.rs::as_many_requests_stand_apart_as_the_design_says` |
| `line-home` | 0.11.0 | `ade-ui/tests/all/workline.rs::home_draws_the_line_of_who_works` |
| `line-morning` | 0.11.0 | `ade-ui/src/home/tests/night.rs::the_night_is_a_ladder_in_the_order_of_time` |
| `line-edits` | 0.11.0 | `ade-ui/tests/all/workline.rs::the_edits_of_one_request_stand_beside_the_chat` |
| `line-broke` | 0.11.0 | `ade-ui/tests/all/broke.rs::the_search_walks_over_the_line_of_work` |
| `line-absent` | 0.11.0 | `ade-ui/tests/all/workline.rs::the_row_of_the_steps_stays_where_there_is_no_line` |

## cards

Code: `ade-ui/src/session/cards`, `ade-core/src/wish`, `ade-core/src/plain.rs`, `ade-bridge/src/engine`, `ade-bridge/src/denial.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `card-allow` | 0.1.0 | `ade-ui/tests/all/window_cards.rs::a_permission_card_sends_the_decision_the_user_clicked` |
| `card-words` | 0.6.0 | `ade-ui/tests/all/cards_wish.rs::a_card_says_what_the_command_will_do` |
| `card-server` | 0.15.0 | `ade-ui/tests/all/cards_server.rs::a_call_of_a_server_says_where_it_goes_and_whether_it_changes` |
| `card-always` | 0.2.0 | `ade-ui/tests/all/window_requests.rs::a_card_says_what_allow_always_will_do_under_that_button` |
| `card-auto` | 0.6.2 | `ade-ui/tests/all/cards_auto.rs::the_word_is_there_only_where_auto_is_a_step_forward` |
| `card-reply` | 0.2.0 | `ade-ui/tests/all/window_asks.rs::enter_in_the_field_denies_with_what_was_written` |
| `card-final` | 0.6.0 | `ade-ui/tests/all/cards_wish.rs::what_cannot_be_undone_is_said_and_the_keyboard_stands_on_deny` |
| `card-tall` | 0.15.0 | `ade-ui/tests/all/cards_tall.rs::a_request_taller_than_the_chat_shows_who_asks` |
| `card-question` | 0.1.0 | `ade-ui/tests/all/cards_keys.rs::arrows_walk_the_options_and_tab_leaves_them_as_one_stop` |
| `card-below` | 0.13.0 | `ade-ui/tests/all/question_below.rs::an_open_question_stands_on_the_place_of_the_composer` |
| `card-plan` | 0.6.1 | `ade-ui/tests/all/cards_plan.rs::notes_go_with_the_reply_as_one_text` |
| `card-helper` | 0.2.0 | `ade-ui/tests/all/cards_told.rs::a_card_says_which_subagent_asks_at_every_width` |
| `card-meant` | 0.5.1 | `ade-ui/tests/all/cards_meant.rs::a_request_that_has_just_come_is_not_allowed_by_a_click_on_its_way` |
| `card-elsewhere` | 0.5.1 | `ade-bridge/tests/all/replay.rs::a_prompt_answered_in_the_terminal_closes_its_card` |

## guard

Code: `ade-core/src/guard`, `ade-bridge/src/guards.rs`, `ade-bridge/src/secret_guard.rs`, `ade-bridge/src/window_guard.rs`, `ade-bridge/src/orchestrator_guard.rs`, `ade-core/src/veil`, `ade-core/src/strangers.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `guard-final` | 0.7.0 | `ade-bridge/tests/all/guarded.rs::what_cannot_be_undone_is_asked_about_whoever_wants_it` |
| `guard-server` | 0.7.0 | `ade-core/tests/all/guarded/mod.rs::every_command_of_the_table_is_asked_about_or_left_alone` |
| `guard-downloaded` | 0.8.0 | `ade-core/tests/all/guarded/mod.rs::every_command_of_the_table_is_asked_about_or_left_alone` |
| `guard-strangers` | 0.7.0 | `ade-bridge/tests/all/guarded.rs::the_text_of_others_runs_nothing_without_a_card` |
| `guard-secret-commit` | 0.7.0 | `ade-bridge/tests/all/secret_guard.rs::an_agent_that_commits_the_env_asks_first` |
| `guard-secret-hidden` | 0.6.2 | `ade-bridge/tests/all/hushed.rs::what_a_command_prints_of_a_private_file_is_never_told` |
| `guard-lead` | 0.2.0 | `ade-bridge/tests/all/orchestrator.rs::the_main_agent_of_an_orchestrating_session_may_not_write_code` |
| `guard-windows` | 0.2.0 | `ade-bridge/tests/all/attention.rs::a_device_window_from_the_shell_is_refused_and_other_commands_pass` |
| `guard-phone` | 0.13.0 | `ade-bridge/tests/all/phone_card.rs::a_deed_on_a_phone_is_asked_about_before_it_runs_and_looking_is_not` |
| `guard-stays` | 0.8.0 | `ade-ui/tests/all/wiped_hooks.rs::an_agent_begun_after_the_file_was_wiped_is_guarded` |
| `guard-frozen` | 0.2.0 | `ade-bridge/tests/all/stalled.rs::an_usta_that_hangs_refuses_every_call_for_a_minute_and_then_costs_nothing` |
| `guard-off` | 0.7.0 | `ade-ui/tests/all/keys.rs::the_guard_is_turned_off_and_on_again_in_settings` |

## team

Code: `ade-ui/src/team`, `ade-core/src/team`, `ade-ui/src/session/crew`

| Sub-feature | Since | Test |
| - | - | - |
| `team-tab` | 0.3.0 | `ade-ui/tests/all/team_view/list.rs::a_session_without_a_team_has_no_tab_for_it` |
| `team-member` | 0.3.0 | `ade-ui/tests/all/team_view/list.rs::a_member_opens_with_its_report_and_leads_to_the_chat` |
| `team-answer` | 0.3.0 | `ade-ui/tests/all/team_view/asks.rs::a_permission_is_answered_from_the_team` |
| `team-score` | 0.7.0 | `ade-ui/tests/all/team_view/score.rs::the_team_takes_the_whole_window_and_gives_it_back` |
| `team-past` | 0.7.0 | `ade-ui/tests/all/team_view/score.rs::the_line_pulled_back_shows_the_past_and_returns_when_it_is_let_go` |
| `team-messages` | 0.3.0 | `ade-ui/tests/all/team_view/list.rs::the_filter_of_the_messages_goes_with_its_team` |
| `team-shared-file` | 0.3.0 | `ade-ui/tests/all/team_view/list.rs::a_file_of_two_agents_is_named_and_opens_its_changes` |

## side-talk

Code: `ade-ui/src/session/side_talk.rs`, `ade-ui/src/cockpit/side_talk.rs`, `ade-core/src/whisper.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `side-ask` | 0.9.0 | `ade-ui/tests/all/side_talk.rs::a_question_on_the_side_is_answered_in_the_sheet_and_nowhere_else` |
| `side-draft` | 0.9.0 | `ade-ui/tests/all/side_talk.rs::a_draft_in_the_terminal_is_put_by_before_the_question` |
| `side-silent` | 0.9.0 | `ade-ui/tests/all/side_talk.rs::an_answer_that_never_comes_is_said_and_the_line_is_free_again` |

## continue-separately

Code: `ade-ui/src/session/apart.rs`, `ade-ui/src/cockpit/apart.rs`, `ade-ui/src/cockpit/slots/forking.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `fork-here` | 0.8.0 | `ade-ui/tests/all/fork.rs::from_an_earlier_message_the_talk_ends_with_its_answer` |
| `fork-worktree` | 0.8.0 | `ade-ui/tests/all/fork.rs::in_its_own_worktree_it_begins_where_the_first_one_stands` |

## go-back

Code: `ade-ui/src/session/back`, `ade-ui/src/cockpit/back.rs`, `ade-git/src/checkpoint`, `ade-git/src/foresight.rs`, `ade-bridge/src/engine`

| Sub-feature | Since | Test |
| - | - | - |
| `back-list` | 0.7.0 | `ade-git/tests/all/foreseen.rs::a_look_ahead_tells_what_would_change_and_changes_nothing` |
| `back-mine` | 0.7.0 | `ade-git/tests/all/foreseen.rs::what_a_person_changed_after_the_turn_is_his_and_can_be_left_alone` |
| `back-undo` | 0.7.0 | `ade-git/tests/all/checkpoint.rs::going_back_can_itself_be_taken_back` |
| `back-since` | 0.7.0 | none |
| `back-goal` | 0.8.0 | `ade-ui/tests/all/goal_back.rs::the_goal_leads_back_to_the_files_before_it` |

## rules-from-messages

Code: `ade-ui/src/session/rule`, `ade-ui/src/cockpit/rules`, `ade-mcp/src/rule.rs`, `ade-project/src/knowledge`

| Sub-feature | Since | Test |
| - | - | - |
| `rule-make` | 0.9.0 | `ade-ui/tests/all/rules/mod.rs::two_presses_lead_from_a_message_to_a_saved_rule` |
| `rule-offer` | 0.9.0 | `ade-ui/tests/all/rules/mod.rs::an_offer_of_the_agent_waits_for_the_person` |
| `rule-no` | 0.9.0 | `ade-ui/tests/all/rules/mod.rs::a_no_is_remembered_and_the_agent_hears_of_it` |
| `rule-quarrel` | 0.9.0 | `ade-ui/tests/all/rules/mod.rs::a_rule_that_stands_already_and_one_that_quarrels_lead_to_the_old_one` |
| `rule-delete` | 0.9.0 | `ade-ui/tests/all/knowledge.rs::a_rule_of_the_project_is_deleted_where_it_is_seen` |

## drawings

Code: `ade-draw`, `ade-ui/src/drawing`, `ade-ui/src/figures`, `ade-mcp/src/drawing.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `draw-tool` | 0.2.0 | `ade-ui/tests/all/drawings.rs::a_drawing_stands_in_the_chat_and_says_what_it_shows` |
| `draw-mermaid` | 0.2.0 | `ade-ui/tests/all/drawings.rs::a_mermaid_block_is_drawn_and_an_unknown_one_stays_code` |
| `draw-large` | 0.2.0 | `ade-ui/tests/all/drawings.rs::a_click_and_enter_open_it_large_and_escape_closes_it` |
| `draw-change` | 0.2.0 | `ade-ui/tests/all/drawings.rs::the_same_name_changes_the_drawing_and_leaves_a_line_that_leads_to_it` |
| `draw-refused` | 0.15.0 | `ade-ui/tests/all/drawings.rs::a_picture_the_renderer_refuses_says_so_in_its_place` |
| `draw-seen` | 0.15.0 | `ade-ui/tests/all/drawings_refused.rs::the_toolbox_the_window_settles_asks_the_renderer_of_the_window` |

## proof

Code: `ade-core/src/proof`, `ade-bridge/src/proofs`, `ade-ui/src/session/passing.rs`, `ade-ui/src/session/broke`, `ade-core/src/broke`, `ade-bridge/src/broke`

| Sub-feature | Since | Test |
| - | - | - |
| `proof-commit` | 0.11.0 | `ade-ui/tests/all/same_folder.rs::the_word_about_the_tests_stands_at_the_commit_of_the_session` |
| `proof-line` | 0.6.1 | `ade-core/tests/all/proof_told.rs::every_turn_has_one_line_of_proof` |
| `proof-since` | 0.6.1 | `ade-bridge/tests/all/proof_since.rs::a_commit_of_the_same_files_keeps_the_proof_and_a_commit_of_others_does_not` |
| `proof-one-word` | 0.9.0 | `ade-ui/src/home/tests/one_word.rs::a_row_and_the_headline_say_what_the_checks_said` |
| `proof-details` | 0.6.1 | `ade-ui/tests/all/run.rs::check_results_show_in_the_row_of_the_session` |
| `proof-green-again` | 0.6.2 | `ade-ui/tests/all/win.rs::a_red_check_that_turns_green_is_told_once_and_moves_nothing` |
| `broke-find` | 0.9.0 | `ade-ui/tests/all/broke.rs::a_red_check_leads_to_the_message_that_broke_it_and_back_before_it` |
| `broke-unsteady` | 0.9.0 | `ade-bridge/tests/all/broke.rs::a_flickering_check_blames_nobody_in_ten_searches` |
| `broke-back` | 0.9.0 | `ade-bridge/tests/all/broke.rs::what_the_person_changed_by_hand_is_not_put_down_to_the_agent` |

## troubles

Code: `ade-ui/src/session/notice`, `ade-ui/src/trouble`, `ade-ui/src/fault`, `ade-bridge/src/trouble`, `ade-bridge/src/engine`, `ade-core/src/lack.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `trouble-limit` | 0.2.0 | `ade-ui/tests/all/failures.rs::a_limit_counts_down_and_continue_lights_up_when_it_is_over` |
| `trouble-network` | 0.2.0 | `ade-ui/tests/all/failures.rs::a_connection_that_comes_back_is_noticed` |
| `trouble-sign-in` | 0.2.0 | `ade-ui/tests/all/failures.rs::an_expired_sign_in_goes_on_in_a_new_run_after_signing_in` |
| `trouble-crash` | 0.2.0 | `ade-ui/tests/all/starts.rs::a_crash_keeps_the_conversation_and_goes_on_in_one_press` |
| `trouble-silent` | 0.2.0 | `ade-ui/tests/all/no_news.rs::a_turn_without_news_says_so_unless_a_step_runs` |
| `trouble-circle` | 0.2.0 | `ade-bridge/tests/all/brief.rs::a_command_that_fails_the_same_way_three_times_is_told_once_to_both` |
| `trouble-stand-in` | 0.2.0 | `ade-host/src/launch/line.rs::a_busy_model_has_a_stand_in_and_the_smallest_has_none` |
| `trouble-facts` | 0.2.0 | `ade-bridge/tests/all/brief.rs::after_compaction_the_agent_gets_the_facts_and_a_fresh_start_gets_none` |
| `trouble-kept` | 0.2.0 | `ade-ui/tests/all/troubles_kept.rs::a_turn_that_was_cut_needs_the_person_until_it_goes_on_or_is_archived` |

## changes

Code: `ade-ui/src/panel/changes`, `ade-ui/src/cockpit/review`, `ade-git/src/diff.rs`, `ade-git/src/revert.rs`, `ade-git/src/discard.rs`, `ade-git/src/watch.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `changes-live` | 0.1.0 | `ade-ui/tests/all/changes.rs::an_edit_made_by_someone_else_shows_up_and_one_hunk_is_taken_back` |
| `changes-list` | 0.6.2 | `ade-ui/tests/all/changes.rs::the_list_of_files_leads_to_each_of_them` |
| `changes-viewed` | 0.1.0 | `ade-ui/tests/all/changes_files.rs::a_file_marked_viewed_opens_again_when_it_changes` |
| `changes-side` | 0.1.0 | `ade-ui/tests/all/changes_files.rs::the_diff_can_be_read_side_by_side_and_a_file_can_be_put_aside` |
| `changes-comment` | 0.1.0 | `ade-ui/tests/all/changes_comment.rs::a_comment_on_a_line_lands_in_the_message_box_and_is_not_sent` |
| `changes-edit` | 0.8.0 | `ade-ui/tests/all/review_edit.rs::a_line_is_changed_where_it_is_read_and_can_be_undone` |
| `changes-stage` | 0.1.0 | `ade-ui/tests/all/changes.rs::a_file_is_staged_and_committed_from_the_panel` |
| `changes-revert` | 0.1.0 | `ade-ui/tests/all/changes_race.rs::revert_takes_back_the_change_that_was_on_screen_when_it_was_clicked` |
| `changes-discard-all` | 0.6.2 | `ade-ui/tests/all/changes.rs::all_edits_are_discarded_after_a_question_and_come_back` |
| `changes-pictures` | 0.8.0 | `ade-ui/tests/all/changes_pictures.rs::a_changed_picture_is_shown_and_a_broken_one_is_told` |
| `changes-shared` | 0.2.0 | `ade-ui/tests/all/sharing.rs::two_agents_in_one_file_are_told_and_the_note_can_be_put_away` |
| `changes-no-git` | 0.2.0 | `ade-ui/tests/all/git_troubles.rs::a_folder_without_git_can_begin_with_it` |

## commit-and-push

Code: `ade-ui/src/panel/changes/road`, `ade-ui/src/panel/changes/next`, `ade-ui/src/cockpit/git`, `ade-git/src/actions.rs`, `ade-git/src/pull.rs`, `ade-git/src/merge.rs`, `ade-git/src/snag`, `ade-ui/src/publish.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `commit-quick` | 0.3.0 | `ade-ui/tests/all/commit_quick.rs::a_commit_takes_two_keys` |
| `commit-described` | 0.15.0 | `ade-ui/tests/all/commit_described.rs::a_commit_nobody_named_says_what_the_agent_did` |
| `commit-seen` | 0.3.0 | `ade-git/tests/all/commit_seen.rs::what_came_or_changed_after_the_look_stays_out` |
| `commit-request` | 0.9.0 | `ade-ui/tests/all/commit_quick.rs::a_request_is_added_by_a_press_and_goes_as_it_stands_in_the_field` |
| `commit-secret` | 0.7.0 | `ade-git/tests/all/staged.rs::what_goes_into_a_commit_is_told_without_the_secret_files` |
| `commit-road` | 0.7.0 | `ade-ui/src/panel/changes/road/tests.rs::the_road_says_where_one_stands` |
| `push-server` | 0.1.0 | `ade-ui/tests/all/git_troubles.rs::a_push_behind_the_server_is_repaired_in_one_press` |
| `push-new-server` | 0.2.0 | `ade-ui/tests/all/git_servers.rs::a_project_without_a_server_gets_one_where_push_is` |
| `push-says-where` | 0.10.0 | `ade-ui/src/panel/changes/next/tests.rs::a_server_with_a_name_is_called_by_it` |
| `merge-worktree` | 0.1.0 | `ade-git/tests/all/pool_lifecycle.rs::a_finished_slot_merges_into_the_main_worktree` |
| `merge-conflict` | 0.2.0 | `ade-ui/tests/all/git_troubles.rs::a_conflict_changes_nothing_and_goes_to_the_agent_as_a_draft` |
| `git-in-words` | 0.2.0 | `ade-ui/tests/all/commit_quick.rs::what_git_says_goes_by_itself_but_never_with_an_undo` |

## pull-requests

Code: `ade-forge`, `ade-ui/src/forge`, `ade-ui/src/panel/changes/sheet`, `ade-ui/src/cockpit/forge`, `ade-core/src/forge`

| Sub-feature | Since | Test |
| - | - | - |
| `pr-open` | 0.7.0 | `ade-ui/tests/all/pr_form.rs::a_pr_is_opened_with_my_words_and_found_at_once` |
| `pr-checks` | 0.7.0 | `ade-ui/tests/all/pr_sheet.rs::running_checks_stand_as_a_strip_that_folds_when_all_have_passed` |
| `pr-page` | 0.11.0 | `ade-ui/tests/all/changes_pr.rs::the_foot_says_how_the_pr_of_the_branch_stands` |
| `pr-comments` | 0.7.0 | `ade-ui/tests/all/pr_sheet.rs::comments_name_who_is_outside_and_go_to_the_agent_as_quotes` |
| `pr-give` | 0.7.0 | `ade-ui/tests/all/pr_sheet.rs::the_log_goes_into_the_message_box_beside_my_words_and_only_once` |
| `pr-mend` | 0.8.0 | `ade-ui/tests/all/pr_mend.rs::with_a_host_claude_may_fix_it_after_one_question` |
| `pr-again` | 0.7.0 | `ade-ui/tests/all/pr_merge.rs::a_check_that_was_not_run_is_run_again` |
| `pr-merge` | 0.7.0 | `ade-ui/tests/all/pr_merge.rs::a_green_pr_is_merged_after_one_question` |
| `pr-after` | 0.7.0 | `ade-ui/tests/all/pr_issue.rs::an_issue_that_stayed_open_after_the_merge_is_told_and_closed` |
| `pr-issue-note` | 0.15.0 | `ade-ui/tests/all/issue_note.rs::a_comment_goes_to_the_issue_once_and_only_after_the_button` |
| `pr-home` | 0.7.0 | `ade-ui/tests/all/pr_home.rs::a_resting_session_stands_where_its_pr_puts_it` |
| `pr-gitlab` | 0.7.0 | `ade-forge/tests/all/lab.rs::a_merge_request_is_read_with_the_jobs_of_its_pipeline` |
| `pr-way-in` | 0.10.0 | `ade-ui/tests/all/way_in.rs::whoever_is_not_signed_in_is_led_in_and_then_the_pr_opens` |
| `pr-take-along` | 0.10.0 | `ade-ui/tests/all/nowhere.rs::a_merge_says_what_is_left_open_and_takes_my_commits_along` |
| `pr-taken-in` | 0.11.0 | `ade-ui/tests/all/pr_taken_in.rs::what_was_merged_comes_into_the_project_by_one_button` |

## commits

Code: `ade-ui/src/commits`, `ade-git/src/history`

| Sub-feature | Since | Test |
| - | - | - |
| `commits-tree` | 0.3.0 | `ade-ui/tests/all/commits.rs::the_history_of_the_open_project_stands_in_the_right_island` |
| `commits-open` | 0.3.0 | `ade-ui/tests/all/commits.rs::a_click_opens_a_commit_beside_the_tree_and_escape_leaves_it` |
| `commits-server` | 0.3.0 | `ade-ui/tests/all/commits_edges.rs::my_branch_says_in_words_what_the_server_has` |
| `commits-agents` | 0.3.0 | `ade-ui/tests/all/commits.rs::a_worktree_of_an_agent_grows_beside_the_line_of_the_project` |
| `commits-branch` | 0.3.0 | `ade-ui/tests/all/commits_edges.rs::a_branch_made_in_the_tree_is_seen_there` |

## collisions

Code: `ade-ui/src/cockpit/collisions`, `ade-ui/src/home/collide.rs`, `ade-git/src/collide`

| Sub-feature | Since | Test |
| - | - | - |
| `collide-told` | 0.8.0 | `ade-ui/tests/all/collisions.rs::a_collision_is_seen_soon_after_the_second_edit_and_goes_when_it_is_taken_back` |
| `collide-open` | 0.8.0 | `ade-ui/tests/all/collisions.rs::both_are_opened_and_warned_and_nothing_is_sent` |
| `collide-warn` | 0.8.0 | `ade-ui/tests/all/collisions.rs::both_are_opened_and_warned_and_nothing_is_sent` |
| `collide-hide` | 0.8.0 | `ade-ui/tests/all/collisions.rs::what_was_put_away_comes_back_only_with_another_file` |
| `collide-file` | 0.8.0 | `ade-ui/tests/all/collisions.rs::other_places_of_one_file_stay_off_home_and_are_told_beside_the_file` |

## why-this-line

Code: `ade-ui/src/panel/changes/why`, `ade-ui/src/cockpit/why.rs`, `ade-git/src/why`, `ade-core/src/why.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `why-line` | 0.8.0 | `ade-ui/tests/all/why.rs::a_line_tells_the_message_the_words_and_the_checks_and_leads_into_the_chat` |
| `why-honest` | 0.8.0 | `ade-git/tests/all/why.rs::a_line_of_a_formatter_and_a_line_of_the_person_are_not_put_down_to_an_edit` |
| `why-messages` | 0.8.0 | `ade-ui/tests/all/why.rs::the_changes_are_told_by_messages_and_by_files_again` |

## files

Code: `ade-ui/src/files`, `ade-files/src/tree`, `ade-files/src/index.rs`, `ade-files/src/watch.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `files-tree` | 0.8.0 | `ade-ui/tests/all/files_tree.rs::folders_open_by_the_arrows_and_a_file_by_a_click` |
| `files-filter` | 0.8.0 | `ade-ui/tests/all/files_tree.rs::letters_filter_the_tree_and_escape_brings_it_back` |
| `files-new` | 0.8.0 | `ade-ui/tests/all/files_tree.rs::a_new_file_is_named_in_its_place_and_opened` |
| `files-rename` | 0.8.0 | `ade-ui/tests/all/files_tree.rs::a_new_name_takes_the_open_tab_along_and_can_be_undone` |
| `files-trash` | 0.8.0 | `ade-ui/tests/all/files_tree.rs::a_file_goes_into_the_bin_and_comes_back` |
| `files-live` | 0.8.0 | `ade-ui/tests/all/files_tree.rs::a_file_that_an_agent_edits_is_not_binned_without_a_word` |
| `files-place` | 0.11.0 | `ade-ui/tests/all/files_place.rs::home_shows_the_folder_of_the_project_and_a_session_its_copy` |
| `files-gone` | 0.15.0 | `ade-ui/tests/all/files_place.rs::a_project_folder_that_is_gone_is_told_as_in_commits` |

## editor

Code: `ade-ui/src/editor`, `ade-files/src`, `ade-ui/src/syntax`

| Sub-feature | Since | Test |
| - | - | - |
| `editor-open` | 0.8.0 | `ade-ui/tests/all/editor_again.rs::the_same_files_are_open_after_a_restart` |
| `editor-save` | 0.8.0 | `ade-ui/tests/all/editor_file.rs::what_is_typed_is_saved_and_the_file_keeps_its_form` |
| `editor-unsaved` | 0.8.0 | `ade-ui/tests/all/editor_again.rs::after_a_fall_the_unsaved_text_is_there_and_says_why` |
| `editor-past` | 0.8.0 | `ade-ui/tests/all/editor_link.rs::an_earlier_text_comes_back_from_the_past_versions` |
| `editor-two` | 0.8.0 | `ade-ui/tests/all/editor_again.rs::two_files_side_by_side_stand_there_after_a_restart` |
| `editor-find` | 0.8.0 | `ade-ui/tests/all/editor_find.rs::a_word_is_found_walked_through_and_left_chosen` |
| `editor-lines` | 0.8.0 | `ade-ui/tests/all/editor_lines.rs::a_line_is_moved_doubled_remarked_and_removed_by_the_keys` |
| `editor-folds` | 0.8.0 | `ade-ui/tests/all/editor_folds.rs::a_place_in_a_fold_is_opened_when_it_is_gone_to` |
| `editor-git-marks` | 0.8.0 | `ade-ui/tests/all/editor_git.rs::changed_lines_are_marked_shown_and_put_back` |
| `editor-steps` | 0.8.0 | `ade-ui/tests/all/editor_follow.rs::the_way_leads_back_and_ahead` |
| `editor-outside` | 0.8.0 | `ade-ui/tests/all/outside.rs::a_file_opens_in_another_program_at_its_line` |
| `editor-private` | 0.8.0 | `ade-ui/tests/all/editor_file.rs::an_unsaved_private_text_is_nowhere_on_the_disk` |

## project-search

Code: `ade-ui/src/editor/hunt`, `ade-files/src/search.rs`, `ade-files/src/many.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `hunt-find` | 0.8.0 | `ade-ui/tests/all/hunt.rs::a_word_is_found_in_the_project_and_enter_leads_to_it` |
| `hunt-replace` | 0.8.0 | `ade-ui/tests/all/hunt.rs::a_word_is_replaced_in_many_files_and_all_of_it_is_undone` |
| `hunt-choose` | 0.8.0 | `ade-ui/tests/all/hunt.rs::what_is_left_out_stays_and_an_unsaved_text_is_not_written` |
| `hunt-narrow` | 0.8.0 | `ade-ui/tests/all/hunt.rs::an_unfinished_expression_says_so_and_masks_narrow_the_search` |

## language-servers

Code: `ade-lsp`, `ade-ui/src/editor/tongue`

| Sub-feature | Since | Test |
| - | - | - |
| `lsp-start` | 0.8.0 | `ade-ui/tests/all/tongues.rs::a_server_starts_only_when_the_person_allows_it_and_shows_mistakes` |
| `lsp-errors` | 0.8.0 | `ade-lsp/tests/all/race_of_answers.rs::mistakes_are_told_by_the_server_and_asked_for` |
| `lsp-words` | 0.8.0 | `ade-ui/tests/all/tongue_offers.rs::a_word_is_offered_while_it_is_typed_and_brings_its_import` |
| `lsp-definition` | 0.8.0 | `ade-ui/tests/all/tongues.rs::a_key_leads_to_the_definition` |
| `lsp-rename` | 0.8.0 | `ade-ui/tests/all/tongue_rename.rs::a_symbol_of_two_files_is_shown_before_it_is_renamed` |
| `lsp-fix` | 0.8.0 | `ade-ui/tests/all/tongue_remedies.rs::a_mistake_is_mended_by_a_fix_of_the_server` |
| `lsp-format` | 0.8.0 | `ade-ui/tests/all/tongue_rename.rs::a_file_is_formatted_on_save_only_when_it_was_asked_for` |
| `lsp-missing` | 0.8.0 | `ade-ui/tests/all/tongues.rs::a_missing_server_and_one_that_fell_say_what_to_do` |

## vim-keys

Code: `ade-vim`, `ade-ui/src/editor/vim`

| Sub-feature | Since | Test |
| - | - | - |
| `vim-on` | 0.8.0 | `ade-ui/tests/all/editor_vim.rs::vim_is_chosen_in_the_settings` |
| `vim-commands` | 0.8.0 | `ade-vim/tests/all/as_vim_does.rs::every_command_does_what_vim_did_with_the_same_text` |
| `vim-mode` | 0.8.0 | `ade-vim/tests/all/own.rs::the_mode_and_what_is_typed_are_told` |

## merge-conflicts

Code: `ade-ui/src/editor/document/merging.rs`, `ade-ui/src/editor/page/merging.rs`, `ade-ui/src/editor/three.rs`, `ade-git/src/merge.rs`, `ade-git/src/halfway.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `merge-open` | 0.8.0 | `ade-git/tests/all/merged_here.rs::a_merge_with_conflicts_stays_open_and_says_who_has_what` |
| `merge-answer` | 0.8.0 | `ade-ui/tests/all/editor_merge.rs::a_conflict_is_settled_place_by_place_and_the_merge_is_made` |
| `merge-whole` | 0.8.0 | `ade-git/tests/all/merged_here.rs::every_file_is_settled_in_its_own_way_and_the_merge_is_made` |
| `merge-give-up` | 0.8.0 | `ade-git/tests/all/merged_here.rs::a_merge_given_up_leaves_every_byte_as_it_was` |
| `merge-ask` | 0.8.0 | `ade-ui/src/fault/worktree.rs::a_conflict_names_its_files_and_is_settled_here_or_by_the_agent` |
| `merge-names` | 0.11.0 | `ade-ui/src/editor/sides.rs::a_side_that_is_the_server_is_called_by_its_place` |
| `merge-drops` | 0.11.0 | `ade-ui/tests/all/editor_losing.rs::before_a_side_is_taken_it_is_said_what_goes` |
| `merge-late-save` | 0.11.0 | `ade-git/tests/all/merged_here.rs::what_is_written_after_a_file_was_settled_goes_into_the_merge` |

## agent-in-the-code

Code: `ade-ui/src/editor/follow.rs`, `ade-ui/src/editor/document/contest.rs`, `ade-ui/src/editor/page/giving.rs`, `ade-files/src/meet.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `with-follow` | 0.8.0 | `ade-ui/tests/all/editor_follow.rs::the_page_goes_after_the_agent_until_a_person_types` |
| `with-join` | 0.8.0 | `ade-ui/tests/all/editor_file.rs::an_edit_of_the_agent_elsewhere_is_joined_when_the_person_saves` |
| `with-clash` | 0.8.0 | `ade-ui/tests/all/editor_file.rs::the_same_lines_changed_by_both_are_not_written` |
| `with-give` | 0.8.0 | `ade-ui/tests/all/editor_chat.rs::chosen_lines_go_to_the_message_field` |

## projects

Code: `ade-ui/src/projects.rs`, `ade-ui/src/projects`, `ade-ui/src/project`, `ade-project/src/detect.rs`, `ade-bridge/src/install.rs`, `ade-bridge/src/install`, `ade-git/src/checkpoint/alone.rs`, `ade-git/src/checkpoint/out.rs`, `ade-git/src/own.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `project-add` | 0.1.0 | `ade-ui/tests/all/projects.rs::adding_a_folder_detects_its_stack_and_a_missing_folder_is_reported` |
| `project-wrote` | 0.15.0 | `ade-ui/tests/all/stays_out.rs::the_page_of_a_new_project_says_once_what_usta_wrote_into_it` |
| `project-order` | 0.1.0 | `ade-ui/tests/all/projects.rs::projects_are_registered_once_reordered_and_removed_with_their_sessions` |
| `project-remove` | 0.1.0 | `ade-ui/tests/all/ground.rs::usta_leaves_every_project_on_one_press_and_takes_nothing_else_along` |
| `project-states` | 0.15.0 | `ade-bridge/tests/all/not_ustas.rs::a_file_usta_never_wrote_beside_its_points_keeps_the_folder_and_the_leave_says_so` |
| `project-out` | 0.15.0 | `ade-bridge/tests/all/kept_out.rs::after_a_leave_a_session_there_keeps_no_point_and_git_usta_does_not_come_back` |
| `project-page` | 0.1.0 | `ade-ui/tests/all/project_edits.rs::half_written_forms_wait_in_their_own_project` |
| `project-inside` | 0.2.0 | `ade-ui/tests/all/ground.rs::a_folder_inside_a_project_is_added_only_when_it_is_meant` |

## project-trouble

Code: `ade-ui/src/cockpit/ground.rs`, `ade-ui/src/cockpit/rehouse.rs`, `ade-project/src/ground.rs`, `ade-git/src/trust`, `ade-ui/src/settings/trusted.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `ground-moved` | 0.2.0 | `ade-ui/tests/all/moved.rs::a_moved_folder_is_told_and_found_again_with_its_sessions` |
| `ground-read-only` | 0.2.0 | `ade-ui/tests/all/ground.rs::a_read_only_folder_is_told_and_works_once_it_may_be_written` |
| `ground-settings` | 0.2.0 | `ade-ui/tests/all/ground.rs::broken_settings_name_the_line_and_their_repair_is_noticed` |
| `ground-back` | 0.2.0 | `ade-ui/tests/all/ground.rs::a_folder_that_comes_back_is_noticed_without_a_restart` |
| `ground-hooks` | 0.1.0 | `ade-ui/tests/all/bridge.rs::adding_a_project_installs_the_hooks_and_removing_it_takes_them_out` |
| `ground-stranger` | 0.8.0 | `ade-ui/tests/all/strange_folder.rs::a_folder_with_its_own_commands_is_asked_about_before_git_is_called` |
| `ground-forget` | 0.8.0 | `ade-ui/tests/all/strange_folder.rs::settings_list_the_trusted_folders_and_forget_one` |

## run-the-app

Code: `ade-ui/src/panel/run_control.rs`, `ade-ui/src/cockpit/run.rs`, `ade-ui/src/cockpit/flutter.rs`, `ade-project/src/on_device`, `ade-project/src/signing.rs`, `ade-ui/src/cockpit/ports.rs`, `ade-project/src/served.rs`, `ade-git/src/ports.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `run-start` | 0.1.0 | `ade-ui/tests/all/run.rs::run_starts_the_dev_command_and_runtime_shows_what_it_serves` |
| `run-offered` | 0.9.0 | `ade-ui/tests/all/app_run.rs::a_project_without_a_page_is_started_from_the_preview_with_one_press` |
| `run-approve` | 0.1.0 | `ade-ui/tests/all/run.rs::commands_that_came_with_the_project_wait_for_approval` |
| `run-ports` | 0.6.2 | `ade-ui/tests/all/ports.rs::two_worktrees_of_one_site_show_two_pages` |
| `run-why-ended` | 0.2.0 | `ade-ui/tests/all/app_run.rs::an_app_that_ended_says_why_in_preview` |
| `run-on-a-device` | 0.13.0 | `ade-project/tests/all/on_device.rs::android_without_flutter_is_installed_and_opened` |
| `run-reload` | 0.13.0 | `ade-ui/tests/all/wired/mod.rs::run_goes_to_the_chosen_phone_and_the_keys_of_flutter_work` |
| `run-signing` | 0.13.0 | `ade-ui/tests/all/wired/mod.rs::a_build_without_a_team_says_what_to_do_in_xcode` |
| `run-setup` | 0.1.0 | `ade-ui/tests/all/run.rs::the_setup_command_runs_from_the_preview_row` |

## checks

Code: `ade-project/src/gates`, `ade-project/src/suggest.rs`, `ade-ui/src/project/checks.rs`, `ade-ui/src/project/checks_tab.rs`, `ade-bridge/src/engine`

| Sub-feature | Since | Test |
| - | - | - |
| `checks-suggested` | 0.1.0 | `ade-ui/tests/all/project.rs::suggested_checks_run_only_in_the_version_the_user_approved` |
| `checks-approve` | 0.1.0 | `ade-ui/tests/all/project.rs::checks_that_came_with_the_project_wait_for_approval` |
| `checks-back` | 0.1.0 | `ade-bridge/tests/all/gates.rs::a_failing_check_sends_the_agent_back_with_the_raw_output_and_a_passing_one_lets_it_stop` |
| `checks-tries` | 0.1.0 | `ade-bridge/tests/all/gates.rs::after_the_allowed_tries_the_agent_may_stop_and_the_session_says_the_checks_failed` |
| `checks-skip` | 0.2.0 | `ade-bridge/tests/all/gate_memory.rs::checks_that_passed_are_not_run_again_until_a_file_changes` |

## knowledge

Code: `ade-ui/src/project/knowledge`, `ade-project/src/knowledge`, `ade-ui/src/decisions`, `ade-project/src/decisions.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `know-list` | 0.7.0 | `ade-ui/tests/all/knowledge.rs::everything_a_session_knows_stands_in_one_place_with_its_weight` |
| `know-quarrel` | 0.7.0 | `ade-ui/tests/all/knowledge.rs::a_remark_is_unfolded_and_hidden` |
| `know-write` | 0.7.0 | `ade-ui/tests/all/knowledge.rs::my_rule_is_written_in_place_and_a_change_from_outside_is_not_lost` |
| `know-memory` | 0.7.0 | `ade-ui/tests/all/knowledge.rs::a_note_goes_to_the_trash_only_after_a_yes` |
| `know-note-line` | 0.9.0 | `ade-ui/tests/all/knowledge.rs::a_note_claude_would_not_find_offers_its_line` |
| `know-prices` | 0.13.0 | `ade-ui/tests/all/server_prices.rs::the_page_counts_the_tools_of_servers_only_when_asked` |
| `know-draft` | 0.7.0 | `ade-ui/tests/all/knowledge_drafts.rs::words_not_saved_come_back_and_never_go_over_a_change_from_outside` |
| `know-decide` | 0.7.0 | `ade-ui/tests/all/decided.rs::an_answer_is_kept_as_a_decision_and_its_mark_stays` |

## agents-and-skills

Code: `ade-ui/src/project/kit.rs`, `ade-ui/src/project/editor.rs`, `ade-ui/src/project/import.rs`, `ade-project/src/kit.rs`, `ade-project/library`

| Sub-feature | Since | Test |
| - | - | - |
| `kit-library` | 0.1.0 | `ade-ui/tests/all/kit.rs::agents_and_skills_are_added_edited_and_imported` |
| `kit-edit` | 0.1.0 | `ade-ui/tests/all/kit.rs::the_model_of_an_agent_is_seen_in_its_row_and_changed_in_its_editor` |
| `kit-import` | 0.1.0 | `ade-ui/tests/all/kit.rs::a_folder_without_prompts_is_told_beside_the_button` |
| `kit-remove` | 0.1.0 | `ade-ui/tests/all/knowledge.rs::an_agent_with_the_name_of_another_is_removed_alone` |

## worktrees

Code: `ade-git/src/pool`, `ade-git/src/include`, `ade-git/src/ignored.rs`, `ade-ui/src/project/worktrees.rs`, `ade-ui/src/project/unfolded.rs`, `ade-ui/src/project/left_behind.rs`, `ade-ui/src/cockpit/slots`

| Sub-feature | Since | Test |
| - | - | - |
| `trees-list` | 0.1.0 | `ade-ui/tests/all/worktrees_tab.rs::the_worktrees_tab_lists_them_keeps_the_limit_and_removes_the_unused` |
| `trees-open` | 0.15.0 | `ade-ui/tests/all/worktrees_tab.rs::the_worktrees_tab_lists_them_keeps_the_limit_and_removes_the_unused` |
| `trees-files` | 0.5.2 | `ade-git/tests/all/include.rs::a_listed_file_comes_along_into_a_new_worktree` |
| `trees-spare` | 0.11.0 | `ade-git/tests/all/pool_holders.rs::a_copy_of_somebody_who_only_answered_does_not_fill_the_pool` |
| `trees-named` | 0.11.0 | `ade-ui/src/editor/tabs.rs::a_working_copy_is_called_by_its_task` |
| `trees-again` | 0.1.0 | `ade-git/tests/all/pool.rs::a_released_slot_is_recycled_with_its_caches_but_without_its_leftovers` |
| `trees-safe` | 0.5.1 | `ade-ui/tests/all/worktree_files.rs::a_worktree_with_files_of_its_own_asks_before_it_goes` |
| `trees-names` | 0.10.0 | `ade-host/src/copies.rs::a_branch_is_called_by_the_words_of_its_task` |
| `trees-merge` | 0.1.0 | `ade-ui/tests/all/worktrees_tab.rs::a_worktree_left_with_commits_is_merged_from_the_list_or_the_refusal_is_explained` |

## own-databases

Code: `ade-services/src/base`, `ade-ui/src/project/bases.rs`, `ade-ui/src/cockpit/bases.rs`, `ade-host/src/bases.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `base-found` | 0.10.0 | `ade-services/tests/all/bases/mod.rs::the_bases_of_a_project_are_found_and_what_is_not_known_is_named` |
| `base-on` | 0.10.0 | `ade-ui/tests/all/bases.rs::the_page_of_the_project_asks_and_says_what_it_does_not_know` |
| `base-own` | 0.10.0 | `ade-ui/tests/all/bases.rs::two_worktrees_do_not_spoil_the_base_of_each_other` |
| `base-never-common` | 0.10.0 | `ade-services/tests/all/bases/mod.rs::a_copy_never_falls_back_to_the_common_base` |
| `base-off` | 0.10.0 | `ade-ui/tests/all/bases.rs::the_bases_of_the_worktrees_are_not_taken_away_before_the_answer` |

## preview

Code: `ade-devices`, `ade-ui/src/glass`, `ade-ui/src/panel/preview.rs`, `ade-ui/src/panel/live.rs`, `ade-ui/src/panel/wired.rs`, `ade-ui/src/panel/phone_log`, `ade-ui/src/cockpit/wired.rs`, `ade-ui/src/panel/runtime.rs`, `ade-mcp`

| Sub-feature | Since | Test |
| - | - | - |
| `live-ios` | 0.2.0 | `ade-ui/tests/all/devices.rs::the_preview_shows_the_screen_of_the_device_the_agent_started` |
| `live-android` | 0.2.0 | `ade-ui/tests/all/preview_touch.rs::each_phone_shows_on_its_own_tab_and_a_click_reaches_it` |
| `live-by-cable` | 0.13.0 | `ade-ui/tests/all/wired/mod.rs::phones_stand_by_cable_each_with_its_state` |
| `live-iphone` | 0.14.0 | `ade-ui/tests/all/wired/iphone.rs::a_chosen_iphone_stands_live_and_a_press_keeps_a_picture` |
| `live-phone-stream` | 0.14.0 | `ade-devices/src/android/mirror/tests/mod.rs::the_stream_takes_over_from_the_stills_and_leaves_nothing_behind` |
| `live-choose` | 0.13.0 | `ade-ui/tests/all/wired/mod.rs::a_chosen_phone_shows_its_screen_and_is_let_go` |
| `live-log` | 0.13.0 | `ade-ui/tests/all/wired/mod.rs::the_log_of_the_app_is_narrowed_and_given_to_the_agent` |
| `live-agent-phone` | 0.13.0 | `ade-mcp/tests/all/by_cable.rs::every_deed_on_a_phone_waits_for_the_card_and_goes_once` |
| `live-phone-extras` | 0.13.0 | `ade-mcp/tests/all/by_cable.rs::a_link_and_a_file_of_the_own_app_need_no_card_and_reach_no_other_app` |
| `live-web` | 0.1.0 | `ade-ui/tests/all/run.rs::a_web_preview_opens_only_web_addresses` |
| `live-requests` | 0.1.0 | `ade-ui/tests/all/run.rs::run_starts_the_dev_command_and_runtime_shows_what_it_serves` |
| `live-touch` | 0.2.0 | `ade-ui/tests/all/live_screen/mod.rs::a_press_a_drag_and_a_lift_reach_the_device_where_they_are_seen` |
| `live-cursor` | 0.2.0 | `ade-ui/tests/all/live_screen/agents.rs::a_screen_shows_the_acts_that_happen_on_it_and_comes_to_rest` |
| `live-takeover` | 0.2.0 | `ade-ui/tests/all/live_screen/agents.rs::the_person_takes_the_screen_over_and_gives_it_back` |
| `live-follows` | 0.2.0 | `ade-ui/tests/all/preview_follows.rs::the_preview_goes_with_the_agent_from_phone_to_phone` |
| `live-two` | 0.2.0 | `ade-ui/tests/all/live_screen/agents.rs::two_agents_are_seen_at_once` |
| `live-missing` | 0.2.0 | `ade-ui/tests/all/devices.rs::a_device_surface_says_what_is_missing_on_this_machine` |
| `live-verify` | 0.2.0 | `ade-ui/tests/all/devices.rs::the_verification_card_shows_the_result_and_the_captures` |
| `live-verify-room` | 0.15.0 | `ade-ui/tests/all/preview_steps.rs::the_steps_give_way_to_the_screen_in_every_window_and_size_of_text` |
| `live-gatekeeper` | 0.2.0 | `ade-mcp/tests/all/gatekeeper.rs::no_sequence_of_six_steps_gets_a_screenshot_the_rules_do_not_allow` |

## point-at-element

Code: `ade-ui/src/panel/pointing.rs`, `ade-ui/src/cockpit/pointed.rs`, `ade-core/src/pointed.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `point-click` | 0.9.0 | `ade-ui/tests/all/pointing.rs::a_click_on_a_button_puts_it_into_the_message_and_sends_nothing` |
| `point-keys` | 0.9.0 | `ade-ui/tests/all/live_screen/pointing.rs::the_keyboard_walks_enter_gives_and_escape_leaves` |
| `point-private` | 0.9.0 | `ade-ui/tests/all/pointing.rs::the_password_never_comes_into_the_message` |

## device-board

Code: `ade-board`, `ade-ui/src/board`, `ade-mcp/src/toolbox`

| Sub-feature | Since | Test |
| - | - | - |
| `board-save` | 0.2.0 | `ade-board/tests/all/recorder.rs::a_run_is_recorded_from_the_last_opening_of_the_app` |
| `board-run` | 0.2.0 | `ade-ui/tests/all/board_start.rs::a_run_is_put_together_started_and_told_and_the_secret_is_kept_nowhere` |
| `board-lanes` | 0.2.0 | `ade-ui/tests/all/board_scenes.rs::the_board_shows_three_devices_at_once_each_with_its_picture` |
| `board-part` | 0.2.0 | `ade-ui/tests/all/board.rs::every_mark_has_words_and_the_row_where_lanes_part_says_why` |
| `board-report` | 0.2.0 | `ade-ui/tests/all/board_scenes.rs::the_report_of_the_scene_has_a_picture_and_a_film_that_plays` |
| `board-secret` | 0.2.0 | `ade-board/tests/all/runs.rs::a_secret_is_asked_for_typed_and_written_nowhere` |
| `board-takeover` | 0.2.0 | `ade-ui/tests/all/board_start.rs::a_lane_is_taken_over_and_given_back` |
| `board-give` | 0.2.0 | `ade-ui/tests/all/board.rs::the_agent_gets_the_conclusion_in_the_field_and_nothing_is_sent` |

## before-and-after

Code: `ade-ui/src/before`, `ade-ui/src/cockpit/before`, `ade-board/src/looks`

| Sub-feature | Since | Test |
| - | - | - |
| `looks-told` | 0.9.0 | `ade-ui/tests/all/before.rs::the_end_of_a_turn_tells_of_changed_screens_and_a_press_accepts_one` |
| `looks-curtain` | 0.9.0 | `ade-ui/tests/all/before.rs::the_curtain_goes_with_the_pointer_and_with_the_keys` |
| `looks-right` | 0.9.0 | `ade-ui/tests/all/before.rs::a_second_enter_does_not_accept_a_screen_nobody_has_seen` |
| `looks-fix` | 0.9.0 | `ade-ui/tests/all/before.rs::mending_puts_both_pictures_into_the_message_and_sends_nothing` |

## services

Code: `ade-services`, `ade-ui/src/panel/services`, `ade-ui/src/cockpit/services.rs`, `ade-ui/src/cockpit/docker.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `serv-list` | 0.7.0 | `ade-ui/tests/all/services.rs::every_service_says_its_state_and_its_port_and_others_only_their_names` |
| `serv-start` | 0.7.0 | `ade-ui/tests/all/services_acts.rs::the_first_start_asks_and_a_changed_file_asks_again` |
| `serv-danger` | 0.7.0 | `ade-services/tests/all/dangers.rs::what_is_dangerous_in_a_file_is_found` |
| `serv-port` | 0.7.0 | `ade-ui/tests/all/services_port.rs::a_taken_port_is_said_under_the_service_and_nothing_starts` |
| `serv-others` | 0.7.0 | `ade-ui/tests/all/services_acts.rs::a_service_that_another_session_needs_is_not_stopped_at_once` |
| `serv-log` | 0.7.0 | `ade-ui/tests/all/services_log.rs::a_click_opens_the_log_and_errors_stand_alone` |
| `serv-give` | 0.7.0 | `ade-ui/tests/all/services_acts.rs::the_log_goes_into_the_field_once_without_its_keys` |

## server-logs

Code: `ade-services/src/ssh`, `ade-services/src/groups.rs`, `ade-project/src/log_sources.rs`, `ade-ui/src/project/logs.rs`, `ade-ui/src/panel/services`, `ade-ui/src/cockpit/ssh.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `logs-add` | 0.7.0 | `ade-ui/tests/all/server_logs.rs::a_list_that_cannot_be_read_is_not_written_over` |
| `logs-groups` | 0.7.0 | `ade-ui/tests/all/server_logs.rs::errors_of_a_server_stand_in_groups_and_one_goes_to_the_agent` |
| `logs-question` | 0.7.0 | `ade-ui/tests/all/server_logs.rs::a_question_in_the_terminal_is_shown_on_its_row` |
| `logs-ssh` | 0.7.0 | `ade-ui/tests/all/servers.rs::the_menu_shows_eight_servers_and_the_way_to_the_rest` |

## terminals

Code: `ade-terminal`, `ade-ui/src/terminal`, `ade-ui/src/terminals`, `ade-ui/src/panel/terminal.rs`, `ade-host/src/seats`

| Sub-feature | Since | Test |
| - | - | - |
| `term-shell` | 0.5.0 | `ade-ui/tests/all/own_terminal.rs::the_terminal_tab_holds_a_shell_and_not_the_chats_agent` |
| `term-tabs` | 0.1.0 | `ade-ui/tests/all/terminals.rs::a_session_keeps_extra_tabs_and_drops_them_with_its_project` |
| `term-agent` | 0.5.0 | `ade-ui/tests/all/own_terminal.rs::the_agents_screen_comes_when_called_and_leaves_as_it_came` |
| `term-paths` | 0.8.0 | `ade-ui/tests/all/terminal_paths.rs::a_path_in_the_terminal_is_underlined_and_opened_with_the_command_key` |
| `term-outlive` | 0.7.0 | `ade-host/tests/all/link.rs::a_broken_connection_is_made_again_and_the_screen_is_whole` |

## settings

Code: `ade-ui/src/settings.rs`, `ade-ui/src/settings`, `ade-core/src/prefs`, `ade-ui/src/prefs.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `set-chapters` | 0.13.0 | `ade-ui/tests/all/settings_islands.rs::every_chapter_is_an_island_of_its_own_with_a_way_to_it` |
| `set-search` | 0.13.0 | `ade-ui/tests/all/settings_islands.rs::the_keyboard_alone_finds_a_setting_and_goes_into_its_chapter` |
| `set-new-sessions` | 0.2.0 | `ade-ui/tests/all/keys.rs::a_new_session_starts_with_what_was_chosen_in_settings` |
| `set-claude` | 0.2.0 | `ade-ui/tests/all/keys.rs::settings_change_at_once_and_are_kept_in_their_file` |
| `set-terminal` | 0.1.0 | `ade-core/tests/all/prefs.rs::a_font_size_out_of_range_is_brought_back_into_it` |
| `set-editor` | 0.11.0 | none |
| `set-motion` | 0.2.0 | `ade-ui/tests/all/motion.rs::with_reduced_motion_a_group_folds_at_once` |
| `set-lid` | 0.13.0 | `ade-ui/tests/all/lid_closed.rs::the_switch_stands_in_settings_off_and_names_every_guard_the_host_keeps` |
| `set-report` | 0.15.0 | `ade-ui/tests/all/about.rs::the_row_of_a_problem_in_settings_opens_the_report` |
| `set-file` | 0.2.0 | `ade-ui/tests/all/keys.rs::a_settings_file_that_cannot_be_read_is_said_and_left_alone` |
| `set-escape` | 0.9.0 | `ade-ui/tests/all/first_day.rs::escape_leads_out_of_the_settings_to_where_one_was` |

## look

Code: `ade-ui/src/look`, `themes`, `ade-ui/src/desk.rs`, `ade-ui/src/session_sign.rs`, `ade-ui/src/pill.rs`, `ade-ui/src/surface.rs`, `ade-ui/src/cockpit/worn.rs`, `ade-core/src/worn.rs`, `ade-core/src/store/worn.rs`, `ade-ui/src/settings/looks.rs`, `ade-ui/src/settings/themes.rs`, `ade-ui/src/settings/fonts.rs`, `ade-ui/src/text_size.rs`, `ade-ui/src/tongue.rs`, `ade-words`

| Sub-feature | Since | Test |
| - | - | - |
| `look-theme` | 0.6.0 | `ade-ui/tests/all/looks.rs::a_new_look_reaches_what_is_open` |
| `look-day-night` | 0.6.0 | `ade-ui/tests/all/looks.rs::the_look_is_the_chosen_one_or_the_one_of_the_hour` |
| `look-own` | 0.6.2 | `ade-ui/tests/all/looks.rs::a_theme_of_ones_own_is_worn_and_stays_when_its_file_breaks` |
| `look-gallery` | 0.15.0 | `ade-ui/tests/all/looks.rs::settings_lead_to_the_themes_of_the_community` |
| `look-accent` | 0.6.2 | `ade-ui/tests/all/looks.rs::a_chosen_accent_dyes_the_look_that_is_worn` |
| `look-font` | 0.6.2 | `ade-ui/tests/all/looks.rs::a_font_that_this_mac_lacks_gives_way_to_the_system_one` |
| `look-density` | 0.6.2 | `ade-ui/tests/all/text_size.rs::the_chosen_density_is_there_after_a_restart` |
| `look-glass` | 0.12.0 | `ade-ui/tests/all/islands.rs::the_window_is_a_wash_over_the_desk_and_a_plain_field_without_glass` |
| `look-sessions` | 0.12.0 | `ade-ui/tests/all/waiting_light.rs::living_sessions_get_colours_and_dots_that_differ_and_keep_them` |
| `look-pills` | 0.12.0 | `ade-ui/tests/all/waiting_light.rs::a_session_wears_its_own_sign_wherever_it_is_listed` |
| `look-warm` | 0.12.0 | `ade-ui/tests/all/waiting_light.rs::what_waits_lies_on_one_even_warm_sheet` |
| `look-size` | 0.5.1 | `ade-ui/tests/all/text_size.rs::the_keys_make_the_text_larger_and_smaller` |
| `look-tongue` | 0.6.1 | `ade-ui/tests/all/tongue.rs::the_tongue_changes_in_an_open_window` |

## menu-bar

Code: `ade-host/src/lamp`, `ade-host/src/lamp.rs`, `ade-host/src/serve/lamp.rs`, `ade-host/src/windows/lamp.rs`, `ade-core/src/one_press.rs`, `ade-ui/src/menu_bar`, `ade-ui/src/menu_bar.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `bar-switch` | 0.15.0 | `ade-ui/tests/all/menu_bar_talks.rs::the_switch_stands_in_settings_off_and_only_a_real_window_asks_for_the_sign` |
| `bar-sign` | 0.15.0 | `ade-host/tests/all/lamp.rs::the_lamp_burns_only_by_the_word_of_a_person_and_goes_out_when_a_window_comes` |
| `bar-menu` | 0.15.0 | `ade-ui/tests/all/menu_bar.rs::several_wait_in_their_order_and_the_rest_is_counted` |
| `bar-open` | 0.15.0 | `ade-ui/tests/all/menu_bar_talks.rs::usta_opened_from_the_sign_stands_on_the_session_once_it_is_known` |
| `bar-answer` | 0.15.0 | `ade-ui/tests/all/menu_bar.rs::a_request_home_would_grant_is_read_whole_and_answered_in_one_press` |
| `bar-guard` | 0.15.0 | `ade-host/src/windows/lamp/tests.rs::the_sign_may_say_nothing_but_a_plain_answer_to_a_card_of_its_menu` |
| `bar-record` | 0.15.0 | `ade-host/src/windows/lamp/tests.rs::the_sign_may_say_nothing_but_a_plain_answer_to_a_card_of_its_menu` |

## notices-and-sounds

Code: `ade-ui/src/notify.rs`, `ade-ui/src/signal`, `ade-ui/src/sounds`, `ade-ui/src/toasts`, `ade-ui/src/toasts.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `note-system` | 0.1.0 | `ade-ui/src/notify.rs::only_a_change_worth_interrupting_for_is_announced` |
| `note-sounds` | 0.6.1 | `ade-ui/tests/all/sounds.rs::a_batch_of_news_is_one_sound_and_the_one_that_matters_most` |
| `note-silent` | 0.6.1 | `ade-ui/tests/all/sounds.rs::a_session_somebody_looks_at_makes_no_sound` |
| `note-toasts` | 0.1.0 | `ade-ui/tests/all/toasts.rs::a_passing_note_goes_away_by_itself_and_a_problem_stays` |
| `note-counter` | 0.2.0 | `ade-ui/tests/all/look.rs::the_counter_opens_a_session_that_needs_the_person` |

## connections

Code: `ade-ui/src/connections`, `ade-services/src/mcp`

| Sub-feature | Since | Test |
| - | - | - |
| `conn-check` | 0.7.0 | `ade-ui/tests/all/connections.rs::settings_ask_nobody_until_check_is_pressed` |
| `conn-add` | 0.7.0 | `ade-ui/tests/all/connections.rs::a_connection_shows_its_whole_command_before_it_runs` |
| `conn-sentry` | 0.7.0 | `ade-ui/tests/all/connections.rs::sentry_is_not_connected_without_its_project` |
| `conn-cards` | 0.15.0 | `ade-ui/tests/all/connections_cards.rs::each_card_says_its_state_where_it_comes_from_and_what_to_do` |
| `conn-tools` | 0.15.0 | `ade-ui/tests/all/connections_cards.rs::the_tools_of_a_card_are_those_its_server_lists` |
| `conn-sign` | 0.15.0 | `ade-ui/tests/all/connections_sign.rs::the_sign_follows_the_last_check_of_its_project_and_opens_it` |

## usage

Code: `ade-ui/src/settings/usage.rs`, `ade-core/src/spending.rs`, `ade-core/src/spent.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `usage-sum` | 0.6.2 | `ade-ui/tests/all/settings_usage.rs::the_page_of_spending_names_the_project_the_model_and_the_session` |
| `usage-silent` | 0.8.0 | `ade-ui/tests/all/settings_usage.rs::who_does_not_tell_its_price_is_named_once` |

## updates

Code: `ade-release`, `ade-ui/src/release`, `ade-ui/src/feather`, `ade-ui/src/news`, `ade-ui/src/settings/usta.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `up-ahead` | 0.9.0 | `ade-ui/tests/all/update/ahead.rs::a_new_version_is_here_before_a_word_is_said_of_it` |
| `up-quit` | 0.9.0 | `ade-ui/tests/all/update/quits.rs::what_is_ready_goes_in_when_usta_is_closed` |
| `up-button` | 0.6.1 | `ade-ui/tests/all/update/mod.rs::an_update_goes_from_its_offer_to_the_restart` |
| `up-asks` | 0.6.1 | `ade-ui/tests/all/update/mod.rs::a_restart_asks_before_it_stops_an_agent_that_works` |
| `up-checks` | 0.13.0 | `ade-ui/src/release/told.rs::checking_names_each_step` |
| `up-back` | 0.6.1 | `ade-release/tests/all/finish.rs::a_new_usta_that_does_not_start_gives_the_place_back` |
| `up-signed` | 0.6.1 | `ade-release/tests/all/refused.rs::what_nobody_of_usta_has_signed_is_refused` |
| `up-news` | 0.6.1 | `ade-ui/tests/all/news.rs::what_is_new_is_shown_once_after_an_update` |
| `up-news-rest` | 0.13.0 | `ade-ui/tests/all/news.rs::an_update_over_many_versions_tells_three_and_opens_the_rest` |
| `up-feathers` | 0.6.1 | `ade-ui/tests/all/news.rs::about_shows_the_wing_and_the_keys_walk_along_it` |

## open-counter

Code: `ade-ui/src/release/count.rs`, `ade-ui/src/settings/counted.rs`, `ade-core/src/counted.rs`, `scripts/usage`

| Sub-feature | Since | Test |
| - | - | - |
| `count-day` | 0.9.0 | `ade-ui/tests/all/count.rs::a_day_of_use_is_one_visit_however_long_it_lasts` |
| `count-told` | 0.9.0 | `ade-ui/tests/all/count.rs::a_home_with_sessions_still_says_the_counter_once` |
| `count-version` | 0.13.0 | `ade-ui/tests/all/count.rs::a_version_is_asked_once_after_the_day_marks` |
| `count-off` | 0.9.0 | `ade-ui/tests/all/count.rs::switched_off_is_not_one_request` |
| `count-numbers` | 0.9.0 | `ade-ui/tests/all/count.rs::settings_lead_to_the_open_numbers` |

## only-on-this-mac

Code: `ade-ui/src/week`, `ade-ui/src/settings/here.rs`, `ade-core/src/week.rs`, `ade-core/src/store/week.rs`, `ade-core/src/night.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `here-opened` | 0.15.0 | `ade-ui/tests/all/week.rs::an_opening_is_counted_once_and_staying_open_adds_nothing` |
| `here-named` | 0.15.0 | `ade-ui/tests/all/week_kept.rs::the_chapter_names_every_part_that_is_counted_before_anything_is_counted` |
| `here-weeks` | 0.15.0 | `ade-ui/tests/all/week.rs::the_page_shows_the_weeks_and_copies_them_as_plain_text` |
| `here-off` | 0.15.0 | `ade-ui/tests/all/week.rs::the_switch_stops_the_counting_and_a_second_press_forgets` |
| `here-asks` | 0.15.0 | `ade-ui/tests/all/week_asks.rs::the_question_waits_out_the_first_week_and_then_stands_on_home` |
| `here-held` | 0.15.0 | `ade-ui/tests/all/week_asks.rs::a_card_stays_while_its_field_holds_the_keyboard_and_leaves_with_it` |
| `here-later` | 0.15.0 | `ade-ui/tests/all/week_asks.rs::not_now_asks_again_a_week_later` |
| `here-answers` | 0.15.0 | `ade-ui/tests/all/week_asks.rs::an_answer_is_kept_with_its_date_listed_in_settings_and_copied` |
| `here-forgets` | 0.15.0 | `ade-ui/tests/all/week_kept.rs::all_answers_are_forgotten_only_after_the_person_said_so` |
| `here-nowhere` | 0.15.0 | `ade-core/tests/all/week_readers.rs::nothing_reads_what_stays_on_this_mac_but_the_chapter_and_the_card` |

## about-and-report

Code: `ade-ui/src/about`, `ade-ui/src/settings/usta.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `about-versions` | 0.3.0 | `ade-ui/tests/all/about.rs::the_details_name_versions_and_states_and_nothing_of_the_person` |
| `report-write` | 0.7.0 | `ade-ui/tests/all/report.rs::nothing_leaves_before_the_button_and_the_form_gets_what_was_seen` |
| `report-too-long` | 0.13.0 | `ade-ui/tests/all/report.rs::a_text_too_long_for_the_form_is_copied` |
| `report-leave-out` | 0.7.0 | `ade-ui/tests/all/report.rs::a_line_that_was_taken_out_does_not_go` |

## history-and-log

Code: `ade-core/src/store`, `ade-core/src/journal`, `ade-ui/src/storage`, `ade-ui/src/history.rs`, `ade-ui/src/settings/history.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `hist-kept` | 0.1.0 | `ade-ui/tests/all/storage.rs::projects_and_sessions_come_back_after_a_restart` |
| `hist-damaged` | 0.2.0 | `ade-ui/tests/all/history.rs::a_damaged_history_is_kept_and_a_new_one_begins_on_a_press` |
| `hist-newer` | 0.5.1 | `ade-ui/tests/all/history.rs::a_newer_history_offers_the_copy_and_goes_back_to_it` |
| `hist-weight` | 0.5.1 | `ade-ui/tests/all/pages.rs::settings_say_what_the_history_weighs` |
| `hist-log` | 0.5.1 | `ade-ui/tests/all/journal.rs::settings_lead_to_the_log_when_there_is_one` |

## local-model

Code: `ade-small`, `ade-ui/src/local_model.rs`, `ade-ui/src/settings/small.rs`, `ade-ui/src/cockpit/small.rs`

| Sub-feature | Since | Test |
| - | - | - |
| `small-off` | 0.7.0 | `ade-ui/tests/all/small.rs::a_model_that_nobody_asked_for_is_never_called` |
| `small-title` | 0.7.0 | `ade-ui/tests/all/small.rs::a_better_title_comes_and_gives_way_to_claude_and_to_the_person` |
| `small-commit` | 0.7.0 | `ade-small/tests/all/answers.rs::a_commit_has_one_line_and_at_most_five_below` |
| `small-here` | 0.7.0 | `ade-small/tests/all/door.rs::only_this_mac_is_ever_called` |
