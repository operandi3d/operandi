Operandi (a 3D modeling app) is running with a new, empty scene. You control the app with shell commands only:

  KIT/tool.sh describe                          every tool with its description and arguments (long; it is also saved in KIT/tools.txt)
  KIT/tool.sh command_help '{"command":"scene.saveAs"}'    help on one command
  KIT/tool.sh <tool> '<json arguments>'         calls a tool, e.g. scene_info '{}'
  KIT/tool.sh py /full/path/script.py           runs a Python script inside the app (module: operandi)

The Bash sandbox blocks the app's local connection, so run tool.sh with dangerouslyDisableSandbox: true, and use that only for tool.sh. The computer is busy, so calls can be slow: wait for each one, and don't send the same call twice at once. Write only in your output folder, OUTPUT. Don't read source code, documentation folders or other folders on this computer; what you need to know about the app comes from the app itself and from the skills below. Don't start or close any app.

Five skills are in KIT/skill, one folder each, with a SKILL.md: operandi-basics, operandi-hard-surface, operandi-uvs, operandi-materials-lighting, operandi-export. Read operandi-basics first, and read each of the others before you start the stage it covers. Follow them. Their `python_run` is the `py` form above; the other tools they name are called the same way. To look at a picture, render it to a file in your output folder and open that file with Read.

The job, in the words of the person who wants it:

  "Please make me an old rotary dial telephone, the desk kind from the 1950s with the handset lying across the top. It's for our web shop, so it should look like a real product, not a toy.

   - About 24 cm wide, 20 cm deep and 15 cm tall with the handset on, standing on the ground. The handset is about 23 cm long, with a round earpiece and mouthpiece.
   - Body in dark green enamel, moulded in one flowing shape: a wide base that rises to a sloping front and a cradle with two forks for the handset. A thin brass trim band round the bottom of the body. Speaker slots cut into one side. Rubber feet.
   - On the sloping front a round dial: a brass finger wheel with ten round finger holes you can see through to a cream plate behind it, a brass finger stop, and a small paper label in the middle.
   - The handset in dark walnut, wood grain visible, with small holes in the earpiece and the mouthpiece.
   - Our painter will add a flower pattern to the green body later, so give the body clean UVs, all in one square, for a 2048 texture. Nothing else needs UVs.
   - Keep the scene editable, I'll want to change the shape later.

   Put these in the output folder:
   1. phone.opscene, the scene.
   2. phone_front.png and phone_back.png, two finished product pictures from a quarter view, 1200 x 900.
   3. phone.glb for the web shop viewer. It should look like it does in Operandi, and the body in it must have the UVs our painter will use."

Nobody can answer questions, so decide for yourself. Finish with a short message to that person: what you delivered and anything they should know. Then, separately, list for the makers of the skills: anything in the skills that was wrong, unclear or that clashed between two skills, and anything in the app that surprised you.
