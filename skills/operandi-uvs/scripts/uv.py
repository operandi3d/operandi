"""UV helpers for python_run. Start your script with these two lines:

    HERE = "/full/path/to/operandi-uvs/scripts"
    exec(open(HERE + "/uv.py").read())

add_uvs(parts, "Name")   one new item that shows all the parts and carries their shared UVs
add_uvs(part)            the same steps on top of one part's own Mesh Stack
test_picture()           a numbered grid on everything, to look at the UVs in a render
"""
import operandi


def _step(item, kind, **values):
    operandi.run("select.item item:%d" % item)
    operandi.run("meshop.create type:%s" % kind)
    op = operandi.item_get(item)["mesh_stack"][-1]["op"]
    if values:
        operandi.meshop_set(op, values)
    return op


def _script(item, name, **channels):
    kinds = {str: "string", float: "float", tuple: "xyz"}
    return _step(item, "python.meshop.item", code=open(HERE + "/" + name).read(),
                 channels=[{"name": k, "type": kinds[type(v)], "value": v} for k, v in channels.items()])


def add_uvs(parts, name="Textured", hide=(0.0, -0.6, -1.0), sharp=60.0, bend=180.0, gap=0.006):
    """Live UV steps. The parts stay as they are; edit them and the UVs follow.

    hide: the direction seams should face (default the back and underneath).
    sharp: degrees; edges sharper than this always become seams.
    bend: degrees; lower it for more, flatter pieces when the checker finds stretching.
    gap: space between pieces as a share of the square (0.006 is 12 pixels at 2048).
    """
    if isinstance(parts, int):
        item = parts
    else:
        item = operandi.put_items([{"kind": "mesh", "name": name}])[0]
        _step(item, "pmodel.meshmerge", sources=list(parts), line=False, curve=False)
        for part in parts:   # still live, only hidden: the new item shows them
            operandi.run("item.visibility item:%d visible:false" % part)
    seams = _script(item, "cut_seams.py", sharp=float(sharp), bend=float(bend), hide=tuple(hide))
    _step(item, "uv.unwrap.item", iter=100, name="Texture")
    _step(item, "vert.merge.item", dist=1e-6)
    finish = _script(item, "finish_uvs.py", map="Texture", limit=0.15, gap=float(gap))
    print("Item %d. The two script steps wait for approval. Now call these two bridge tools:" % item)
    for op in (seams, finish):
        print('  pymeshop_set_code {"op": "%s", "approve": true}' % op)
    return item


def test_picture(path=None):
    """Adds the numbered grid over every material. Delete the layer when done."""
    layer = operandi.shader_layer_add(type="image_map", name="UV test picture",
                                      image=path or HERE + "/uv_grid.png")
    print("Test picture layer:", layer["layer"])
