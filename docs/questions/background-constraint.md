# Constrain to Background

Earlier questions (BG-Q1 to BG-Q12) are in
[SPECIFICATION_QUESTIONS.md](../SPECIFICATION_QUESTIONS.md).

- **BG-Q13 (open).** In Vector, what happens to a point that already rests
  on the background when the next move heads into it? Until it's measured
  it stays where it rests, as before (`background_constraint.rs`,
  2026-12-29).
- **BG-Q14 (answered 2027-01-02, ESC-12, ESC-15).** Where the constraint
  comes when Esc drops one layer per press: after the tool, in the same press
  as the falloff and the Action Center (`drop_keys.rs` `clear_tool_setup`).
  This replaces BG-Q10 and MC-Q4, where Esc cleared it before a tool.
