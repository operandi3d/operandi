## What's new

- **Watch**, beside **Start Lesson** in **Help > Tips > Lessons**, plays a whole
  lesson once like a short film, with pause and three speeds.

## Build log

- UIC-334, branch lesson-film. `window_layout/tips_window/lesson_film.rs`: the film's state, clock, buttons and end page; it is Show Me's `Demo` going on to the end. The ring, menu path, drawn pointer, camera and player take the time from `lesson_film::now`, the film's clock while one is on. The 3D views lie under `shield`; any other change is put back from `held`, the scene after the film's last command. Reading time: `WORDS` and `LEAST`. Tests: `lesson_film_tests.rs`; `this_file_plays_as_a_film` (ignored) tries a lesson file from outside. Not built: a way to start the film of a lesson handed over through the MCP Bridge, which never joins the list.
