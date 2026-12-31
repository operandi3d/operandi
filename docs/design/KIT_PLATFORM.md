# Kit platform design: one kind of kit, full reach

**Draft 3, 24 December 2026.** The maintainer said on 24 December to start building, on the condition that
existing kits don't break. Section 1.7 is that condition, written as rules. Nothing here is built yet.
Written against `main` 74086c554. It builds on `docs/design/KIT_API_2.md` (Kit API 4, lanes A to M) and
keeps KIT-1 to KIT-4. Where it changes that design it says so.

Marks: **[code]** = read in the code or docs at 74086c554. **[new]** = proposed here. Nothing was run in the app.
Sizes are agent-days in the same sense as KIT_API_2's lane table, and are guesses.

## 0. The five steps and the principles

| Step | What it gives authors | Rough size |
|---|---|---|
| 1. One kind of kit | Any kit mixes any parts; approval is remembered; kits run headless | 11 to 17 |
| 2. See and ask | Read what the user sees, ask the user things, hear about changes, keep settings | 12 to 20 |
| 3. Live in the interface | Buttons, sections, tabs, pies and keys inside Operandi's own UI | 10 to 16 |
| 4. Tools and full mesh steps | Real interactive tools; Mesh Stack steps with the whole mesh; falloffs | 20 to 30 |
| 5. On demand | Render outputs, shader layers, exporters, simulation, particles | per item, section 5 |

Principles (P):

- **P1 One contract.** One manifest format, one `operandi` Python module, one mesh packet, one set of
  host services. The same names work in a Python kit, a native kit, a user script and over the MCP bridge.
- **P2 Reach rule.** If a person can do it or see it in Operandi, a kit can, unless `docs/KITS.md`
  records why not. Tests enforce it (section 6).
- **P3 The host owns the scene, undo, saving, time, drawing and input** (unchanged from KIT_API_2). Kits
  supply data and algorithms. The animation engine stays core (maintainer, 2026-12-09).
- **P4 Bulk only.** No per-element calls across the kit boundary (unchanged).
- **P5 The UI thread never waits for a kit** (unchanged).
- **P6 Describe, don't draw.** Kits describe UI as data and Operandi draws it (KIT-4).
- **P7 No arbitrary limits** (project rule): fixed caps become size-aware budgets.
- **P8 A kit that doesn't change sees no change.** Every new behaviour is something a kit asks for in its
  `kit.toml` or by calling a new function. Section 1.7 lists the cases and section 6 tests them.

## 1. Step 1: one kind of kit

### 1.1 Today [code]

- API 1 to 3 kits are read by `KitManifest` (`kits/kit_manifest.rs`): `[[importer]]`, `[[command]]`,
  `[python]`, `[permissions]`, `[[meshop]]`, `[[menu]]`, `[[panel]]`, `[[view]]`, `[[renderer]]`, `[hydra]`,
  `[[item]]`, `[[material]]`. Their Python runs inside Operandi (`operandi-python/src/embed.rs`).
- API 4 kits are read by `WorkerPackage` (`kits/kit_worker_package.rs`), which takes out `[runtime]`,
  `[interaction]`, `[[channel_driver]]`, `[permissions]`, `[[item]]` and hands the rest to `KitContract`
  (`kits/kit_contract.rs`), whose `RawContract` allows only `[kit]` and `[[meshop]]` and refuses unknown
  tables. The older loaders are given an empty stand-in manifest (`summary_manifest`).
- So an API 4 kit cannot declare a command, menu, panel field, view, importer, renderer or material, and an
  API 1 to 3 kit cannot have a viewport tool, item drawing, events or channel drivers.
- `[interaction]` allows one `tool` and one `widget` per kit. A tool or widget reply carries a pick, a draw
  list and at most one `ChannelEdit` (`operandi-kit-api/src/fixture.rs`).
- The worker protocol is request then reply, one in flight (`operandi-kit-worker/src/worker.rs`). A worker
  cannot call the host, so worker code cannot run a command or read the scene on its own.
