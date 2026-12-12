"""Run with Blender in background mode, from the Bevy workspace."""
import os
from pathlib import Path
import bpy
from mathutils import Vector

root = Path.cwd()
source = Path(os.environ.get("QNB_TRAVELER_SOURCE", root / "art/traveler.blend"))
out = Path(os.environ.get("QNB_TRAVELER_OUT", root / "target/art"))
out.mkdir(parents=True, exist_ok=True)
scene = bpy.context.scene


def pigment(name, hex_rgb):
    mat = bpy.data.materials.new(name)
    rgb = [int(hex_rgb[i:i+2], 16) / 255 for i in (0, 2, 4)]
    mat.diffuse_color = [((v + 0.055) / 1.055) ** 2.4 for v in rgb] + [1]
    if not mat.node_tree:
        mat.use_nodes = True
    mat.node_tree.nodes.get("Principled BSDF").inputs["Base Color"].default_value = mat.diffuse_color
    return mat


def piece(name, mat, rings, parent=None):
    # Height, half-width, half-depth, forward offset. Blender +Y becomes glTF -Z.
    vertices = []
    faces = []
    for z, w, d, y in rings:
        for x, dy in [(1,.55),(.58,1),(-.58,1),(-1,.55),
                      (-1,-.55),(-.58,-1),(.58,-1),(1,-.55)]:
            vertices.append((x*w, y+dy*d, z))
    faces.append(tuple(reversed(range(8))))
    for base in range(0, len(vertices)-8, 8):
        for i in range(8):
            a, b = base+i, base+(i+1)%8
            faces.append((a,b,b+8,a+8))
    faces.append(tuple(range(len(vertices)-8, len(vertices))))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    mesh.materials.append(mat)
    obj = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(obj)
    obj.parent = parent
    return obj


def create():
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete()
    scene.render.fps = 10
    scene.frame_start, scene.frame_end = 1, 12
    scene.timeline_markers.new("Idle", frame=1)
    scene.timeline_markers.new("Walk", frame=6)
    ochre = pigment("Ochre", "d09836")
    gold = pigment("Sunlight", "f4ca60")
    ink = pigment("Ink", "201c29")
    cloth = pigment("Tunic", "2e3648")
    teal = pigment("River", "2fa19d")
    boot = pigment("Chestnut", "673d28")
    body = piece("Traveler", cloth, [(.47,.37,.28,0),(1.14,.27,.21,0),(1.42,.35,.24,0)])
    piece("Mantle", ochre, [(.43,.46,.19,-.40),(1.25,.4,.19,-.22),(1.48,.31,.16,-.14)], body)
    piece("Hood", ochre, [(1.39,.32,.33,0),(1.86,.39,.44,-.02),
                         (2.07,.28,.34,-.09),(2.15,.08,.09,-.28)], body)
    piece("Hood fold", gold, [(1.87,.38,.26,.18),(1.98,.34,.24,.15)], body)
    piece("Face", ink, [(1.47,.2,.14,.26),(1.86,.30,.16,.30)], body)
    piece("Cowl", teal, [(1.26,.36,.31,.02),(1.45,.44,.39,0),(1.52,.37,.32,0)], body)
    piece("Sash", teal, [(1.03,.10,.11,-.57),(1.40,.17,.16,-.26)], body)
    for side in [-1,1]:
        eye = piece("Eye", gold, [(1.65,.026,.025,.451),(1.74,.026,.025,.451)], body)
        eye.location.x = side*.12
        arm = piece("Sleeve", cloth, [(.78,.1,.12,.14),(1.31,.14,.17,0)], body)
        arm.location.x = side*.35
        piece("Trim", gold, [(.8,.113,.13,.14),(.89,.12,.14,.13)], arm)
        foot = piece("Boot", boot, [(0,.145,.22,.06),(.16,.14,.22,.06),(.25,.11,.13,0),(.66,.11,.12,0)])
        foot.location.x = side*.16
        for frame, step in enumerate([0]*5 + [-.29,-.16,.09,.26,.24,.02,-.22], 1):
            foot.location.y = side*step
            foot.location.z = .115 if frame in ([7,8] if side==1 else [11,12]) else 0
            foot.keyframe_insert("location", frame=frame)
            arm.location.y = -side*step*.65
            arm.keyframe_insert("location", frame=frame)
    for frame, lift in enumerate([0,.022,.04,.028,.008,0,.04,.06,0,0,.06,.035],1):
        body.location.z = lift
        body.keyframe_insert("location", frame=frame)
    scene.frame_set(1)
    bpy.context.view_layer.update()
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.objects.active = body
    bpy.ops.wm.save_as_mainfile(filepath=str(source), compress=True)


