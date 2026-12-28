# blender -b --factory-startup --python tools/figure.py -- tests/figure.glb
# Makes the figure the tests load: a skinned person with a satchel on his hip and the clips "idle" and "walk".
# Blender's axes: z up, the figure faces -y, its left is +x.
import math
import sys

import bpy
from mathutils import Matrix, Vector

FPS = 24
SPEED = 1.0  # how fast a planted foot moves back: the walking speed the clip is made for
CYCLE = 1.0  # seconds
STANCE = 0.6  # the share of the cycle a foot is down
SIDES = 8

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = FPS

# name: (parent, joint)
BONES = {
    "hips": (None, (0, 0, 0.95)),
    "spine": ("hips", (0, 0, 1.05)),
    "chest": ("spine", (0, 0, 1.22)),
    "head": ("chest", (0, 0, 1.49)),
}
for side, x in (("L", 1), ("R", -1)):
    BONES.update({
        f"upper_arm.{side}": ("chest", (0.2 * x, 0, 1.40)),
        f"lower_arm.{side}": (f"upper_arm.{side}", (0.232 * x, 0.015, 1.12)),
        f"hand.{side}": (f"lower_arm.{side}", (0.245 * x, 0, 0.86)),
        f"thigh.{side}": ("hips", (0.095 * x, 0, 0.93)),
        f"shin.{side}": (f"thigh.{side}", (0.095 * x, -0.015, 0.50)),
        f"foot.{side}": (f"shin.{side}", (0.095 * x, 0, 0.07)),
    })
# Where a bone ends, for those with no child to point at.
TAILS = {"head": (0, 0, 1.72), "hand.L": (0.245, 0, 0.76), "hand.R": (-0.245, 0, 0.76),
         "foot.L": (0.095, -0.17, 0.02), "foot.R": (-0.095, -0.17, 0.02)}

armature = bpy.data.armatures.new("figure")
rig = bpy.data.objects.new("figure", armature)
scene.collection.objects.link(rig)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
for name, (parent, head) in BONES.items():
    bone = armature.edit_bones.new(name)
    bone.head = head
    child = next((h for n, (p, h) in BONES.items() if p == name and n.split(".")[-1] == name.split(".")[-1]), None)
    bone.tail = TAILS.get(name) or child or {"hips": BONES["spine"][1], "spine": BONES["chest"][1],
                                             "chest": BONES["head"][1]}[name]
    if parent:
        bone.parent = armature.edit_bones[parent]
bpy.ops.object.mode_set(mode="OBJECT")


def linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def material(name, shown):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    colour = m.node_tree.nodes["Principled BSDF"].inputs["Base Color"]
    colour.default_value = [linear(c) for c in shown] + [1]
    return m


# The engine takes the material from the name before the dot.
MATERIALS = [material(*m) for m in (
    ("Cloth.coat", (0.72, 0.2, 0.14)),
    ("Cloth.trousers", (0.3, 0.34, 0.5)),
    ("Flesh.skin", (0.87, 0.64, 0.47)),
    ("Wood.boots", (0.45, 0.3, 0.17)),
    ("Wood.hair", (0.34, 0.22, 0.12)),
    ("Wood.satchel", (0.66, 0.5, 0.24)),
)]
COAT, TROUSERS, SKIN, BOOTS, HAIR, SATCHEL = range(6)

verts, faces, painted, weights = [], [], [], []


