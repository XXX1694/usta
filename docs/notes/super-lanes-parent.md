# A line in the crowd ends at its own commit

## Progress
- Up to 48 lanes a line has a lane of its own. All lines over that had lane 48 together, so a line that ended there ended every other one that passed: in the history of Usta itself (51 lines at once) the merge `54806a32` led to `22af2ed5` instead of `99c81252`. Now each line of the crowd has a number of its own above 48 for its ends. Between them the crowd is still told by one line in lane 48, so a row never costs more than 49 passing lines however many branches there are.
- The window looks as it did: the sidebar is 360 px at most, there it draws everything from about the seventeenth lane on as one thick line, and `History::width()` stays 49 at most. What was wrong was the answer of `ade-git`.
- Held by `a_line_without_a_lane_of_its_own_ends_at_its_own_commit` and by twelve random histories of 400 commits and up to 90 branches, compared with git (`histories_with_more_lines_than_lanes_are_what_git_tells`). The first 400 commits of a long wide history are held too (`the_first_part_of_a_wide_history_ends_its_lines_where_git_does`).
- As fast as before, both ways in one run on Linux, the middle of 21 (debug build): 189 and 183 ms for 50,000 commits in 14 lanes, 329 and 327 ms for 20,000 commits of 90 branches, 299 and 301 ms for 20,000 commits of 3,000 branches.
