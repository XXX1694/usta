# super/glass-strip

The fifth step of the look «Острова»: navigation without the sidebar. The list of sessions stops being a column. A strip of capsules stands at the top of the window, the projects come on call, the commits and the files are tabs of the right island. The command island (the fourth step) is not in `beta` yet and nothing here depends on it.

## Changelog

- **The sidebar is gone.** The window is a strip of capsules, 52 high, and two islands under it: the middle and the side panel. The strip begins after the traffic lights and moves the window. No word stands on the bare glass. `islands::two_islands_lie_under_the_strip_eight_from_the_window_and_eight_apart`, `look::one_strip_stands_at_the_top_and_the_heads_of_the_islands_share_a_line_under_it`, `look::an_empty_part_of_the_strip_moves_the_window`
- **Home, the search and a new session are doors of the strip:** the eagle at the left opens Home, the glass at the right opens the palette, `+` after the pills opens a new session. `cmd-shift-h`, `cmd-k` and `cmd-n` are as they were. `strip::the_doors_of_the_strip_lead_home_to_the_search_and_to_a_new_session`
- Every door of the strip is a stop of `Tab` with a ring, and Enter presses it. `strip::the_doors_of_the_strip_are_reached_and_pressed_from_the_keyboard`
- **Every living session is a pill in the strip,** in the order the list had: a pinned one first, then who needs the person, then who works. A pill is the sign of its session and a short name; a session that waits has an amber dot after its name. `strip_pills::every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first`, `strip_pills::a_pill_says_its_session_by_a_sign_a_name_and_a_dot_when_it_waits`
- A click on a pill opens its session, `alt` and a click open it beside the open one. `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside`
- A right click or `shift-f10` on a pill opens the menu of its session, the same one a row had. `strip_pills::a_right_click_on_a_pill_opens_the_menu_of_its_session`
- A pill carried onto the chat opens its session beside. `strip_pills::a_pill_carried_onto_the_chat_opens_its_session_beside`, `two_sessions_hands::a_row_carried_to_the_right_half_of_the_chat_opens_there`
- The pills are one stop of `Tab`; left, right, Home and End walk them, Enter opens. `strip_pills::the_pills_are_one_stop_of_the_keyboard_and_left_and_right_walk_them`
- The pointer on a pill is told what its session does now, also while the tooltip stays open. `row_tooltip::the_tooltip_of_a_pill_says_what_its_session_says_now`
- A plate lies under the pill of the open session and glides to the next one; under Reduce motion it is simply there. `strip_pills::a_plate_lies_under_the_open_pill_and_glides_to_the_next`, `strip_order::the_plate_of_the_open_session_glides_to_the_next`
- Nothing changes its place under the pointer or while `cmd` is held, as in the list before. `strip_order::nothing_changes_its_place_under_the_pointer`, `strip_order::the_numbers_mean_the_same_as_long_as_command_is_held`
- `ctrl-tab`, `cmd-shift-]`, `cmd-shift-[` and `cmd-1` to `cmd-9` go through the pills in their order. `keys::keys_step_through_the_sessions_in_the_order_of_the_strip`
- **Names of the pills.** The open pill is named first, always while its name has room. The others get their names whole while they fit; where they do not, a short name takes what it needs and the long ones share the rest, none wider than 132; where even 44 a name is not there, the first pills are named one by one and the rest are signs. `strip_names::the_open_pill_keeps_its_name_and_a_short_name_leaves_its_room_to_a_long_one`, `strip_pills::pills_that_have_no_room_lose_their_names_and_then_fold_into_more`, and three tests of `strip::lay`
- **Pills that have no room** fold into `+N`: a menu of all the rest, each with the sign of its session, its name and the mark of its state, scrolled where it is long. `+N` has an amber dot and says `N more, M need you` when somebody inside waits. The open one stays in sight with its name. `strip_names::the_menu_of_the_rest_lists_them_all_with_their_signs_and_says_who_waits`
- A session whose checks fell has a red cross after its name, not the amber dot of a question. `strip_names::a_session_whose_checks_fell_has_a_cross_and_not_the_dot_of_a_question`
- **`N need you` is a capsule at the right of the strip,** with its keys from 1184 wide, a number under it. A click or `cmd-shift-a` goes to the next one. It is there with the bar and without it, on Home too. `strip::who_needs_the_person_is_counted_in_the_strip_and_one_click_goes_there`, `bar::a_hidden_bar_leaves_the_gear_to_the_projects_and_the_counter_to_the_strip`
- The limits of the plan are a capsule of the strip from 1000 wide; a click opens Usage. `strip::the_strip_gives_way_by_the_width_of_the_window`
- The last door of the strip turns the panel of a session and the overview of Home, as `cmd-j` does. `strip::the_panel_door_turns_the_panel_of_a_session_and_the_overview_of_home`
- **`Projects` in the strip, or `cmd-b`, opens the list of projects over the window,** 300 wide: every project with all its living sessions, `N earlier`, `Archived`, `Show more`, the quiet projects, the menu of a project and `+`. The rows are the rows the sidebar had. The keyboard goes into the list and comes back to where it was. Escape, the same key, a click beside it and a turn of the page close it; a click that closes it does not press what lies beneath. `Tab` stays inside the list while it is open. A row carried out of the list closes it and lands on the chat as a pill does. `projects_overlay::tab_stays_in_the_open_list_and_escape_closes_it_from_anywhere_in_it`, `projects_overlay::a_row_carried_out_of_the_list_closes_it_and_lands_on_the_chat` `projects_keys::cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back`, `projects_keys::arrows_walk_the_sessions_and_enter_opens_one`, `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away`, `fold::a_narrow_window_keeps_the_panel_and_the_projects_come_over_it`
- In the list of projects a session stands under its project, a pinned one too; who needs the person and who works are told by the pills and by Home. `window::the_strip_lists_the_sessions_a_project_folds_its_own_and_a_pin_goes_first`
- **`Commits` and `Files` are tabs of the right island,** beside Changes, Preview and Terminal, under a head with the name of the project. They stand beside a session, beside Home and beside the page of a project; beside Home and a page the island offers these two tabs alone, also after a session was open (`commits_open::beside_home_the_island_offers_only_what_needs_no_session`). `View` > `Commits` brings the island on that tab with the keyboard in the tree, and puts it away when the tree is in it; `Files` and `New file` of the palette bring the island on `Files`. At the foot of the list of projects `Commits` and `Files` do the same. `commits::the_history_of_the_open_project_stands_in_the_right_island`, `commits_floor::the_command_puts_the_tree_away_and_brings_it_with_the_keyboard`, `files_tree::the_commands_bring_the_files_beside_from_any_tab`, `projects_keys::the_foot_of_the_projects_opens_the_commits_and_the_files_beside`
- A commit is read in the middle and its tree stays beside it. `commits::a_click_opens_a_commit_beside_the_tree_and_escape_leaves_it`
- Settings stand at the foot of the list of projects, `cmd-,` is as it was. `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away`
- The feather of a newer Usta is a door of its own beside the eagle when the bar is hidden: it is named as the cell of the bar is, and a click takes the update as that cell does. With the bar it is in the bar, once. `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update`
- **The status bar does not say again what the strip says:** who needs the person is counted in the strip alone, and the limits stand in the strip; the bar says the limits where the strip has no room for them (under 1000 wide) and when one is nearly spent, with the time it resets. `bar::the_bar_says_where_i_am_and_how_the_machine_is`, `troubles_kept::a_limit_near_its_end_says_when_it_resets`, `settings_usage::the_limit_in_the_strip_leads_to_where_it_went`
- **Updates the window missed** are a cell of the status bar, and the bar comes for it even where it is switched off. `window_feed::a_window_that_falls_behind_says_how_much_it_missed`
- How many tasks the queue holds is a line of the overview of Home; the line in the sidebar is gone. `queue::the_tasks_of_the_queue_stand_on_home_in_their_order`
- The hint about the next session that needs the person is a line at the foot of Home, out of the scroll of the lanes; in a session the capsule of the strip carries the keys itself. `tips::one_hint_at_a_time_and_each_only_once`
- In a session a toast says in words what a pill cannot say (what a session waits for); on Home the island says it and no toast comes. `session_toasts::what_a_pill_cannot_say_is_said_over_the_chat_and_home_says_it_itself`
- **The least window is 880 by 684;** it was 880 by 640. The strip takes 44 from the height of the islands, and the least window grew by them. `first_chat::`, `window_asks::` and `editor_merge_layout::` hold at 880 by 684 what they held at 880 by 640; `theme::tests::the_least_window_is_eight_eighty_by_six_eighty_four` held the token on the strip; B-47 replaces it with `theme::least_window` at 678.
- The middle has the 264 the sidebar took: Home at 1440 is laid out as drawn, lanes of 372, 324 and 304 beside an overview of 400, and a chat keeps its panel beside it down to the least window. `home_islands::beside_the_right_island_the_same_rule_holds_for_the_room_that_is_left`, `frame::the_panel_stays_beside_the_chat_down_to_the_least_window`
- `View` > `Projects` and `Projects` in the palette, where `Sidebar` stood; in the palette the words `sidebar` and `list` still find it. `own_keys_list::the_list_is_searched_by_name_and_by_keys`
- **Gone with the sidebar,** each with what takes its place: the button that hid it (nothing to hide); its width and its edge to drag (the list of projects is 300); the floor of commits and files with its fold, its border to drag and its memory by project (the tab of the right island is remembered as every tab is); the tree that opened by itself in a project that showed its files (the person names the tab). `no test:` nothing is left to hold.
- **Home, owed from the third step.** In the morning the capsule `Needs you` counts what lies under it: a step of the ladder that fell lies above the lanes and is counted by the sentence, not by the capsule. `home::tests::night::in_the_morning_the_capsule_counts_what_lies_under_it`
- When only a session that fell ended while nobody looked, the absence still has its capsule, with how long it was and `Mark all seen`. `home::tests::away::when_only_what_fell_ended_meanwhile_the_absence_still_has_its_capsule`
- Where the lanes are not three abreast, what happened meanwhile stands above them, as the ladder of the morning does. `home::tests::away::a_narrow_window_tells_the_absence_above_its_lanes`
- A task of the queue says its project and why it waits under its name, on two lines where one is not enough, so the number of copies and the advice are read without the pointer. The name has the whole first line. `queue_told::a_long_reason_has_two_lines_under_the_name_and_reads_whole`
- Past eight branches the overview says how many more; the request of a waiting island is told whole under the pointer. Both were built in the third step and are held now. `home_overview::past_eight_branches_the_overview_says_how_many_more`, `home_overview::the_request_of_a_waiting_island_is_told_whole_under_the_pointer`
- For pictures: `USTA_CROWD=<n>` puts n more sessions into a scene of the driver. `no test:` a knob of the driver, seen in `twelve-sessions` of the proof.

