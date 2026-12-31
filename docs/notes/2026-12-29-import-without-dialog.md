## What's new

- A script or an AI app can open OBJ, USD, LXO and other model files with `scene.open`. Before, an options or result dialog opened and stopped everything after it. OBJ files follow **Preferences > File I/O**, other types use their defaults.

## Build log

- Model files opened by a script, macro or the MCP bridge (#2857, branch import-without-dialog). `files/unattended_import.rs`: no options dialog, `finish_unattended_import` waits for a worker's import, and notes and errors go in the status line and the line's error. A partial LXO brings in its complete groups, as `scene.importReference` does. Import commands with a bad argument or file fail for a script too. Tests are in that file. Tried in the running app on Linux with OBJ, USD and LXO. Opening a kit package still asks before it installs.
