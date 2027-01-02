## What's new

- **Test builds on a Mac** are now just called "Operandi", and an update keeps
  the app's name, so the Dock icon no longer stops working each time. **About
  Operandi** says which test build you have.

## Build log

- Test builds were named "Operandi Test Build <commit>.app" and the updater
  renamed the app to the new commit, so the path the Dock holds was gone
  after every update. The published zip now holds "Operandi.app"
  (`scripts/test-build.sh`; the bundle id stays
  `org.operandi.dev.operandi-test-build`) and the updater always keeps the
  installed copy's path (`update_install.rs` `sh_script`; `final_path` and
  `takes_new_name` are gone). About says "test build" (`about.rs`
  `version_line`). Tests: `an_update_keeps_the_apps_own_path`,
  `version_line_names_the_version_and_build`. Copies already named with a
  commit keep that name until someone renames them. Not hand-checked with a
  real Dock.