## Progress

### How it is built

- **The strip** is `strip/`: `mod.rs` the view (cached, as tall as `size::HEAD`), `doors.rs` its capsules and doors, `pills.rs` the pills, `lay.rs` the arithmetic of the room (pure, three tests of its own). Sizes are `tokens/strip.rs`. A door is `surface::chrome_row` in a `surface::capsule`; each has a focus handle of its own, so `Tab` walks them in the order they are read.
- **The room of the pills is measured, not guessed.** An empty canvas over the middle of the strip tells its width after the frame; `Lay::of` gives every pill the same room for its name (`Names`, the engine of short names, cuts them), or none, or folds the last ones. The chosen pill is never folded.
- **The plate** is `motion::Plate<P>`, taken out of `sidebar/moves.rs`, which uses it too: one engine for the plate of a list and of the pills.
- **The frame** (`cockpit/frame.rs`) has two parts, the panel and the second chat; `Lead::Sidebar`, the sidebar's width and its part of `fit()` are gone. `projects_open` is a state of the frame that is not kept over a restart.
- **The list of projects** is the module `sidebar/` without its head, its navigation rows, its tip and its floor: `Sidebar::lines` lists by project (`cockpit::groups::by_project`), `foot.rs` holds Commits, Files and Settings. `shell/projects.rs` lays it as `Material::Overlay` over a scrim that swallows the click, hands the keyboard to it and back, and closes it when the page turns. The module keeps its name: its rows, its rooms and its keys are the sidebar's own.
- **Commits and Files** are `PanelTab::Commits` and `PanelTab::Files`. `panel/trees.rs` owns the two trees (`Trees`), which the shell hands to the panel, to the panel in its own window, to the bar and to the strip. Without a session the panel is these two tabs alone (`Panel::alone_with_the_project`), and `Cockpit::has_the_project_beside` asks the frame for it.
- **The heads.** The islands begin right under the strip (`Around.top` is 0). Board, Variants and Code keep the head of a page inside the island; Settings and the page of a project keep a running head over their text.
- **Missed updates** are `bar::What::Missed`; `Facts::must_be_told` brings the bar.
- **The lifted absence.** `Item::tells_the_absence` picks the section `Away` out of the lanes where they are fewer than three, and Home draws it above them in rooms of its own (`ids::HOME_AWAY_ROOMS`).
- **The reason of a task** is measured with `Script::words` in the room of its lane, as the request of a waiting island is; `home::BESIDE_A_TASK` is what a line of the queue takes beside its words.
- **Removed as unreachable:** the wide forms of a task, a schedule and an ended task (`Leaf::Annotated` in `home/queue/`), with four tokens and one id nothing drew.

