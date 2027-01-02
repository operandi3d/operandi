## What's new

- **Updates on a Mac** keep the app's name, so the Dock icon no longer stops
  working after each test build.

## Build log

- Test builds were named "Operandi Test Build <commit>.app" and the updater
  renamed the app to the new commit, so the path the Dock holds was gone
  after every update. The published zip now holds "Operandi Test Build.app"
  (`scripts/test-build.sh`) and the updater always keeps the installed
  copy's path (`update_install.rs` `sh_script`; `final_path` and
  `takes_new_name` are gone). Test: `an_update_keeps_the_apps_own_path`.
  Copies already named with a commit keep that name until someone renames
  them. Not hand-checked with a real Dock.