def loft(rings, paint, axis="z"):
    """A closed tube through rings of (centre, radius x, radius y, {bone: weight})."""
    start = len(verts)
    for centre, rx, ry, w in rings:
        for s in range(SIDES):
            a = math.tau * s / SIDES
            if axis == "z":
                off = Vector((math.cos(a) * rx, math.sin(a) * ry, 0))
            else:  # rings stood up, for a foot
                off = Vector((math.cos(a) * rx, 0, -math.sin(a) * ry))
            verts.append(Vector(centre) + off)
            weights.append(w)
    n = len(rings)
    for r in range(n - 1):
        for s in range(SIDES):
            a, b = start + r * SIDES + s, start + r * SIDES + (s + 1) % SIDES
            quad = (a, b, b + SIDES, a + SIDES)
            # Outwards, whichever way the rings run.
            up = rings[-1][0][2] > rings[0][0][2] if axis == "z" else rings[-1][0][1] > rings[0][0][1]
            faces.append(quad if up == (axis == "z") else quad[::-1])
            painted.append(paint)
    for r, first in ((0, True), (n - 1, False)):
        ring = [start + r * SIDES + s for s in range(SIDES)]
        up = rings[-1][0][2] > rings[0][0][2] if axis == "z" else rings[-1][0][1] > rings[0][0][1]
        faces.append(ring[::-1] if (up == (axis == "z")) == first else ring)
        painted.append(paint)


def mix(a, b, t):
    return {a: 1 - t, b: t} if 0 < t < 1 else {a if t <= 0 else b: 1}


# Trunk, neck and head.
loft([((0, 0, 0.87), 0.12, 0.085, {"hips": 1}),
      ((0, 0, 0.93), 0.158, 0.105, {"hips": 1}),
      ((0, 0, 1.01), 0.14, 0.095, mix("hips", "spine", 0.3))], TROUSERS)
loft([((0, 0, 0.98), 0.152, 0.106, mix("hips", "spine", 0.15)),
      ((0, 0, 1.06), 0.138, 0.098, mix("hips", "spine", 0.6)),
      ((0, 0, 1.14), 0.142, 0.102, {"spine": 1}),
      ((0, 0, 1.22), 0.158, 0.11, mix("spine", "chest", 0.5)),
      ((0, 0, 1.31), 0.172, 0.118, {"chest": 1}),
      ((0, 0, 1.39), 0.182, 0.11, {"chest": 1}),
      ((0, 0, 1.45), 0.12, 0.085, {"chest": 1})], COAT)
loft([((0, 0, 1.43), 0.055, 0.055, {"chest": 1}),
      ((0, -0.005, 1.49), 0.05, 0.05, mix("chest", "head", 0.5)),
      ((0, -0.008, 1.54), 0.05, 0.05, {"head": 1})], SKIN)
loft([((0, -0.015, 1.50), 0.04, 0.04, {"head": 1}),
      ((0, -0.015, 1.54), 0.078, 0.088, {"head": 1}),
      ((0, -0.01, 1.60), 0.095, 0.108, {"head": 1}),
      ((0, -0.005, 1.65), 0.09, 0.103, {"head": 1})], SKIN)
loft([((0, 0.012, 1.60), 0.092, 0.1, {"head": 1}),
      ((0, 0.008, 1.66), 0.105, 0.115, {"head": 1}),
      ((0, 0.008, 1.705), 0.075, 0.085, {"head": 1}),
      ((0, 0.008, 1.722), 0.03, 0.035, {"head": 1})], HAIR)