### The sidebar: every act and where it is now

| Act in the sidebar | Where now | Held by |
| - | - | - |
| Home row | the eagle of the strip, `cmd-shift-h` | `strip::the_doors_of_the_strip_lead_home_to_the_search_and_to_a_new_session` |
| Search row | the glass of the strip, `cmd-k` | the same |
| New session row | `+` after the pills, `cmd-n` | the same |
| `N need you` in the head | the capsule of the strip, `cmd-shift-a` | `strip::who_needs_the_person_is_counted_in_the_strip_and_one_click_goes_there` |
| Hide and show the sidebar, `cmd-b` | `cmd-b` and `Projects` open and close the list of projects | `projects_keys::cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back` |
| Groups Pinned, Needs you, Working | the pills in that order; the lanes of Home | `strip_pills::every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first` |
| A row: sign, name, what now, steps | the pill (sign, name, dot) with the rest in its tooltip; the island of Home; the row of the list of projects | `strip_pills::a_pill_says_its_session_by_a_sign_a_name_and_a_dot_when_it_waits`, `row_tooltip::the_tooltip_of_a_pill_says_what_its_session_says_now`, `look::a_row_of_the_projects_takes_two_lines_and_a_pill_one` |
| Click a row | click a pill; click a row of the list | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside`, `projects_keys::a_click_on_a_pill_or_on_a_row_leaves_the_keyboard_where_it_was` |
| `alt` and a click: open beside | the same on a pill and on a row of the list; `Open beside` in the menu of an island | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside` |
| Carry a row onto the chat | carry a pill | `strip_pills::a_pill_carried_onto_the_chat_opens_its_session_beside`, `two_sessions_hands::a_row_carried_to_the_right_half_of_the_chat_opens_there` |
| The menu of a session: right click, dots, menu key | right click and `shift-f10` on a pill; right click, dots and menu key on a row of the list and on an island | `strip_pills::a_right_click_on_a_pill_opens_the_menu_of_its_session`, `projects_keys::the_menu_of_a_session_opens_from_the_keyboard`, `sessions_manage::the_more_button_opens_the_menu_without_opening_the_row` |
| Rename, pin, archive, delete, end, resume | the same menu | `sessions_manage::` (seven tests), `projects::an_ended_session_is_read_from_home_and_resumed_only_by_its_button` |
| `ctrl-tab`, `cmd-shift-]`, `cmd-1` to `cmd-9` | unchanged, over the pills | `keys::keys_step_through_the_sessions_in_the_order_of_the_strip` |
| The plate that glides | under the pills | `strip_pills::a_plate_lies_under_the_open_pill_and_glides_to_the_next` |
| Rows that travel | not built: a pill is at its new place at once | `strip_order::a_session_that_asks_goes_up_at_once_when_no_hand_is_near` |
| Order held under the pointer and with `cmd` | the same for the pills | `strip_order::nothing_changes_its_place_under_the_pointer`, `strip_order::a_pointer_left_over_the_list_holds_it_for_five_seconds_only`, `strip_order::the_numbers_mean_the_same_as_long_as_command_is_held` |
| One stop of `Tab`, arrows, Enter | pills: left and right; the list of projects: up, down, left, right, Enter | `strip_pills::the_pills_are_one_stop_of_the_keyboard_and_left_and_right_walk_them`, `projects_keys::the_list_is_one_stop_however_long_it_is` |
| A project row, its menu, `+`, fold a project | the list of projects | `look::a_quiet_project_opens_its_page_from_the_projects`, `projects::projects_are_registered_once_reordered_and_removed_with_their_sessions`, `projects_keys::right_opens_a_project_with_a_session_further` |
| `N earlier`, `Archived`, `Show more` | the list of projects | `sessions_manage::earlier_sessions_unfold_from_the_store_a_page_at_a_time`, `sessions_manage::an_archived_session_waits_on_its_own_line_and_comes_back`, `projects_keys::earlier_sessions_unfold_and_open_from_the_keyboard` |
| Quiet projects | the list of projects | `projects_quiet::projects_without_sessions_are_one_line_beside_somebody`, `projects_quiet::the_keyboard_unfolds_the_quiet_projects_and_folds_them` |
| The floor Commits | the tab `Commits` of the right island | `commits::the_history_of_the_open_project_stands_in_the_right_island`, `commits_floor::the_command_puts_the_tree_away_and_brings_it_with_the_keyboard` |
| The floor Files, `Files`, `New file` | the tab `Files` | `files_tree::the_commands_bring_the_files_beside_from_any_tab` |
| Fold the floor, drag its border | gone: a tab has the whole island | `commits_floor::the_tree_has_the_whole_island_under_its_head` |
| The queue line | a line of the overview of Home | `queue::the_tasks_of_the_queue_stand_on_home_in_their_order` |
| Missed updates at the foot | a cell of the status bar | `window_feed::a_window_that_falls_behind_says_how_much_it_missed` |
| Settings at the foot | the foot of the list of projects, `cmd-,` | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` |
| The update sign beside Settings | a door beside the eagle of the strip, which takes the update | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| The tip line | a line at the foot of Home | `tips::one_hint_at_a_time_and_each_only_once` |
| The limits at the foot | the capsule of the strip, the overview; the bar where the strip has no room or a limit is nearly spent | `strip::the_strip_gives_way_by_the_width_of_the_window` |
| Drag the edge of the sidebar | gone with the column | nothing is left to hold |

### Where the spec was wrong or was not followed

- **The least window is not 880 by 640 any more.** The strip stands above the islands and costs 44 of height. At 640 the first conflict of a merge and the first message of a chat did not fit. The least window is 880 by 684. The other way, lower heads inside the islands, belongs to the step of motion and polish.
- **An island of Home is not carried.** The spec says "drag a pill or an island". On Home no chat is in sight to carry onto; the menu of an island has `Open beside`.
- **Rows do not travel in the strip.** A pill that changes its place is there at once; the plate glides. Travel is the sixth step.
- **The sign of a pill does not run** while its session works; the strip draws no frames at rest and a working agent does not wake it (`strip::the_strip_at_rest_asks_for_no_frames_and_a_working_agent_does_not_wake_it`). The sixth step decides.
- **The tip line is at the foot of Home, not under the command island:** the command island is not in `beta`. Who merges second moves the line under the island; `home::tip_line` is one function.
- **The search and the new session have no rows any more** that the fourth step could replace: its doors on Home (`home-command`, `home-command-send`) come beside the glass and the `+` of the strip. Its tests that press `sidebar-search` and `sidebar-new-session` press `strip-search` and `strip-new-session` here; `Sidebar.finder` of its note is `Strip::stop(Door::Search)`.
- **The popover has its rows "as they are", but lists by project only.** The groups Needs you and Working of the sidebar would say twice what the pills and Home say.

### Decisions taken alone, and what each costs

- **Names come as room comes** (decided by the lead after the review): the open pill first, then whole names, then shared room, then the first pills alone. The rule that all pills are named or none is gone, and so is the rule that under 1184 the pills are signs.
- **`N need you` is always there when somebody waits,** on Home and with the bar too. Cost: on Home it says what the sentence says.
- **Without a session the right island is only the commits and the files.** `cmd-j` on Home still turns the overview while the island is away; with the island in sight it puts the island away.
- **The commit reader always takes the middle.** Before, in a wide window, it stood beside the chat. Now the tree stays in the right island and the commit is read in place of the chat until Escape.
- **The feather sits on the eagle only without the bar.** One sign at a time.
- **The list of projects swallows the click that closes it.** A click beside it does nothing else.
- **A toast in a session.** Before, the row of the sidebar said what a session waits for and no toast came while the list was in sight. A pill has no room for it.
- **The project leads the reason of a task of the queue** (`harbor_app · next, when a place is free`) and the name has its line alone. Cost: a line of the queue is one text line taller where the two do not fit into one.
- **The page head band is gone for Settings and the page of a project,** which keep a running head; the heads of Board, Variants and Code stand inside the island.
- **`Since` of the new rows is `0.13.0`,** as the third step assumed.

### Tests seen red

Each by taking the thing away in the source and running the test, then putting it back.

| Taken away | Red |
| - | - |
| the door of Home does nothing | `strip::the_doors_of_the_strip_lead_home_to_the_search_and_to_a_new_session` (Session, not Home) |
| the count of the capsule is one at most | `strip::who_needs_the_person_is_counted_in_the_strip_and_one_click_goes_there` (`1 needs you`) |
| the limits stay under 1000 | `strip::the_strip_gives_way_by_the_width_of_the_window` |
| the panel door does nothing | `strip::the_panel_door_turns_the_panel_of_a_session_and_the_overview_of_home` |
| `Projects` has no focus handle | `strip::the_doors_of_the_strip_are_reached_and_pressed_from_the_keyboard` |
| no dot on a waiting pill | `strip_pills::a_pill_says_its_session_by_a_sign_a_name_and_a_dot_when_it_waits` |
| an empty menu on a pill | `strip_pills::a_right_click_on_a_pill_opens_the_menu_of_its_session` |
| a pill is not carried | `strip_pills::a_pill_carried_onto_the_chat_opens_its_session_beside` |
| left and right walk nothing | `strip_pills::the_pills_are_one_stop_of_the_keyboard_and_left_and_right_walk_them` |
| pills never fold | `strip_pills::pills_that_have_no_room_lose_their_names_and_then_fold_into_more` (1477 wide in 564) |
| the pills in the other order | `strip_pills::every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first`, `window::the_strip_lists_the_sessions_a_project_folds_its_own_and_a_pin_goes_first` |
| `alt` opens as a click does | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside` |
| the plate never glides | `strip_pills::a_plate_lies_under_the_open_pill_and_glides_to_the_next`, `strip_order::the_plate_of_the_open_session_glides_to_the_next` |
| the pointer does not hold the order | `strip_order::nothing_changes_its_place_under_the_pointer` |
| the feather also with the bar | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| after the review: the scrim does not occlude | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` (the button beneath is pressed) |
| after the review: every tab beside Home | `commits_open::beside_home_the_island_offers_only_what_needs_no_session` |
| after the review: a carried row leaves the list open | `projects_overlay::a_row_carried_out_of_the_list_closes_it_and_lands_on_the_chat` |
| after the review: Tab is not kept | `projects_overlay::tab_stays_in_the_open_list_and_escape_closes_it_from_anywhere_in_it` |
| after the review: the menu of the rest shows 24 | `strip_names::the_menu_of_the_rest_lists_them_all_with_their_signs_and_says_who_waits` (24 of 33) |
| after the review: the feather does nothing | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| after the review: the open pill is not named first | `strip_names::the_open_pill_keeps_its_name_and_a_short_name_leaves_its_room_to_a_long_one` |
| after the review: a fallen session has the dot | `strip_names::a_session_whose_checks_fell_has_a_cross_and_not_the_dot_of_a_question` |
| no tooltip on a pill | `row_tooltip::the_tooltip_of_a_pill_says_what_its_session_says_now` |
| `cmd-b` opens nothing | `projects_keys::arrows_walk_the_sessions_and_enter_opens_one` |
| the keyboard is not given back | `projects_keys::cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back` |
| no row with the name of the project over a tree | `commits::the_history_of_the_open_project_stands_in_the_right_island` |
| `View` > `Commits` brings nothing | `commits_floor::the_command_puts_the_tree_away_and_brings_it_with_the_keyboard` |
| `Files` brings nothing | `files_tree::the_commands_bring_the_files_beside_from_any_tab` |
| no line of the queue in the overview | `queue::the_tasks_of_the_queue_stand_on_home_in_their_order` |
| the bar counts no missed updates | `window_feed::a_window_that_falls_behind_says_how_much_it_missed` |
| Settings at the foot do nothing | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` |
| Commits at the foot does nothing | `projects_keys::the_foot_of_the_projects_opens_the_commits_and_the_files_beside` |
| no tip line on Home | `tips::one_hint_at_a_time_and_each_only_once` |
| no toast in a session | `session_toasts::what_a_pill_cannot_say_is_said_over_the_chat_and_home_says_it_itself` |
| a hundred branches at once | `home_overview::past_eight_branches_the_overview_says_how_many_more` |
| an empty tooltip on a waiting island | `home_overview::the_request_of_a_waiting_island_is_told_whole_under_the_pointer` |
| before the repair: the capsule counted the ladder | `home::tests::night::in_the_morning_the_capsule_counts_what_lies_under_it` (`2`, not `1`) |
| before the repair: no capsule of the absence | `home::tests::away::when_only_what_fell_ended_meanwhile_the_absence_still_has_its_capsule` |
| before the repair: the absence under the lanes at 880 | `home::tests::away::a_narrow_window_tells_the_absence_above_its_lanes` |
| the reason of a task on one line | `queue_told::a_long_reason_has_two_lines_under_the_name_and_reads_whole` (18, not 36) |

