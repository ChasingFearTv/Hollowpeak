"""Writes the GLB files of the player character: blender -b player_character.blend --python export_glb.py
   export/player_character.glb        body with the shape key Body_Female, hair, eyes, belt, bands, skeleton, sockets and every clip
   export/player_character_lod1.glb   the lighter body, same skeleton, no clips
   export/textures_female/            the paint of the woman. The UVs are the same, so the game swaps the pictures when Body_Female is 1
   export/player_character.json       regions, sockets, clips, for whoever reads the files in the game
Y up, looking along +Z, left at +X, metres, soles at 0: the axes of the game."""
import bpy, os, sys, json, shutil
HERE = os.path.dirname(os.path.abspath(__file__)); ART = os.path.dirname(HERE); OUT = os.path.join(ART, 'export'); sys.path.insert(0, HERE); import rig
def write(path, arm, meshes, clips, sockets=True):
    """The aids of the animator (IK targets and poles) stay out of the file, and every corner has four bones at most."""
    bpy.ops.object.select_all(action='DESELECT')
    for o in [arm] + list(meshes): o.hide_set(False); o.hide_viewport = False; o.select_set(True)
    vl = bpy.context.view_layer; vl.objects.active = arm
    for p in arm.pose.bones: [p.constraints.remove(c) for c in list(p.constraints)]
    bpy.ops.object.mode_set(mode='EDIT'); [arm.data.edit_bones.remove(b) for b in list(arm.data.edit_bones) if b.name.startswith(('ik_hand', 'ik_foot', 'pole_'))]; bpy.ops.object.mode_set(mode='OBJECT')
    for a in bpy.data.actions:
        for bag in [b for l in a.layers for s in l.strips for b in s.channelbags]: [bag.fcurves.remove(c) for c in list(bag.fcurves) if any(k in c.data_path for k in ('"ik_hand', '"ik_foot', '"pole_'))]
    for m in {s.material for o in meshes for s in o.material_slots if s.material}:                                     # one picture instead of the mix of both
        t = m.node_tree
        for n in [x for x in t.nodes if x.name.startswith('shape')]: src = n.inputs[6].links[0].from_socket; to = [l.to_socket for l in n.outputs[2].links]; [t.links.new(src, s) for s in to]; t.nodes.remove(n)
        [t.nodes.remove(n) for n in [x for x in t.nodes if x.name.startswith('woman')]]
    for o in meshes: o.data.shape_keys and [setattr(k, 'value', 0) for k in o.data.shape_keys.key_blocks]
    for k in [k for k in arm.keys() if k.startswith('IK_')]: del arm[k]
    arm.data.pose_position = 'POSE' if clips else 'REST'; os.makedirs(os.path.dirname(path), exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=path, export_format='GLB', use_selection=True, export_yup=True, export_apply=False, export_skins=True, export_def_bones=False, export_all_influences=False, export_influence_nb=4, export_morph=True, export_morph_normal=True, export_morph_tangent=False, export_tangents=False, export_normals=True, export_texcoords=True, export_attributes=False, export_extras=True, export_cameras=False, export_lights=False,
        export_image_format='AUTO', export_animations=clips, export_animation_mode='ACTIONS', export_frame_range=False, export_force_sampling=True, export_optimize_animation_size=True, export_optimize_animation_keep_anim_armature=False, export_anim_slide_to_zero=True, export_morph_animation=False, export_reset_pose_bones=True, export_rest_position_armature=True)
def main(low):
    arm = bpy.data.objects['Player_Rig']; arm.data.pose_position = 'REST'; out = {}
    if low: bpy.context.view_layer.layer_collection.children['LOD1'].exclude = False; write(os.path.join(OUT, 'player_character_lod1.glb'), arm, [bpy.data.objects['Body_LOD1']], False); return
    meshes = [o for o in bpy.data.collections['Character'].objects if o.type == 'MESH']; body = bpy.data.objects['Body']; slots = [s.name for s in body.material_slots]; count = {s: 0 for s in slots}
    for p in body.data.polygons: count[slots[p.material_index]] += len(p.vertices) - 2
    clips = {}
    for a in bpy.data.actions: clips[a.name] = dict(seconds=round(float(a['seconds']), 3), pictures=int(a.frame_end), loop=bool(a['loop']), marks={m.name: round(m.frame / 30, 3) for m in a.pose_markers}, **{k: a[k] for k in ('ground_speed', 'root_motion', 'first_person', 'layer', 'holds', 'two_hands') if k in a.keys()})
    info = dict(axes='Y up, looking along +Z, left at +X, metres, soles at 0', shape_key='Body_Female: 0 man, 1 woman', regions=count, worn={o.name: sum(len(p.vertices) - 2 for p in o.data.polygons) for o in meshes if o is not body}, first_person=dict(hide=['body_head', 'Hair_Short', 'Eyes', 'Brows_Lashes'], show=['Neck_Lid_1P'], camera='Camera_1P'),
                sockets={b: dict(parent=arm.data.bones[b].parent.name) for b in rig.SOCKETS}, second_hand='ik_grip_L below grip_socket_R: where the bone handL belongs in Hold_TwoHanded and Hold_Polearm. Aim the left arm at it (two bones) to keep the hand on the weapon.', clips=dict(sorted(clips.items())), bones=len([b for b in arm.data.bones if not b.name.startswith(('ik_hand', 'ik_foot', 'pole_'))]), deforming=sum(b.use_deform for b in arm.data.bones))
    os.makedirs(os.path.join(OUT, 'textures_female'), exist_ok=True); [shutil.copyfile(os.path.join(ART, 'textures', 'body_female_%s.png' % k), os.path.join(OUT, 'textures_female', 'body_female_%s.png' % k)) for k in ('basecolor', 'normal', 'orm')]
    write(os.path.join(OUT, 'player_character.glb'), arm, meshes, True); json.dump(info, open(os.path.join(OUT, 'player_character.json'), 'w', newline='\n'), indent=1); print('RESULT', json.dumps({k: info[k] for k in ('regions', 'worn', 'bones', 'deforming')}))
if __name__ == '__main__': main('lod1' in sys.argv)
