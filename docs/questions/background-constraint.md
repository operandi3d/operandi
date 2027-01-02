# Constrain to Background

Earlier questions (BG-Q1 to BG-Q12) are in
[SPECIFICATION_QUESTIONS.md](../SPECIFICATION_QUESTIONS.md).

- **BG-Q13 (open).** In Vector, what happens to a point that already rests
  on the background when the next move heads into it? Until it's measured
  it stays where it rests, as before (`background_constraint.rs`,
  2026-12-29).
- **BG-Q14 (open).** Where does the constraint come when Esc drops one layer
  per press (ESC-01: tool, then falloff and Action Center, then selection)?
  Until it's measured Esc clears it first, before a tool that hasn't changed
  anything yet, as before (`escape_clears_background_constraint`, 2027-01-02).