for side, x in (("L", 1), ("R", -1)):
    upper, lower, hand = f"upper_arm.{side}", f"lower_arm.{side}", f"hand.{side}"
    elbow, wrist = BONES[lower][1], BONES[hand][1]

    def arm(z, r, w, elbow=elbow, wrist=wrist, shoulder=BONES[upper][1]):
        a, b = (shoulder, elbow) if z > elbow[2] else (elbow, wrist)
        t = (a[2] - z) / (a[2] - b[2])
        return ((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, z), r, r, w)

    loft([arm(1.44, 0.03, mix("chest", upper, 0.4)),
          arm(1.415, 0.058, mix("chest", upper, 0.6)),
          arm(1.36, 0.058, {upper: 1}),
          arm(1.24, 0.048, {upper: 1}),
          arm(1.16, 0.044, {upper: 1}),
          arm(1.135, 0.044, mix(upper, lower, 0.25)),
          arm(1.12, 0.045, mix(upper, lower, 0.5)),
          arm(1.105, 0.044, mix(upper, lower, 0.75)),
          arm(1.08, 0.043, {lower: 1}),
          arm(0.97, 0.038, {lower: 1}),
          arm(0.875, 0.034, {lower: 1})], COAT)
    wx = wrist[0]
    loft([((wx, 0, 0.885), 0.022, 0.026, mix(lower, hand, 0.5)),
          ((wx, 0, 0.84), 0.028, 0.04, {hand: 1}),
          ((wx, -0.004, 0.79), 0.024, 0.036, {hand: 1}),
          ((wx, -0.006, 0.755), 0.012, 0.02, {hand: 1})], SKIN)

    thigh, shin, foot = f"thigh.{side}", f"shin.{side}", f"foot.{side}"
    hx = BONES[thigh][1][0]

    def leg(z, r, w):
        y = -0.015 * (1 - abs(z - 0.5) / 0.43)
        return ((hx, y, z), r, r, w)

    loft([leg(0.965, 0.055, mix("hips", thigh, 0.25)),
          leg(0.91, 0.083, mix("hips", thigh, 0.6)),
          leg(0.84, 0.08, {thigh: 1}),
          leg(0.70, 0.066, {thigh: 1}),
          leg(0.565, 0.056, {thigh: 1}),
          leg(0.53, 0.055, mix(thigh, shin, 0.2)),
          leg(0.50, 0.056, mix(thigh, shin, 0.5)),
          leg(0.47, 0.054, mix(thigh, shin, 0.8)),
          leg(0.43, 0.052, {shin: 1}),
          leg(0.31, 0.052, {shin: 1}),
          leg(0.18, 0.042, {shin: 1})], TROUSERS)
    loft([leg(0.22, 0.05, {shin: 1}),
          leg(0.12, 0.046, {shin: 1}),
          leg(0.07, 0.048, mix(shin, foot, 0.6)),
          leg(0.035, 0.046, {foot: 1})], BOOTS)
    loft([((hx, 0.068, 0.035), 0.025, 0.025, {foot: 1}),
          ((hx, 0.045, 0.047), 0.048, 0.047, {foot: 1}),
          ((hx, -0.04, 0.045), 0.052, 0.045, {foot: 1}),
          ((hx, -0.11, 0.033), 0.054, 0.033, {foot: 1}),
          ((hx, -0.17, 0.025), 0.035, 0.022, {foot: 1})], BOOTS, axis="y")

mesh = bpy.data.meshes.new("body")
mesh.from_pydata(verts, [], faces)
for m in MATERIALS:
    mesh.materials.append(m)
for polygon, paint in zip(mesh.polygons, painted):
    polygon.material_index = paint
    polygon.use_smooth = True
body = bpy.data.objects.new("body", mesh)
scene.collection.objects.link(body)
for name in BONES:
    group = body.vertex_groups.new(name=name)
    for i, w in enumerate(weights):
        if name in w:
            group.add([i], w[name], "REPLACE")
body.parent = rig
# Preserve Volume stays off: glTF blends bones linearly.
modifier = body.modifiers.new("armature", "ARMATURE")
modifier.object = rig
modifier.use_deform_preserve_volume = False

# A rigid object on one bone, as a game would carry a tool.
bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, 0))
satchel = bpy.context.object
satchel.name = "satchel"
satchel.data.transform(Matrix.Diagonal((0.07, 0.15, 0.15, 1)))
satchel.data.materials.append(MATERIALS[SATCHEL])
satchel.parent = rig
satchel.parent_type = "BONE"
satchel.parent_bone = "hips"
bpy.context.view_layer.update()
satchel.matrix_world = Matrix.Translation((-0.195, 0.02, 0.9))


# --- Clips ---

def rx(a):
    return Matrix.Rotation(math.radians(a), 3, "X")


