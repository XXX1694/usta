## Progress

- 2026-12-25. **A scene is ready when the window shows it.** `board_scenes::the_report_of_the_scene…` fell once at load 150: "Earlier runs" was missing. The scene asked the runner whether the run was over, and the runner knew it a moment before the board had drawn it. In that moment the headline is right already and the page still belongs to a run that goes on. `is_ready` and `is_settled` wait until the desk of the window says the same as the runner. Only tests, pictures and films of scenes ask this, no person sees it.
