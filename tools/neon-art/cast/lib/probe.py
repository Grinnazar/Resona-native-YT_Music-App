import sys, time
print("PY", sys.version)
for m in ("openvdb","pyopenvdb","numpy","scipy","OpenImageIO","mathutils"):
    try:
        mod=__import__(m); print("HAS", m, getattr(mod,"__version__",""))
    except Exception as e: print("NO", m, e)
import bpy
print([e.identifier for e in bpy.types.RenderSettings.bl_rna.properties['engine'].enum_items])
t=time.time()
sc=bpy.context.scene
sc.render.engine='BLENDER_WORKBENCH'
sc.render.resolution_x=400; sc.render.resolution_y=300
sc.render.filepath=sys.argv[-1]+"/probe-wb.png"
try:
    bpy.ops.render.render(write_still=True); print("WB ok", time.time()-t)
except Exception as e: print("WB fail", e)
t=time.time()
try:
    sc.render.engine='BLENDER_EEVEE'
except Exception as e:
    print(e)
sc.render.filepath=sys.argv[-1]+"/probe-ev.png"
try:
    bpy.ops.render.render(write_still=True); print("EV ok", sc.render.engine, time.time()-t)
except Exception as e: print("EV fail", e)