def portrait(mask, frame):
    # Tiny profiles need a consistent brow, eye and scarf through subpixel
    # head motion. Keep these clusters in the same palette as the model.
    role = scene.get("portrait")
    if not role:
        return
    palette = dict(i="Ink", g="Brass", o="Ochre", a="Saffron", t="River",
                   d="Deep", l="Ivory", s="Skin", h="Hair", r="Vermilion",
                   m="Silver", b="Slate", w="Claret", n="Linen", v="Moss")
    profiles = {
        "bram":    [".......", "..nnnn.", ".nnnnnn", "..ohsss", "..hhsi.", "..hnhh."],
        "mira":    ["..vv...", "..vvv..", ".voooo.", "vvvvvvv", "..hssi.", "..htt.."],
        "traveler": ["oo.....", ".oooo..", "..aooog", "..aoiii", "..aoi!i", "..dttt."],
        "sable":   [".rrr...", "r..bmm.", "...bmmm", "...bggg", "...bmsi", "...wrr."],
        "tern":    [".......", "..hh...", "..hhhh.", "..hhhs.", "..hhsi.", "..haoo."],
    }
    for key in list(mask):
        if key[1] >= 13:
            del mask[key]
    for row, line in enumerate(profiles[role]):
        for col, token in enumerate(line):
            if token == ".":
                continue
            if token == "!":
                token = "i" if frame == 3 else "l"
            mat = bpy.data.materials[palette[token]]
            mask[5+col, 18-row] = list(mat.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value)


def bake():
    # Orthographic pixel centers, flat-shaded without GPU or antialiasing.
    w, h = 18, 22
    atlas = bpy.data.images.new("Traveler strip", width=w*12, height=h, alpha=True)
    pixels = [0.] * (w*h*12*4)
    for frame in range(12):
        scene.frame_set(frame+1)
        deps = bpy.context.evaluated_depsgraph_get()
        mask = {}
        for y in range(h):
            for x in range(w):
                origin = Vector((4, (x+.5-w/2)*.125, (y-.5)*.125))
                hit, _, normal, face, obj, _ = scene.ray_cast(deps, origin, (-1,0,0))
                if hit:
                    mesh = obj.evaluated_get(deps).data
                    mat = mesh.materials[mesh.polygons[face].material_index]
                    shade = .62 + .38*max(0, normal.dot(Vector((.45,.45,.77))))
                    color = mat.node_tree.nodes.get('Principled BSDF').inputs['Base Color'].default_value
                    mask[x,y] = [v*shade for v in color[:3]]+[1.]
        portrait(mask, frame)
        assert any(y == 1 for x,y in mask), "Check boot contact"
        for y in range(h):
            for x in range(w):
                i = 4*(y*w*12+frame*w+x)
                if (x,y) in mask:
                    pixels[i:i+4] = mask[x,y]
                elif any(k in mask for k in [(x+1,y),(x-1,y),(x,y+1),(x,y-1)]):
                    pixels[i:i+4] = [.012,.009,.02,1.]
    atlas.colorspace_settings.name = "Linear Rec.709"
    atlas.pixels[:] = pixels
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    atlas.save_render(str(out/"traveler.png"), scene=scene)


if source.exists():
    bpy.ops.wm.open_mainfile(filepath=str(source))
    scene = bpy.context.scene
else:
    create()
scene.frame_set(1)
bpy.ops.export_scene.gltf(filepath=str(out/"traveler.glb"), export_format="GLB",
                          export_apply=True, export_animation_mode="SCENE", export_frame_range=True,
                          export_anim_scene_split_object=False, export_anim_slide_to_zero=True)
bake()