### Owed

- **Done on this branch after the review:** five dead `Layout` fields gone; Linux lights room 12px; `tests/all/bar/` split under 400; `Pinned` in the pill tooltip; Commits/Files `panel_tab` kept across restart; queue count and missed updates bring a hidden bar; commit-reader diff clipped to the pane radius; queue reason uses `text_ellipsis`; `+N` menu shares the failed ✕ with the pill; tests for keys/amber of `N need you` from 1184, `aria_selected`/`aria_expanded`, pill keyboard stop, waiting mark for full ink, morning strip count matching the capsule, missed-while-off, queue-while-off, panel-tab memory.

- **Done agent-doable owed tests:** first start keeps the strip alone over the sheet (`first_run::the_first_start_keeps_the_strip_alone_over_the_sheet`); alt-click on a projects row closes the list (`projects_overlay::an_alt_click_on_a_row_closes_the_list_and_opens_beside`); beside pill wears the plate (`strip_pills::a_pill_of_a_session_beside_wears_the_plate_of_glass`); open pill with a variants group (`variants::the_open_pill_of_a_variants_group_stays_chosen`); hover on a pill lights its branch (`commits::a_hover_on_a_pill_highlights_the_branch_of_its_folder`); least window token was 880×684 on this branch; B-47 holds 678 (`theme::least_window`); `strip::the_strip_at_rest…` asserts the frame count; right-click on the projects scrim closes it; status-bar mutation proofs in `bar/told/tests/hidden.rs` plus forced-bar cells without branch/version. Feature map `sources.md` points at `bar/keys.rs`, `bar/told.rs`, `bar/fit.rs`.

