# Telephone test

A prop none of the skills were written or tuned on, three separate tries by a fresh small AI (Haiku).
24 December 2026, build 94f552910, skills at 7f034b37e. Same set-up as [the mixer](../README.md), with [this brief](brief.md).

| | Try 1 | Try 2 | Try 3 |
|---|---|---|---|
| Time | 8 minutes | 8.5 minutes | 7.5 minutes |
| Calls to Operandi | 40 | 37 | 41 |
| Tokens | 175,000 | 169,000 | 183,000 |
| Size (asked 240 wide, 200 deep, 150 high) | 237 x 203 x 151 mm | 237 x 200 x 153 mm | 239 x 226 x 149 mm |
| Body UVs, our checker | ok, 64 % used | ok, 62 % used | ok, 51 % used |
| `.glb` in Blender | matches, body has UVs | matches, body has UVs | matches, body has UVs |
| Shape | good slope, dial sits on it | the best of the three | front hardly slopes, dial hangs over the edge |

**Wrong in all three:** the cradle is two plain blocks, not forks, and the ear and mouth holes are in the ends of
a straight bar instead of facing down. None of the three AIs mentioned either fault.

**Faults in our skills it showed, fixed afterwards and checked by hand, not with new AI runs:**

- Slots cut into a loft had smeared shading in Operandi (tries 2 and 3). `copy_of` now ends with a Freeze step.
- Wood grain ran across the handset instead of along it (tries 1 and 3). `wood` now finds the long side itself.
- The materials skill asks for a pattern on every large surface, but baking one replaces the UVs a painter needs. It now says so.
- The hard surface checks now ask whether each working part faces the way it is used.

Pictures of all three: [three-phones.png](three-phones.png), front above, back below.
Scenes, files and call logs are on Jason's Mac in `development/skill-telephone-test` (not in Git).
