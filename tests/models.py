"""Create independent reference meshes in Blender, or validate editor exports."""
import os
from pathlib import Path
import sys
import bpy

folder = Path(os.environ["UMA_FIXTURES"]).resolve()
folder.mkdir(exist_ok=True)
if '--verify' in sys.argv:
    for ext in ['glb','gltf','obj','ply','stl']:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        path = str(folder / ('island.'+ext))
        if ext in ('glb','gltf'):
            bpy.ops.import_scene.gltf(filepath=path)
        else:
            getattr(bpy.ops.wm,ext+'_import')(filepath=path)
        objects = [a for a in bpy.context.scene.objects if a.type=='MESH']
        assert objects and all(o.data.polygons and not o.data.validate() for o in objects)
        count=sum(len(o.data.polygons) for o in objects)
        print(ext, len(objects), count)
        assert count>1000
else:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.mesh.primitive_cube_add(location=(2,3,1))
    bpy.ops.export_scene.gltf(filepath=str(folder/'test.glb'), export_format='GLB')
    bpy.ops.export_scene.fbx(filepath=str(folder/'test.fbx'))
    for ext in ('stl','obj','ply'):
        getattr(bpy.ops.wm,ext+'_export')(filepath=str(folder/('test.'+ext)))