def ry(a):
    return Matrix.Rotation(math.radians(a), 3, "Y")


def rz(a):
    return Matrix.Rotation(math.radians(a), 3, "Z")


def smooth(t):
    t = min(max(t, 0), 1)
    return t * t * (3 - 2 * t)


JOINT = {name: Vector(head) for name, (_, head) in BONES.items()}


def frame_of(bone, tip):
    bone = bone.normalized()
    normal = bone.cross(tip).normalized()
    return Matrix((bone, normal, bone.cross(normal))).transposed()


def leg_turns(side, hip, ankle):
    """The turns of thigh and shin, from rest, that bring the ankle there with the knee forward."""
    a, b, c = JOINT[f"thigh.{side}"], JOINT[f"shin.{side}"], JOINT[f"foot.{side}"]
    upper, lower = (b - a).length, (c - b).length
    to = ankle - hip
    dist = min(to.length, (upper + lower) * 0.9999)
    d = to.normalized()
    pole = Vector((0, -1, 0))
    pole = (pole - d * pole.dot(d)).normalized()
    cos = (upper**2 + dist**2 - lower**2) / (2 * upper * dist)
    knee = hip + (d * cos + pole * math.sqrt(max(1 - cos * cos, 0))) * upper
    tip = hip + d * dist
    thigh = frame_of(knee - hip, tip - hip) @ frame_of(b - a, c - a).transposed()
    # The shin in the same plane as the thigh.
    normal = (b - a).cross(c - a).normalized()
    new_normal = (knee - hip).cross(tip - hip).normalized()

    def plane(v, n):
        v = v.normalized()
        return Matrix((v, n, v.cross(n))).transposed()

    shin = plane(tip - knee, new_normal) @ plane(c - b, normal).transposed()
    return thigh, shin


def walk_foot(p):
    """Where the ankle is, (y, z), and how far the toes are up, p of a cycle after its heel struck."""
    travel = SPEED * CYCLE

    def down(p):
        flat = -0.3 + travel * p
        if p < 0.1:
            pitch = 20 * (1 - p / 0.1)
        elif p < 0.4:
            pitch = 0
        else:
            pitch = -35 * smooth((p - 0.4) / 0.2)
        # Toes up it rolls on its heel, heel up on the ball.
        pivot = flat + 0.06 if pitch > 0 else flat - 0.11
        rel = rx(-pitch) @ Vector((0, flat - pivot, 0.07))
        return pivot + rel.y, rel.z, pitch

    if p < STANCE:
        return down(p)
    s = (p - STANCE) / (1 - STANCE)
    (y0, z0, _), (y1, z1, _) = down(STANCE - 1e-9), down(0)
    m = travel * (1 - STANCE)
    s2, s3 = s * s, s * s * s
    y = (2 * s3 - 3 * s2 + 1) * y0 + (s3 - 2 * s2 + s) * m + (3 * s2 - 2 * s3) * y1 + (s3 - s2) * m
    z = z0 + (z1 - z0) * s + 0.09 * math.sin(math.pi * s)
    pitch = -35 * (1 - smooth(s / 0.45)) + 20 * smooth((s - 0.45) / 0.55)
    return y, z, pitch


def walk(t):
    p = t % 1
    wave = math.cos(math.tau * p)
    over_left = math.cos(math.tau * (p - 0.3))
    yaw = -7 * wave
    hips = rz(yaw) @ ry(-5 * over_left)
    chest = rz(-0.9 * yaw) @ rx(4)
    turns = {
        "hips": hips,
        "spine": rx(3) @ ry(-1.5 * over_left),
        "chest": chest,
        "head": rx(1),
    }
    at = Vector((0.03 * over_left, 0, 0.895 + 0.022 * math.cos(2 * math.tau * (p - 0.3))))
    feet = {}
    for side, x, offset in (("L", 1, 0.0), ("R", -1, 0.5)):
        y, z, pitch = walk_foot((p + offset) % 1)
        feet[side] = (Vector((0.095 * x, y, z)), rx(-pitch))
        swing = 19 * x * wave  # back while the leg of the same side is forward
        arm = chest @ ry(-6 * x) @ rx(swing)
        bend = 12 + 16 * max(-swing / 19, 0)
        turns[f"upper_arm.{side}"] = arm
        turns[f"lower_arm.{side}"] = arm @ rx(-bend)
        turns[f"hand.{side}"] = arm @ rx(-bend - 4)
    return at, turns, feet