- API 4 approval lasts for the app session (`operandi-app/src/kits/kit_worker.rs`, guide "Trust lasts for
  the current app session"). API 1 to 3 kits stay on across restarts with no check of their files
  (`KitState.enabled`, `kits/kit_folder.rs`).
- Worker activation lives in the app crate, so the headless bridge cannot start a worker kit.

### 1.2 One manifest [new]

An `api_version = 4` manifest accepts every table. No new API number: this is additive inside API 4,
guarded by `min_operandi` and capabilities, as KIT_API_2 "Versioning" intends.

| Table | In an API 4 kit |
|---|---|
| `[[importer]]`, `[[renderer]]`, `[hydra]`, `[[material]]`, `[[view]]` pictures | As API 1 to 3: helpers and data, no worker needed |
| `[[command]]` | Lines of commands as today, or `callback = "name"` for worker code (1.4) |
| `[[menu]]`, `[[panel]]` | As API 2. A panel or view may name a `widget` callback (replaces `[interaction] widget`) |
| `[[tool]]` | Any number (section 4.2). Replaces `[interaction] tool` |
| `[[meshop]]`, `[[item]]`, `[[channel_driver]]` | As built |
| `[python]` | Refused, with a message pointing to `[runtime]` (KP-Q3) |
| `[interaction]` | Still read, mapped to the new tables, marked deprecated |

Build notes: one parser and one validation pass. The declarative tables register through the loaders that
exist (`kit_commands::load`, menus, panels, views, importers, renderers, materials), so the stand-in
manifest goes away. Parts that need no code keep working when the worker is down. A callback-backed
control greys with "Kit X stopped: Reload" (UIC-223).

Capabilities: a table implies its capability, so authors don't list what the manifest already shows.
`required_capabilities` and `optional_capabilities` remain for services with no table (dialogs, raycast)
and `operandi.capability(name)` tests one at run time (KP-Q1).

### 1.3 The `operandi` module works everywhere [new]

The in-process interpreter already talks to its host by messages: a script thread sends `Request`s (run,
query, undo group, bridge call, mesh get and set) and waits, and the app answers on its own turn
(`embed.rs` `call_host`, `python_ui.rs` `script.pump`) [code]. Step 1 carries that same conversation over
the worker pipe.

- Worker protocol 2 is multiplexed by id. Host to worker: `Callback` (as now), `Job {function, args}`,
  `Answer`, `Cancel`. Worker to host: `Ready`, `Reply`, `Failed`, `Call` (a host request from a running
  job), `JobDone`, `Post` (a kit thread asks for a turn), `Print`.
- The host side reuses `operandi_python::Host`. A worker job is pumped like a script: frame budget, one
  undo step named by its label, output to the Script Console, Stop works.
- `operandi.py` (MIT, SDK scope) is the same source in both places. Only the transport under it differs.
  Everything it offers today works in a worker: `run`, `query`, `undo_group`, `mesh_get`, `mesh_set`,
  `put_items`, `scene_snapshot`, `post`, `every`, the `panel_*` functions and the bridge calls.
- Bulk data (meshes, snapshots, images) travels as binary chunks, not JSON, with no fixed size cap (P7).
  Today's 1 MiB frame and 64 MiB packet limits become chunk sizes.
- **Jobs may call the host. Callbacks may not.** Jobs are commands, `start`, `stop`, posted work and
  timers. Callbacks (evaluate, draw, drive, weights, tool and widget events, event handlers) stay pure:
  inputs in, reply out, and `operandi.post(fn)` when they want a turn. This is today's rule for both
  halves, now stated once.
- One job at a time in the app (the scene has one writer, as today). A callback may run while a job waits
  on a host answer, which is how in-process kits already behave.
- Native kits get the same services as host table slots when a native author needs them (section 4.5).

### 1.4 Commands in a worker kit [new]

```toml
[[command]]
name = "alignToView"
label = "Align to View"
callback = "align_to_view"          # a function in the worker
effect = "edit"                     # edit | ui | side_effect | query  (UIC-225)
[[command.arg]]
name = "amount"
kind = "percent"
default = 1.0
```

A `callback` command registers in the same registry as today's kit commands, so menus, forms, keys, pies,
`command.list`, help and the bridge all see it (UIC-221, 222). Typed arguments replace the bare name list
of `[[python.command]] args`. Its return value is its answer (section 2.5).

### 1.5 Remembered approval [new]

- `KitState` keeps, per approved kit, the digest of the installed files (which includes `kit.toml`, so
  permissions are covered). At start Operandi hashes each approved kit off the UI thread. A match starts
  it without asking. A mismatch leaves it off and Kit Manager says "Changed since you approved it".
- This is stricter than what API 1 to 3 kits get today, and those keep their behaviour.
- **Develop mode** (KP-Q2): in Kit Manager a person can mark a kit folder "I am developing this kit". It
  then stays approved while its files change, with a visible badge. A script or a scene cannot set it.
- Scripts and scenes still cannot approve a kit. Headless runs use the approvals on disk.
- OS confinement stays an open question (KIT_API_2 question 4). The trust step keeps saying that kit code
  runs with the person's own access.

### 1.6 Headless [new]

Worker activation (`Workers`, generations, the callback port) moves out of `operandi-app` into a crate
with no UI, so `operandi-mcp` without `--attach` starts approved kits and runs their commands, Mesh Stack
steps, drivers and exporters. This closes "kit Python commands headless over MCP" (Leo's list 8.1, P1).
Services that need a window answer as section 2.2 says.

### 1.7 Kits that exist: the compatibility contract [new]

**An installed kit whose files don't change loads, registers and behaves as it does today.** API 1 to 3
kits load unchanged for good (KIT_API_2 compatibility table). The rules below make that true in the
places where this design could otherwise have changed what an unchanged kit sees.

| Where | Rule | Why it needed saying |
|---|---|---|
| Manifests | The API 1 to 3 reader keeps its fields, defaults and error texts. One parser may serve both, but a snapshot test pins what every corpus kit registers (below) | Step 1.2 merges two readers |
| `[[python.command]]` return values | Stay ignored, unless the command sets `answers = true`. `[[command]] callback` commands in API 4 are new, so they always answer | [code] `ae_export`'s `export` returns a path today and expects nothing to happen with it |
| Argument dialogs | Only commands with typed `[[command.arg]]` rows can open one. Bare `args` lists never do | Existing commands are called with arguments missing on purpose |
| API 2 `[[meshop]]` data | The input dict and the handling of the result stay exactly as now, unless the step sets `data = "full"` | [code] today's result is rebuilt from points and polygons alone, with one material (`kit_meshop.rs mesh_of`). Keeping maps for an unchanged kit would alter saved scenes |
| `[[menu]] key` | Stays read and ignored. Shortcuts come only from `[[keymap]]` | Honouring it would bind keys nobody approved |
| Events | Delivered only to kits that call `operandi.on` | |
| New `operandi` functions | Additive only: no existing function changes its arguments, result or errors | The six public kits never assign to the module or ship a module of that name [code, checked 24 Dec] |
| API 4 `[interaction]` | Still read. New reply fields are optional, so today's replies stay valid. The generic `callback(request)` entry keeps its shape | |
| API 4 approval | The one intended change: an approved kit starts with Operandi instead of asking each launch | |
| Worker protocol | Internal to Operandi's own worker program. Kits never speak it, so changing it can't break one | |
| Limits | Only ever loosened | |

**Kit corpus gate.** A test loads every kit below at a pinned commit and compares what it registers
(commands, menu entries, panels and fields, views, materials, item kinds, importers, renderers, Hydra
libraries, problems) with a saved snapshot. Any difference fails the pull request. Python kits also run
`start`, each command with no arguments on an empty scene where that is safe, and `stop`, headless.

| Kit | API | Parts | Pinned at |
|---|---|---|---|
| operandi-kit-octane | 3 | 38 Python commands, 12 panels, 2 views, 13 materials, 1 item kind, 36 menu entries | 94780df |
| operandi-kit-plasticity | 2 | 24 Python commands, 1 panel, 29 menu entries | d643abe |
| operandi-kit-aftereffects | 2 | 4 Python commands, 1 panel, 3 menu entries | c2ca567 |
| operandi-kit-step | 2 | importer with 11 options | 6dc7600 |
| operandi-kit-arnold, operandi-kit-3delight | 3 | Hydra libraries | dd399f1, cd13c2e |
| In the repo | 2 to 4 | `kits/hydra`, `examples/kits/*`, `fixtures/kit-api/*` (Loom worker, Lift, item drawing, channel drivers) | main |

None of the six public kits is API 4, has a `[[meshop]]`, or sets a `key` on a menu entry [code, 24 Dec].
A kit that isn't in the `operandi3d` repositories can't be in the corpus. Its author either adds it or
runs the gate against the step 1 branch before that branch lands.

**Porting is optional.** An API 2 Python kit that wants tools or interface places sets `api_version = 4`,
replaces `[python]` with `[runtime]` plus a lock file, and turns `[[python.command]]` into
`[[command]] callback`. The Python source keeps its `operandi` calls. `operandi.kit.check` should print
exactly those steps.

### 1.8 Acceptance

One kit folder with a callback command, a Kits menu entry, a docked panel, a viewport tool, an item kind
that draws itself, a Mesh Stack step and a channel driver. It installs, is approved once, survives a
restart, greys correctly when its worker is killed, reloads, and runs its command and step from the
headless bridge. `examples/kits/loom` becomes that kit. One API 2 example is ported with no change to its
Python beyond the manifest.

## 2. Step 2: kits can see and ask

Every function below is added to `operandi.py`, so scripts, API 2 kits and worker kits get it at once.
Reads are quiet queries (UIC-225) and work headless unless they name a view.

### 2.1 Read

| Function | Answers | Notes |
|---|---|---|
| `selection(item=None)` | mode, active item, items, vertices, edges, faces, per-item lists | `bridge.rs selection_json` exists; today scripts only get it back from calls that change things [code] |
| `scene_info(...)`, `mesh_get(evaluated=, subdivided=, world=)` | as the MCP tools | script and MCP versions become one |
| `tool()` | active tool id, state, every value, its falloffs, action centre, snapping, symmetry | draft #1647 covers part |
| `action_center()` | name, resolved centre and axes, one frame per group when Local | Steve's request (native SDK notes) |
| `work_plane()`, `symmetry()`, `snapping()` | current state | |
| `falloff_weights(item)` | a weight per point from the active falloffs | lets a plain command respect falloff |
| `raycast(origin, direction, near, far, filter)` | hit, miss | `tools/kit_tool.rs raycast` exists [code] |
| `pick(view=None, point=None)` | what is under the pointer | needs the app; `None` headless |
| `views()`, `view_camera()` | each view's camera, size, shading | second exists |
| `commands(prefix=None)`, `command_help(name)`, `enabled(line)` | names; arguments and undo class; enabled plus reason | scripts cannot list commands today [code] |
| `pref(name)`, `layout()` | a preference; the current layout | |

Of the 56 tools the MCP bridge lists, 40 have no script function of the same name today (rough count
from `Bridge::tool_definitions` against `script_host.rs CALLS`). Section 6 turns that into a test.

### 2.2 Ask

Jobs only. In a callback they raise.

| Function | Shows | Headless |
|---|---|---|
| `message(text, title=None, kind="info")` | the shared dialog (UIC-98) | printed |
| `ask(text, buttons=("OK", "Cancel"), default=0)` | buttons, returns the index | the default |
| `ask_values(title, fields)` | a dialog built from fields, remembers last values (UIC-95) | the defaults |
| `pick_file(mode="open", filters=, start=, multiple=False)` | Operandi's file chooser (open, save, folder) | `None` |
| `progress(title, total=None)` | a bar with Cancel after half a second; `step()`, `set()`, `cancelled` | no bar; never cancelled |
| `status(text)` | the status line | printed |

- **Prefer declared arguments.** A command with typed `[[command.arg]]` rows (never a bare `args` list,
  section 1.7) whose required arguments are missing opens a dialog built from
  its `[[command.arg]]` rows, as built-in commands do (UIC-80, UIC-92), and headless callers pass the
  arguments. `ask_values` is for questions that come up mid-job.
- `operandi.Cancelled` ends the job and undoes the edits the job made. An ordinary error is different: the
  script stops and the edits it already made stay, as they do today [code]. Undoing them would change
  what existing kits do (P8).
- Kit dialogs are always the shared dialog component. No kit-drawn dialogs (P6).

### 2.3 Hear about changes

`sub = operandi.on(kind, fn, **filter)`, `sub.close()`. Built today for API 4 workers: selection, time,
items added, items removed, scene loaded (`operandi-kit-api/src/event.rs`) [code]. Added:

| Kind | Carries |
|---|---|
| `item_changed` | ids and what changed: `transform`, `channels`, `mesh` (polygon tags included), `keys` (animation), `name`, `visibility`, `hierarchy` |
| `mode_changed`, `tool_changed`, `tool_values` | selection mode; tool start and drop; values of the active tool, once per drag |
| `material_changed` | Shader Tree layers touched |
| `scene_saved` | path |
| `render_started`, `render_finished` | renderer and outputs, once per picture |
| `playback` | started, stopped |
| `settings_changed` | the keys that changed, sent only to the kit whose settings they are; cause is `edit` or `kit:<id>` (#2406, merged) |

Delivery, as built in #2381: the app looks at the scene once a frame, and only while a kit listens, so
however many edits lie between two looks they make one set of events. Handlers run on Python's own thread
and can only read (P5). A handler that wants to edit posts a job. There is no time limit on a handler: a
slow kit simply finds several events waiting. If more than 256 events (not items: one event lists every
item a look found) pile up unheard, the kit gets one `resync` instead and reads the scene afresh. Each
event names its cause (edit, undo, redo, load, time, or `kit:<id>`), so a kit can ignore its own edits.
The LightWave bridge's missing "transform changed" event is `item_changed`.

Measured on 100,000 items (release build, the look alone): 0.0006 ms when nothing changed and 0.78 ms a
frame while the Move tool previews (#2381). After an edit that moved one item it was 6.7 ms, because a
look walked every item. #2405 (merged) starts from the items the command touched: 0.035 ms
(worst 0.096). A look after an undo takes 2.7 ms. Several commands between two looks, or items added,
removed or reordered, still compare every item.

Left out on purpose: `scene_closing`, because handlers run after the fact and could no longer read the
scene that closed (`scene_loaded` already says the old one is gone), and `render_frame`, because started
and finished already come once per picture. The API 4 worker events of lane C keep their own rules.

### 2.4 Remember things

- **User settings:** `operandi.settings.get(key, default)` and `.set(key, value)`. JSON values in
  `<data>/kit-settings/<kit id>.json`, written atomically. The folder sits beside `Kits`, not inside it,
  because every folder inside `Kits` is read as a kit [code]. Uninstall asks whether to keep them.
- **Preferences page:** `[[setting]]` rows (key, label, kind, default, range, choices, section) make a page
  "Kits > <kit name>" drawn by the shared form (UIC-125). Each is `pref.value kit.<id>.<key>` (UIC-165).
- **Panel values** stay in `kit-panels.json`, which landed first (#2340). So a kit has two stores: its
  settings file and its panel values.
- **Scene data:** `operandi.scene_data.get/set(key)` is one record per kit on the scene, kept when the kit
  is missing (KIT-1). It has no version number of its own: the scene file's version covers the format, and
  a kit that needs one keeps its own. Item packages (lane C) stay the place for per-item data.

### 2.5 Commands answer and show state

- A callback's return value is the command's `?` answer as JSON. Today `_kit_command` throws it away [code].
  An existing `[[python.command]]` opts in with `answers = true` (section 1.7).
  `effect = "query"` commands add no undo step.
- Greying and lighting must not call the worker every frame (P5, UIC-223). Two sources: declared needs
  (`modes`, `selection`, `item_kinds`) the host checks itself, and state the kit pushes when it changes,
  `operandi.command_state(name, enabled=, reason=, lit=)`, like `panel_set`.

## 3. Step 3: kits live in the interface

KIT_API_2 "Forms, pies, toolbars and key mappings" (lane L) is the base. Additions are marked.

### 3.1 Forms

- Every toolbox, toolbar, menu and pie is already a JSON form, and a form can put itself at the head or
  tail of another with `slot` (UIC-210, UIC-214; `window_layout/form/command_form.rs`) [code].
- `[[form]] file = "forms/tools.json"` adds a kit form in a new **kit layer** of the form store: shipped,
  then kit, then user. Ids are `kit.<id>.<name>`. A slot may target any shipped form: menus, toolbox tabs,
  the Workbench bar, pies, the item list's row menu. `tab = "Name"` makes it a toolbox tab.
- Kit forms are read only and grouped under the kit in the Form Editor. A person copies one to edit it
  (UIC-216). User copies survive the kit being turned off, with its commands shown as unavailable (UIC-221).

### 3.2 Places that are not forms today [new]

The mode bar is code (`window_layout/selection_toggles.rs`) and Properties panels are declared in Rust
through the shared form component [code]. Most public Modo kits put their buttons in exactly those places
(28 of 55 in item Properties, 17 in tool Properties, 18 at the end of the mode bar; audit tally).

- **Properties sections:**

  ```toml
  [[properties]]
  target = "item:mesh"        # item:<kind> | tool:<id> | meshop:<type id> | material:<kind> | scene | render
  tab = "Loom"                # an existing tab's name, or a new tab
  label = "Cable"
  when = "loom.hasCable ?"    # optional (UIC-215)
  [[properties.field]]        # bound to a kit package channel on the item, or a kit setting
  [[properties.button]]       # a command line; {items} is filled with the selected ids
  ```

  The host draws it with the shared form (UIC-125, 126). Package channels are keyable and saved (lane C).
- **Bar slot:** the end of the mode bar becomes a form slot a kit form can target. The top bar, view headers
  and the timeline stay closed to kits for now (KP-Q4, Jason's choice).

### 3.3 Keys

`[[keymap]] line = "<command line>"`, `chord`, optional `layout` and context. Kit keys sit below shipped
and user keys and never take a chord that is in use: a clash leaves the kit key off and lists it in the
Input Map under the kit, one click to assign. Today `[[menu]] key` is read and ignored [code].

### 3.4 Richer panels

- New field kinds for panels, items and steps: `color`, `gradient`, `curve`, `list` and `tree` (columns,
  selection, drag to reorder, fed by `panel_set`), `image`, `tabs`. Stack views stay for layer stacks.
- The API 4 widget caps (32 controls, 128 primitives, 256 bytes of text; `kit_widget/content.rs`,
  `kit_draw_check.rs`) [code] become size-aware budgets (P7). Section 3.4.1 is the spec for the canvas.
- Icons: a control may use an image from the kit folder, as UIC-314 allows for a custom image (KP-Q5).

#### 3.4.1 The widget canvas grows up (spec, 31 December) [new]

Asked for by Leo on #2346: filled boxes and pictures in the kit's own colours, text that wraps, the full
panel height, and files dropped onto the canvas. The uses are pose pickers and visual libraries. The
maintainer said to write it up as a spec to build from. It fits P6: the kit describes, Operandi draws.

**Today** [code, main 982407fa9]. A widget reply is a flat form plus a draw list
(`operandi-app/src/kits/kit_widget/content.rs`). The list is checked by `Profile::widget()` in
`operandi-core/src/kits/kit_draw_check.rs`: logical points from the canvas's top left, at most 128
primitives, kit colours refused. The canvas is at most 240 points high, and the kit is never told its
size. Primitives are `line`, `ring`, `point`, `label` and `polyline`, drawn one point wide in a theme role's
colour. A kit gets only the inputs its widget declares.

**Opt-in (P8).** Everything below belongs to a new capability, `ui.widget@2`. A kit that asks for
`ui.widget@1` gets exactly today's canvas: 240 points, theme colours, the same checks. An older Operandi
refuses a kit that asks for `@2` when it loads, with a plain message.

| Addition | Shape | Notes |
|---|---|---|
| Filled shapes | `{"kind": "rect", "min", "size", "radius"}`, and `filled` on `rect` and `ring` | `radius` rounds the corners, default 0. Points are the same three numbers other primitives use |
| Pictures | `{"kind": "image", "file", "min", "size", "fit"}` with `fit` = `contain` (default), `cover` or `stretch` | A path inside the kit folder, or a full path. Pixels never travel in a reply (P4): a kit that makes thumbnails writes files |
| Wrapping text | `width` on `label` | Wraps at that many points. A line break in the text is allowed; other control characters stay refused |
| Kit colours | the existing `color` on a draw entry (sRGB, 0 to 1) | **Proposed, the maintainer's call (KP-Q11).** Canvas only. Without one the theme role's colour is used |
| Full height | the canvas takes all the height the form rows leave | Anything outside it is clipped, as now |
| Canvas size | input `{"kind": "resize", "size": [w, h]}` | Sent when the widget first shows and whenever its size changes, to widgets that declare it |
| Dropped files | input `{"kind": "drop", "point", "files": [paths]}` | To widgets that declare the file endings they take |
| Budgets | a byte budget for the draw list and the form | Replaces the counts of 128 primitives, 32 controls and 256 bytes of text (P7), as item drawings already have |

**Rules that keep it safe and ours**

- **Colours.** Focus rings, hit region outlines and every form row keep theme colours whatever the kit
  sends. The guide tells authors to check a light colour scheme. Allowing this widens UIC-331, which today
  gives kit colours to item drawings only, so it needs a line in both copies of the bible.
- **Pictures** load through the existing loader (`kits/kit_picture.rs`): a picture larger than the
  graphics card's biggest texture is scaled down, and one that took the app down is not loaded again
  until its file changes [code]. Decoding happens off the interface's thread. Until a picture is ready,
  or when it can't be read, its box is drawn with the reason in the widget's status. Pictures are kept at
  the size they are drawn, count toward the kit's whole drawing budget, and the ones not drawn for longest
  go first.
- **Drops.** The canvas takes a drop only when the pointer is over it, the widget declares drops, and a
  dropped file has a declared ending. Otherwise the drop goes where it goes today: the Shader Tree, then
  the general import [code, `materials/shading_panel/file_drop.rs`, `render/backdrop_ui.rs`]. While such
  files hover over the canvas, Operandi draws its usual drop highlight. Operandi hands over paths and
  opens nothing itself. A kit already runs with the user's file access, so this gives it nothing new.
- **Speed.** Operandi keeps the last reply and redraws it itself, so drawing costs nothing in the kit.
  Every press and drag still goes through the kit's own code, so authors should expect clicks to be
  instant and long live drags to trail on a slow kit.
- **Agents.** A command returns the checked canvas as JSON, as `operandi.kit.itemDraw` does for item
  drawings, and an agent can send the widget a press or a drop by command (section 6).
- **Not for node editors (proposed, KP-Q12).** Graphs belong in the one Schematic. Talk first.
- Not in scope: pixels drawn by the kit, kit fonts, web content.

**Who builds what.** The canvas, the draw check and the kit API types are in the kit folders, so Leo can
build them. Deciding which panel a dropped file lands on is outside those folders, so the maintainer's
side adds that hook: the router asks the kit widgets first. Because this changes how kit panels can look,
it is reviewed and merged on the maintainer's word, not automatically.

**Tests.** The published kits' report stays the same. A fixture kit draws every new entry. A picture test
covers a missing, a broken and an oversized file. A drop that misses the canvas still imports as before.
One picture of the fixture in a light colour scheme.

**Size, a guess:** 3 to 5 agent-days. Boxes and colours half a day, pictures one to two, wrapping a few
hours, height and size half a day, drops half a day to one, budgets half a day.

### 3.5 Own windows

A kit never paints inside Operandi's window. A worker is its own program, so it may open its own OS
window with a toolkit it bundles. Operandi does not dock it or manage it. Documented as a last resort.

### 3.6 Leaving cleanly, and the user's say

Turning a kit off withdraws its layer: forms, slots, Properties sections, keys and its Preferences page.
Kit Manager gets one switch per kit, "Show in Operandi's panels and menus", so a person can keep a kit's
commands and hide its additions (KP-Q6).

## 4. Step 4: tools and full mesh steps

### 4.1 One mesh packet [new]

One layout for every bulk mesh exchange: Mesh Stack steps, tool previews, `mesh_get` and `mesh_set` in
workers, linked items and native kits.

- Streams: positions (f64 x 3), face offsets and corners (u32), per-face material, part, kind and
  smoothing, name tables, maps (name, kind uv, weight, colour or morph, point or corner domain, values,
  presence), creases, replica maps. Inputs add the selection for the step's element kind, a falloff weight
  per point and linked items with their world matrices.
- Python sees buffers that work with or without NumPy, behind `operandi.Mesh` with the attribute names the
  Python Mesh Op already uses (`points`, `polygons`, `materials`, `parts`, `kinds`, `uvs`, `weights`,
  `colors`, `morphs`, `creases`, `selected`, `falloff`, `inputs`; `meshops/meshop_python_data.rs`) [code].
- Output is a whole mesh plus optional `source_points` and `source_polygons`. A map the kit leaves alone
  keeps the input's data, a changed one replaces it, a dropped one is removed: the Python Mesh Op's rule.
- `[[meshop]] effect = "mesh"` joins `effect = "positions"`. This is Leo's 2.1 and 2.2 (both P1).
- **Small win, any time:** an API 2 kit step that sets `data = "full"` gets the same full data and the
  keep-what-you-left-alone rule. Without that key nothing changes (section 1.7). Today `KitOpCall` passes points,
  polygons, materials and a polygon selection only (`kits/kit_meshop.rs`), while the scene's own Python
  Mesh Op passes everything [code].

### 4.2 A tool is a card plus an evaluator [new]

Operandi's own design already has both halves: a tool card of plain data "so a later tool registry can
hold cards for tools that plugins add" (`tools/tool_card.rs`), and direct tools that run the same engine
as their Mesh Stack step (`meshops/mesh_stack_tools.rs`) [code].

```toml
[[tool]]
id = "inset"
label = "Loom Inset"
modes = ["polygon"]
takes = "polygons"
start = "live"                                   # or "click" (UIC-76 to 78)
layers = ["action_center", "falloff", "symmetry", "snapping"]
evaluate = "inset"                               # (mesh, values, context) -> mesh
meshop = true                                    # also offer it as a Mesh Stack step
[[tool.field]]
key = "width"
kind = "distance"
default = 0.01
haul = "left-x"
[[tool.handle]]
kind = "arrow"                                   # point | arrow | ring | plane | distance
field = "width"
anchor = "action_center"
```

- **Tier 1, parametric tools.** The host owns the whole interaction: activation, capture, hauls, handle
  picking and dragging, Tool Properties, the value strip (UIC-332), presets and last-used values, snapping
  of handles, Apply, Drop, Cancel, mid-tool undo and "tools aren't modal" (UIC-307). The kit owns one
  function. `context` carries the selection, falloff weights, the action centre frame, the symmetry plane
  with point pairs, time and modifiers.
- Preview: the host calls `evaluate` with the newest values, one call in flight, latest wins. The input
  mesh is sent once per session and cached in the worker by its stamp. Apply commits the validated result
  as one undo step and records the command line and the resolved mesh, so redo works with the kit off.
- The same function runs as a command and from `tool_run`, so it works headless and in macros.
- **Tier 2, event tools** (pens, placing, pulling): the same `[[tool]]` table with `events = "<function>"`
  in place of `evaluate`. Fields, Tool Properties, modes, start, Drop and Cancel are tier 1's. This is
  Leo's 3.2 and 3.3. `[interaction] tool` stays as it is (section 1.7). Tier 1 is built in #2407 (open).
  - The function is `(event, values, context)`. `event` has its kind (press, drag, release, move, key),
    what was picked, the position (snapped, with the raw one beside it), the normal, the view ray, the
    work plane hit for a click on nothing, the button and the modifiers. `move` is sent only to a tool
    that asks for it, and keys only if the table declares them, so a kit tool can't swallow shortcuts.
    One call in flight, latest wins; press and release are never dropped.
  - It returns any of `values` (changed fields), `draw` (a draw list with handle ids), `edit` (a plan) and
    `state`. **State goes through Operandi:** it is opaque, and comes back in the next event. That keeps
    the function pure, lets a restarted worker carry on, and lets undo roll the kit back.
  - **The plan is the whole result since the tool started,** not one more step. Operandi shows it on the
    scene as it was, so a dropped reply, Cancel and undo need nothing from the kit. Entries: set a channel
    (built-in channels, the kit's own packages, and items the plan made), make an item (any kind
    `item.create` takes), replace an item's base mesh with a mesh packet (4.1). Entries have a key the kit
    chooses, and a reply can say "keep" for one it didn't change, so bulk isn't sent again on every mouse
    move. The kinds are an open set, so a mesh patch can be added later.
  - **Undo:** one step per press-to-release that changed the plan, as the bible has it for drags and
    applying clicks (UIC-53, UIC-78). Undo restores the previous plan and state, and the tool stays on. A
    selection change or another command settles the plan and starts a fresh base (UIC-307). To be checked
    against the built-in Pen, and it is the maintainer's call.
  - Drop leaves a command line in history with the resolved plan, so redo and macros work with the kit off
    (UIC-220), and an agent can drive the tool by sending it events.
- Speed: P5 holds. Python previews will lag on heavy meshes, so the guide states sizes that stay smooth
  and points heavy work at the native path.

### 4.3 Falloffs and selection

- `[[falloff]]` as KIT_API_2 describes: fields, handles as data, one weights call per batch. It joins the
  falloff menu and pie through a form slot.
- With `selection()` (step 2) and today's `select`, a "select by rule" kit is a plain command. Only two
  things need new tables: `[[selection_op]]` for a Mesh Stack selection step, and a tier 2 tool for
  interactive selection.

### 4.4 Native evaluators

The same evaluators as exported C functions on the same packet, in the pattern of today's
`op_mesh_positions_<callback>`, with shared pages instead of pipe copies. It follows the Python proof
inside step 4, because C++ authors can't port without it. Steve reviews the header before it freezes
(his list: C interface, versioned tables, no `void *`, bulk arrays, hand-written docs).

### 4.5 Kit surfaces drawn on the graphics card (proposal for #1670)

#1670 lets a kit give one of its items a small WGSL function ("how far is this point from the surface")
that the view sphere traces. It fits P3 and P6: the kit supplies a function, and Operandi owns the
camera, the marching, the shading and the depth. It is an evaluator that runs on the graphics card.

**Form.** One drawing route: a primitive in the item drawings (`{"kind": "sdf", "shader", "params",
"bounds"}`), not a separate `operandi.kit_draw` call with its state on the scene. Reasons:

- Once a public function ships, P8 makes it permanent. Before merge is the cheap moment to choose.
- Item drawings already have the rules a second route would have to grow again [code, guide
  `kits/items.md`]: Operandi keeps the answers, so undo, redo and loading are right with no kit work; a
  click picks the item; a selected item takes the selection colour (UIC-331). The separate route's own
  guide lists no tint, no picking of the surface, and a timer in the kit that sends drawings again.
- Display state doesn't belong on the scene, which kit events clone and compare (#2381).

What the primitive needs that item drawings lack today:

- **Inputs from other items.** A draw callback can't call Operandi (section 1.3), so a redraw request
  alone is not enough. `draw_inputs` on the `[[item]]` names children and linked items: their values and
  transforms arrive in the arguments, and Operandi asks again when one changes, undo included.
- **A redraw call** for what Operandi can't see, such as a distance grid the kit finished computing.
- **No shader text on every drag step.** Compiled shaders stay cached by text, and numbers can come alone.
- **Numbers as bulk data** (P4), counted in the kit's whole drawing budget, not the per-item list.
- `[[item]] draw` is API 4. Since step 1 landed, an API 4 kit can also have commands, menus, panels and
  views, so a kit that draws surfaces can be one.

**Safety.** A kit the user turned on already runs programs, so a shader is no new trust. What is new is
how it fails: loops inside kit code aren't capped, and a shader that runs too long resets the driver. On
main a reset saves the recovery journal and restarts Operandi, and the restarted copy does not restart
again [code, `graphics/gpu_reset.rs`]. A kit that sends the same shader after the restart would leave
that copy unable to draw. So:

- **Required:** Operandi remembers which kit surfaces were drawing when the device was lost, and the
  restarted copy leaves them off (the item's box, and a message naming the kit) until the user turns them
  back on. The worst case is then one restart, with the work recovered.
- With that rule, loops in kit code can stay allowed. Without it they should be refused: bounding them is
  not cheap, but finding one is (a loop statement in the checked module).
- Later, by measuring and not by a cap (P7): time a surface's pass and march a slow one at lower
  resolution, with the reason in its status.

## 5. Step 5: on demand

Each already has a design section in KIT_API_2. Build one when a real kit is waiting for it.

| Feature | Waiting kit | Lane and size |
|---|---|---|
| Kit-computed render outputs | image-generation outputs (#1305); maintainer's go given 12-14 | J, part of 4 to 6 |
| Renderer-owned render outputs | Octane kit (#1029) | J |
| `[[exporter]]` in File > Export | bridges, batch exporters, After Effects export | K, 2 to 4 |
| Shader layers | Octane node trees, Tex | J |
| Simulation, particles, replicator sources | NeDO port, Emmy, one kit not yet published | F and M, 9 to 14 |
| Node kinds for the node graph | #1412 | node graph roadmap (Sylvain) |
| Paint inks, sculpt brushes, bake items | nobody yet | stay "No" in Kit reach |

## 6. The checks that keep it true

0. **Kit corpus gate** (section 1.7): no published kit changes what it registers or how it runs. It blocks
   every kit pull request, from the first one on.
1. **Kit reach** (`tests/kit_reach.rs`) stays as it is.
2. **Kit sight** [new]: a second table in `docs/KITS.md` with a row per kind of state the interface shows
   (selection, active tool and values, action centre, work plane, symmetry, snapping, falloffs, time,
   playback, view camera and shading, layout, preferences, render status), each with its read function,
   its event and the command that changes it. A test fails when a row has no function or its code moved.
3. **Bridge parity** [new]: a test lists the MCP tools and fails unless each has a script function or a
   written reason.
4. **Proof kits** (section 7) run in CI as headless ports where they can.
5. The pull request template asks: new kind of thing, add a reach row; new visible state, add a sight row.

## 7. Proof kits

Port each without changing core. A change the port needs is the next gap. Licences read in each
repository on 24 December.

| Kit | Licence | Proves |
|---|---|---|
| keKit (kedepot/keKit-Modo) | MIT | steps 1 to 3: many small commands, selection reads, forms, pies, remembered values |
| Smart Inset (tazee/SmartInset, C++) | GPL-3.0 | step 4: tier 1 tool, native evaluator; compare with the built-in tool's result |
| Select Conditional or Random Falloff (tazee) | MPL-2.0 | step 4: selection step, falloff |
| PassMonkey (Hesekiel2517/passmonkey) | MIT parts plus Leo's own work | steps 2 and 3: lists, events, a large panel without a Qt window |
| ShaderTreeToUSD (SylvainBergeon) | MIT | steps 2 and 5: Shader Tree reads, file picker, exporter |

## 8. Order, sizes, owners

- 1.2 (one manifest) comes first and unblocks three lanes that can then run side by side: 1.3 to 1.6
  (worker calls, approval, headless), step 3 forms and keys, and step 4.1 (mesh packet).
- Step 2 functions can start at once against the in-process host, because the module is shared.
- 4.2 (tools) needs 1.2 and 4.1. 4.4 (native) follows 4.1 and 4.2.
- Small pieces that stand alone: `selection()`, full mesh data for API 2 steps, remembered approval, a
  callback's return value.
- Calibration: lanes A to E, G and H were sized at 21 to 34 agent-days in KIT_API_2 and were built between
  9 and 14 December. Steps 1 to 4 here total about 53 to 83 by the same yardstick.
- Owners: Leo co-owns kits (CODEOWNERS), so he should review this before a build. Jason has decided
  step 3's places (KP-Q4, KP-Q5); any bible change is his too. Steve reviews 4.4.
- Freeze: Kits phase 2 is parked until after the freeze for our own threads. Starting any build is the
  maintainer's call.

## 9. Open questions

| Id | Question | Recommendation |
|---|---|---|
| KP-Q1 | Do tables imply capabilities, or must authors list them? | Imply |
| KP-Q2 | Develop mode for an author's own kit folder? | Yes, with a badge, set only by a person in Kit Manager |
| KP-Q3 | May an API 4 kit also run in-process Python? | No: one place for kit code |
| KP-Q4 | Which interface places accept kit forms and sections? | **Answered (Jason, 2026-12-24): Properties panels and the end of the mode bar.** The top bar, view headers and the timeline stay closed to kits for now |
| KP-Q5 | Kit icons as custom images: size, format, light and dark? | **Answered (Jason, 2026-12-24): yes, any square picture** from the kit's own folder, on the kit's own buttons. A second one for light themes is optional. Operandi's own icons still come from the icon studio |
| KP-Q6 | Per-kit switch to hide a kit's additions to our panels? | Yes, on by default |
| KP-Q7 | Symmetry for kit tools: data only, or the host mirrors results? | Data only first; host mirroring for position-only tools |
| KP-Q8 | Help pages for kit commands (F1)? | Later; tooltips and descriptions now |
| KP-Q9 | Who builds which step, and when against the freeze? | Maintainer |
| KP-Q10 | Does 5% native overhead still define "built-in speed" (KIT_API_2 question 1)? | Unchanged, open |
| KP-Q11 | May a kit use its own colours on a widget canvas (3.4.1)? | Yes, on the canvas only, theme colours as the default. Proposed 31 December, not yet confirmed |
| KP-Q12 | May a kit build a node editor on a widget canvas (3.4.1)? | No: graphs go in the one Schematic, so talk first. Proposed 31 December, not yet confirmed |

## 10. What changes for kit authors

For the kit guide thread. Nothing below is built: today's guide stays correct until each part lands.

- One `kit.toml` format. `[python]` kits keep working. New kits use `[runtime]` and get every table.
- `[[python.command]]` becomes `[[command]] callback`, with typed `[[command.arg]]` rows and a return value.
- `[interaction] tool/widget/events` becomes `[[tool]]`, `widget` on a panel or view, and `operandi.on`.
- `import operandi` works the same in scripts, old kits and worker kits. Jobs may call it, callbacks may not.
- New functions: selection and tool reads, dialogs, file picker, progress, events, settings.
- New tables: `[[form]]`, `[[properties]]`, `[[keymap]]`, `[[setting]]`, `[[tool]]`, `[[falloff]]`,
  `[[selection_op]]`, and `effect = "mesh"` on `[[meshop]]`.
- Approval is asked once and again only when the kit's files change.
