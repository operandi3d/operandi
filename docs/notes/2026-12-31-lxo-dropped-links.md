## What's new

- **The LXO import report names more of the links it leaves out:** links
  from an assembly's controls, links that switch a modifier on or off, world
  position links between items, and second links into one modifier input.
  They used to go missing without a word.

## Build log

- LXO import report (branch lxo-dropped-links). `lxo/rig_import_report.rs`;
  the scene comes in as before. Tests: `lxo_dropped_links`. Wires from one
  modifier to another aren't listed, because #2863 imports them. Not checked
  by hand.
