## Build log

- Split `history_eligibility` (`history_policy.rs`, 195 code lines) before Poly Haul's Undo
  fix edits it: `own_steps_eligibility` has the sessions with their own steps,
  `tool_steps_eligibility` the active tool's tweaks and closing. The lines moved as they were.
