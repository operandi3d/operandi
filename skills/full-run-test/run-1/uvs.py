SK = "KIT/skill"
exec(open(SK + "/operandi-hard-surface/scripts/hs.py").read())
HERE = SK + "/operandi-uvs/scripts"
exec(open(HERE + "/uv.py").read())
uv_item = add_uvs(find("Body"), "Body", sharp=45.0, bend=60.0, gap=0.009)
print("UV ITEM", uv_item)
