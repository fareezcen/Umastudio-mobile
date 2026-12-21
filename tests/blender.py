"""Check OBJ import in Blender 4.3 and write an editable example to dist/."""
from pathlib import Path
import bpy

dist = Path(__file__).resolve().parents[1] / 'dist'
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.wm.obj_import(filepath=str(dist/'Lighthouse-Island.obj'), use_split_objects=True)
objects = list(bpy.context.scene.objects)
assert len(objects) == 76, len(objects)
materials = {}
for obj in objects:
    mesh = obj.data
    assert mesh.polygons and not mesh.validate(), obj.name
    assert mesh.color_attributes, obj.name
    rgb = tuple(mesh.color_attributes[0].data[0].color)
    if rgb not in materials:
        material = bpy.data.materials.new('Warna %02d' % (len(materials)+1))
        material.diffuse_color = rgb
        materials[rgb] = material
    mesh.materials.append(materials[rgb])
assert len(materials) > 10
bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.origin_set(type='ORIGIN_GEOMETRY',center='BOUNDS')
bpy.ops.object.select_all(action='DESELECT')
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type == 'VIEW_3D':
            view = area.spaces.active
            view.shading.color_type = 'MATERIAL'
            view.region_3d.view_distance = 11
            view.region_3d.view_location = (0, 0, 2)
            view.overlay.show_overlays = False
target = str(dist/'Lighthouse-Island.blend')
bpy.ops.wm.save_as_mainfile(filepath=target, compress=True)
bpy.ops.wm.open_mainfile(filepath=target)
assert len(bpy.context.scene.objects) == 76
print('OK: 76 objects, %d materials' % len(materials))