- **First start strip doors:** mock wants eagle, search and settings; backlog asks the owner whether `Projects` belongs there. Skipped until the owner picks the doors.

- **Morning counts:** strip and capsule both say `1` for `a_night` (held by `in_the_morning_the_capsule_counts_what_lies_under_it`); the sentence still says `Two need you` on purpose (failed night step). If a live morning still shows `2 need you` in the strip against `Needs you 1`, that needs the owner with a repro — code paths agree on one session count.

- **With B-45 when it lands:** take both in `home/mod.rs`, `docs/VISION.md`, `command-palette.md`; `palette_comes` still names `SIDEBAR_NEW_SESSION` here; move the tip under the command island.

- **B-47:** lower heads inside the islands (~46 in the mock) to give back the 44 of height; least window can shrink again after that.

- `far_leaving::who_has_finished_is_only_let_go_when_everything_is_stopped` fell once under load for the reviewer; waits for a real process and file. Run alone here, never red. Not changed.

- PR text to the truth of what landed; second review of the fixes.

- The panel in a window of its own shows Commits and Files too, but the window is not glass yet.

## Design

- **The window.** One strip, `size::HEAD` 52 high, begins at `column_head::lights_room()` after the traffic lights (`layout::TRAFFIC_LIGHTS` 19). Under it two islands, `island::EDGE` from the window and `island::gap(width)` apart; `Around.top` is 0. `column_head.rs` is the row and the drag region of the strip and of the heads inside an island; the sidebar toggle and the counter left it.
- **The strip** (`strip/`, `tokens/strip.rs`). Capsules are `surface::capsule` of `size::ROW` 32 with doors of `strip::PILL` 26 inside, `strip::INSIDE` 3 from the capsule and `strip::BETWEEN` 2 apart. From the left: `[Home | Projects]`, `[pills | +]`, room, `[N need you]`, `[limits]`, `[search | panel]`. Words from `strip::WORDED_FROM` 1184, limits from `strip::LIMITS_FROM` 1000. A name of a pill is at most `strip::NAME_MOST` 132 and at least `strip::NAME_LEAST` 44; `+N` is `strip::MORE` 48 wide and lists `strip::MORE_AT_ONCE` 24.
- **A pill.** The sign of its session, the short name in `ink.control`, medium and full ink for the open one; an amber dot after the name when it waits, never a ring, and a red cross when its checks fell; the plate of `Plates::of_chrome` under the open one. State is said by the dot and by the spoken name, not by colour alone.
- **The list of projects.** `Material::Overlay`, `strip::POPOVER` 300 wide, under the strip at `island::EDGE` from the left, as tall as its rows and no taller than the window leaves. Opaque with the neutral shadow, as all that covers islands. A scrim without a tint under it.
- **Tabs of the right island:** Changes, Preview, Terminal, Team where it is, Commits, Files. Commits and Files have a head with the name of the project (`ids::PANEL_PROJECT`), the distance to the server beside it, and `+` on Files.
- **The keyboard.** `Tab` goes: Home, the feather where it is, Projects, the pills (one stop), `+`, `N need you`, the limits, the search, the panel; then the page; then the panel. `cmd-b` is Projects. The list of projects is one stop with the arrows of the sidebar's list.
- **The least window** is 880 by 684 (`layout::WINDOW_MIN_HEIGHT`).
- **Gone:** `SIDEBAR_WIDTH` and its range, `TRAFFIC_LIGHTS_ON_A_PAGE`, the tokens of the commits floor (`commits::LEAST`, `BESIDE`, `GRIP` and the like), `home::WHY`, `home::OF_A_PROJECT`, `home::SPENT`, `home::LINES`.
- **Words.** No new key. Changed in three tongues: `menu.sidebar` says `Projects` / `Проекты` / `Жобалар`; `commands.sidebar_also` lists what finds it (`көрсету жасыру тізім бүйірлік панель сессиялар бұрынғы мұрағат`). Gone: `commands.sidebar`, `window.hide_sidebar`, `window.show_sidebar`.
