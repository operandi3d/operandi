exec(open("/private/tmp/claude-501/s/730974844243/scratchpad/kitB/skill/operandi-hard-surface/scripts/hs.py").read())
# Stage B: the body shell with its cooling slots and speed-lever pocket.
body = find("Body")
shell = copy_of("Shell", body)
vent = box("Cooling Slot", (24, 40, 8), at=(-150, 300, -40), r=2)
row(vent, 5, (0, 0, 20))
pocket = box("Lever Pocket", (20, 46, 24), at=(-20, 250, 103), r=2)
cut(shell, vent, pocket)
report(); camera(35, 18)
