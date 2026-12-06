<!-- help-ids: operandi.obj.import ; template: concept ; since: 0.1.0 -->
# OBJ files

**File > Open…**, **File > Import…** and dropping a `.obj` file on the window read Wavefront OBJ files. Before the file comes in, the **Import OBJ** options ask how to read it. **OK** imports it; **Cancel** leaves everything as it was.

With **File > Import…** (and a file dropped on the window) the file's items are added to the scene you have open. They arrive shown but not selected, and your selection stays as it was. This is the same for every file type Import reads.

## The options

| Option | What it does | Default |
|---|---|---|
| **Ignore Ambient Color** | Not available yet: it needs .mtl material reading, which Operandi doesn't do yet. The row stays greyed. | Off |
| **Import as Static Mesh** | On: the file comes in as [static meshes](static-meshes.md), which you can place but not edit, plus one empty mesh. Use it for very dense models. **Import Groups as Separate Meshes** is then ignored. | Off |
| **Import Groups as Separate Meshes** | On: every `o` object and every `g` group in the file becomes its own mesh item, named after it. Off: one mesh item per `o` object, and `g` groups stay inside it. A file with no `o` objects comes in as one mesh. | Off |
| **Import Repeated Meshes as Instances** | On: a mesh that is an exact copy of an earlier one in the file, only moved, turned or scaled, comes in as an [instance](#repeated-parts-as-instances) of it. **Import as Static Mesh** turns this off. | Off |
| **Import Normals** | On: the file's own normals (`vn`) come in, as described under [What comes in](#what-comes-in). Off: they're skipped and the polygons shade as if the file had none, from their shape and `s` smoothing groups. Turning it off saves memory on very big files, and helps tell whether odd shading comes from the file's normals. | On |
| **Import Units** | The unit the file's numbers are in: **Meters**, **Centimeters**, **Millimeters** or **Inches**. Points are scaled to meters as they're read; the items stay at the origin. | Meters |

The options come back as you last set them with **OK**. They don't change your preferences, and your preferences don't change them.

## Importing without the question

Turn on **Suppress Import Options Dialog** under **Wavefront OBJ** in the **File I/O** preferences to skip the question. Imports then use the preferences' **Import as Static Mesh**, **Import Groups as Separate Meshes**, **Import Repeated Meshes as Instances**, **Import Normals** and **Import Units**.

Scripts and the test bridge never ask either. `operandi.obj.import filename:<file.obj> units:cm groups:true instances:true normals:false static:false` imports with the options you give, and the preferences' for the ones you leave out; add `into:current` to add the file to the open scene instead of opening it as a new one.

## What comes in

- Polygons of any number of sides, as they are in the file.
- Each item gets only the points its polygons use.
- `usemtl` names become the polygons' materials, and a material carries on across a new object or group.
- Texture coordinates (`vt`) become the **Texture** UV map, and `s` smoothing groups become smooth shading.
- Normals (`vn`) come in (unless **Import Normals** is off), as a vertex normal map named **Surface Normal**, which the views and renders shade with, so hard edges and smooth areas look as they were exported. Each corner keeps the normal the file gives it, exactly as written; corners without one are shaded from the shape. A file with no normals (or none its polygons use) gets no normal map.

Lines and points (`l`, `p`) are left out, and the import report says how many.

## Repeated parts as instances

OBJ files can't say "the same part again over there", so a model with 400 identical bolts holds 400 copies of the bolt, each already moved into place. With **Import Repeated Meshes as Instances** on, Operandi spots those copies: the first bolt comes in as an ordinary mesh, and each later one comes in as an instance of it, with its own name and its own position, rotation and scale. The bolts then share one mesh, in memory and on the graphics card, so a file full of repeated parts takes less memory.

- A mesh counts as a copy only when it has the same polygons, materials, smoothing and texture coordinates as the earlier one, and every point lands where moving, turning and scaling that mesh puts it, to within a ten-thousandth of the part's size. Mirrored copies stay ordinary meshes.
- Editing an instance's polygons edits every copy, because they share one mesh. That's why the option is off unless you ask for it.
- The import report says how many meshes came in as instances.

## Tips

- Shading looks wrong (dark patches, odd creases)? Import the file again with **Import Normals** off. If it looks right then, the file's own normals are the cause.
- A big model made of many repeated parts (screws, rivets, tiles) can come in with much less memory with **Import Repeated Meshes as Instances** on.
- A model that arrives 100 times too big was probably made in centimeters: import it again with **Import Units** set to **Centimeters**.
- Big files (32 MB and up) read behind a progress window you can cancel.
- If the computer runs out of memory while a big file is read (Windows and Linux), the import stops and a message says so; the scene stays as it was. A file of tens of millions of triangles can need 30 GB or more.

## Related

- [Static meshes](static-meshes.md)
- [File menu](../menus/file.md)
- [Preferences](../panels/preferences.md)
