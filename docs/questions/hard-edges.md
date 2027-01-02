# Hard edges: what isn't built or measured yet

The rules are KC-60 to KC-69 (`polygons/hard_edge_map.rs`, 2026-12-25).

- **HE-Q01 (mostly answered, 2027-01-02, HNS-05 to HNS-13).** The named modes
  of `hardedge.set` and `clear` are built (`polygons/hard_edge_modes.rs`).
  Still open: uvisland, which is refused by name; `clear` with Soft or with
  modes other than edge; uvboundary Hard with edges or points selected on a UV
  border; the named modes in Items mode, which count as nothing selected here.
- **HE-Q02 (open).** KC-63c: when no hard edge splits a point and its
  lowest-numbered polygon is within the smoothing angle of all the others,
  the reference gives every corner there the average of all of them. Operandi
  compares each corner with its own polygon there too. Following KC-63c would
  change how some meshes without hard edges look, so it is left for a change
  of its own.
- **HE-Q03 (half done).** KC-69: in the reference, Hard Edge Convert writes the
  Hard Edge map. Operandi's Convert to Hard Edges command does too since
  2027-01-02. The Mesh Stack steps Hard Edge and Hard Edge Convert still write
  the `HardEdges` set. Changing them would change saved scenes that rebuild
  normals after those steps.
- **Recalculate (decided).** KC-60 has it ignore the Hard Edge map. The
  maintainer chose to keep marked edges sharp (2027-01-02).
- **HE-Q04 (open).** The rules come from renders and scripts. The
  reference's live 3D view wasn't checked; Operandi's view shades as its
  renders do.