def idle(t):
    breath = math.sin(math.tau * t)
    sway = math.sin(math.tau * t + 1.2)
    chest = rx(1 - 1.6 * breath)
    turns = {
        "hips": ry(-1.5 * sway) @ rz(2 * sway),
        "spine": rx(0.5),
        "chest": chest,
        "head": rz(5 * math.sin(math.tau * t - 0.8)) @ rx(1.5 * breath),
    }
    at = Vector((0.016 * sway, 0, 0.915 + 0.004 * breath))
    feet = {}
    for side, x in (("L", 1), ("R", -1)):
        feet[side] = (Vector((0.095 * x, 0, 0.07)), Matrix.Identity(3))
        arm = chest @ ry(-7 * x - 1.2 * breath * x)
        turns[f"upper_arm.{side}"] = arm
        turns[f"lower_arm.{side}"] = arm @ rx(-13 - 2 * breath)
        turns[f"hand.{side}"] = arm @ rx(-16 - 2 * breath)
    return at, turns, feet


rest = {b.name: b.matrix_local.to_3x3() for b in armature.bones}
for pose_bone in rig.pose.bones:
    pose_bone.rotation_mode = "QUATERNION"


def bake(name, seconds, pose_of):
    action = bpy.data.actions.new(name)
    rig.animation_data_create()
    rig.animation_data.action = action
    last = {}
    frames = round(seconds * FPS)
    for frame in range(frames + 1):
        at, turns, feet = pose_of((frame % frames) / frames)
        joint = {"hips": at}
        for bone, (parent, _) in BONES.items():
            if parent:
                joint[bone] = joint[parent] + turns[parent] @ (JOINT[bone] - JOINT[parent])
            if bone.startswith("thigh"):
                side = bone[-1]
                ankle, foot = feet[side]
                turns[bone], turns[f"shin.{side}"] = leg_turns(side, joint[bone], ankle)
                turns[f"foot.{side}"] = foot
        for bone, (parent, _) in BONES.items():
            of_parent = turns[parent] if parent else Matrix.Identity(3)
            local = rest[bone].inverted() @ of_parent.inverted() @ turns[bone] @ rest[bone]
            q = local.to_quaternion()
            if bone in last:
                q.make_compatible(last[bone])
            last[bone] = q
            pose_bone = rig.pose.bones[bone]
            pose_bone.rotation_quaternion = q
            pose_bone.keyframe_insert("rotation_quaternion", frame=frame)
            if parent is None:
                pose_bone.location = rest[bone].inverted() @ (at - JOINT[bone])
                pose_bone.keyframe_insert("location", frame=frame)
    track = rig.animation_data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 0, action)
    rig.animation_data.action = None
    for pose_bone in rig.pose.bones:
        pose_bone.matrix_basis = Matrix.Identity(4)


bake("idle", 3.0, idle)
bake("walk", CYCLE, walk)

out = sys.argv[sys.argv.index("--") + 1]
# The settings the guide tells users.
bpy.ops.export_scene.gltf(
    filepath=out,
    export_format="GLB",
    export_yup=True,
    export_apply=False,
    export_skins=True,
    export_influence_nb=4,
    export_morph=False,
    export_animations=True,
    export_animation_mode="ACTIONS",
    export_force_sampling=True,
    export_anim_slide_to_zero=True,
    export_draco_mesh_compression_enable=False,
)
print(f"walking speed: {SPEED} units a second")
