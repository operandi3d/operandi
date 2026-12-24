# Full run test

A small AI takes one prop from an empty scene to an exported file with all five skills. Run it again
after Operandi's bugs are fixed, and compare.

## Keep the same

- **Brief:** [brief.md](brief.md), word for word. Replace `KIT` with a new empty working folder and `OUTPUT` with a folder inside it.
- **Skills:** commit 058944f72, all five folders copied to `KIT/skill`, without the findings list. A second run may use newer skills, but then run the old ones too, or you can't tell which change helped.
- **Which comparison:** new Operandi with the old skills shows what the bug fixes changed. New Operandi with the newest skills shows where we stand.
- **AI:** Haiku, a fresh helper with only this prompt: "Read KIT/brief.md and do the job it describes, from start to finish. It holds everything you need."
- **Operandi:** a separate copy with its own `OPERANDI_DEV_DATA` folder and `OPERANDI_MCP_SOCKET`, new empty scene. Put [op.py](op.py) in `KIT`, with a `tool.sh` that sets `OPX` to the socket and runs `python3 KIT/op.py "$@"`. Save `tool.sh describe` as `KIT/tools.txt`. Every call is logged to `KIT/calls.jsonl`.
- **Exported file:** open it in Blender with [view.py](view.py) at turn 35 and 145, tilt 14.

## Run 1, "before": 24 December 2026, build 109315a0f

| | |
|---|---|
| Time and effort | 16 minutes, 149 calls to Operandi, 247,000 tokens |
| Delivered | all four files asked for, scene still editable |
| Whole mixer | 235 x 358 x 370 mm (asked: 220 x 360 x 360) |
| `mixer.glb` | 6 MB; looks the same in Blender; body has its UVs, but only because the AI put them back by hand |
| Body UVs | fail our checker: 6 polygons overlap, pieces closer than 8 pixels, 27 % of the square used |
| Visible faults | ragged top edge on the steel band; 5 of 7 cooling slots show; bowl handle too small; feet stick out; beater barely visible |
| Said so itself | the UV faults and the size, yes; the ragged band and missing slots, no |

Pictures, scene and build scripts are in [run-1](run-1). The exported file, the call log and the
close-ups are on Jason's Mac in `development/skill-full-run-1-before` (not in Git).
One run only, so small differences next time mean nothing.
