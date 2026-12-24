# blender -b --factory-startup -P view.py -- file out.png [turn tilt]   like a web viewer (fits everything) or a slicer (.stl on a 256 mm bed)
import bpy,sys,math
from mathutils import Vector
a=sys.argv[sys.argv.index("--")+1:]; f,out=a[:2]; turn=float(a[2]) if len(a)>2 else 28; tilt=float(a[3]) if len(a)>3 else 14
bpy.ops.wm.read_factory_settings(use_empty=True); e=f.rsplit(".",1)[1].lower()
{"glb":lambda:bpy.ops.import_scene.gltf(filepath=f),"gltf":lambda:bpy.ops.import_scene.gltf(filepath=f),"stl":lambda:bpy.ops.wm.stl_import(filepath=f),
 "fbx":lambda:bpy.ops.wm.fbx_import(filepath=f),"obj":lambda:bpy.ops.wm.obj_import(filepath=f)}.get(e,lambda:bpy.ops.wm.usd_import(filepath=f))()
for o in list(bpy.data.objects):
    if o.type in("LIGHT","CAMERA"): bpy.data.objects.remove(o)
sc=bpy.context.scene; bpy.context.view_layer.update()
ms=[o for o in sc.objects if o.type=="MESH" and not o.hide_render]
P=[o.matrix_world@v.co for o in ms for v in o.data.vertices]
lo=Vector([min(p[k] for p in P) for k in range(3)]); hi=Vector([max(p[k] for p in P) for k in range(3)])
def flat(name,c,r=.5):
    m=bpy.data.materials.new(name); m.use_nodes=True; b=m.node_tree.nodes["Principled BSDF"]; b.inputs["Base Color"].default_value=(*c,1); b.inputs["Roughness"].default_value=r; return m
if e=="stl":   # as the slicer reads it: 1 unit is 1 mm, 256 mm bed, dropped to the bed and centred
    mid=(lo+hi)/2; s=.001
    for o in ms:
        o.matrix_world=__import__("mathutils").Matrix.Scale(s,4)@__import__("mathutils").Matrix.Translation((-mid.x,-mid.y,-lo.z))@o.matrix_world
        o.data.materials.clear(); o.data.materials.append(flat("pla",(.75,.3,.05)))
    bpy.ops.mesh.primitive_plane_add(size=.256); bpy.context.object.data.materials.append(flat("bed",(.05,.06,.07)))
    for i in range(-4,5):
        for r in(0,1):
            bpy.ops.mesh.primitive_plane_add(size=1,location=((i*.032,0,.0002) if r else (0,i*.032,.0002))); bpy.context.object.scale=((.0006,.256,1) if r else (.256,.0006,1)); bpy.context.object.data.materials.append(flat("line",(.3,.33,.36)))
    print("STL size mm",[round(x,3) for x in hi-lo],"low z",round(lo.z,3)); mid=Vector((0,0,.09)); R=.24; tilt=25
else:
    mid=(lo+hi)/2; R=(hi-lo).length/2; print("size m",[round(x,3) for x in hi-lo])
    bpy.ops.mesh.primitive_plane_add(size=R*60,location=(mid.x,mid.y,lo.z-R*.001)); bpy.context.object.data.materials.append(flat("ground",(.5,.5,.5),.6))
def at(d,t,p): t,p=math.radians(t),math.radians(p); return mid+Vector((d*math.sin(t)*math.cos(p),-d*math.cos(t)*math.cos(p),d*math.sin(p)))
def look(o): o.rotation_euler=(mid-o.location).to_track_quat("-Z","Y").to_euler()
for t,p,d,s,w in((turn-50,45,4,2.4,75),(turn+60,15,5,4,40),(turn+150,40,4,2,60)):
    l=bpy.data.lights.new("l","AREA"); l.size=s*R; l.energy=w*R*R*2.2; o=bpy.data.objects.new("l",l); sc.collection.objects.link(o); o.location=at(d*R,t,p); look(o)
w=bpy.data.worlds.new("w"); sc.world=w; w.use_nodes=True; w.node_tree.nodes["Background"].inputs[0].default_value=(.35,.35,.35,1)
c=bpy.data.cameras.new("c"); c.lens=85; o=bpy.data.objects.new("c",c); sc.collection.objects.link(o); o.location=at(R*5.2,turn,tilt); look(o); c.clip_start=R*.01; c.clip_end=R*200; sc.camera=o
sc.render.engine="CYCLES"; sc.cycles.samples=48; sc.cycles.use_denoising=True; sc.cycles.device="CPU"
sc.view_settings.view_transform="Standard"; sc.render.resolution_x=800; sc.render.resolution_y=600; sc.render.filepath=out; bpy.ops.render.render(write_still=True)
