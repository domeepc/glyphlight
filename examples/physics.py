#!/usr/bin/env python3
"""The C interface from Python: a ball falls on a floor, a cloth hangs and a way is found, without a window.

Build the library first (`cargo build`); give its path if it is elsewhere.
"""
import ctypes as c
import sys
from pathlib import Path

NAME = {"win32": "glyphlight.dll", "darwin": "libglyphlight.dylib"}.get(sys.platform, "libglyphlight.so")
gly = c.CDLL(sys.argv[1] if len(sys.argv) > 1 else str(Path(__file__).parent.parent / "target" / "debug" / NAME))


class Vec3(c.Structure):
    _fields_ = [("x", c.c_float), ("y", c.c_float), ("z", c.c_float)]


class Quat(c.Structure):
    _fields_ = [("x", c.c_float), ("y", c.c_float), ("z", c.c_float), ("w", c.c_float)]


class BodyDef(c.Structure):
    _fields_ = [("kind", c.c_uint32), ("shape", c.c_uint32), ("size", Vec3), ("position", Vec3),
                ("rotation", Quat), ("density", c.c_float), ("friction", c.c_float), ("restitution", c.c_float)]


class ClothDef(c.Structure):
    _fields_ = [("corner", Vec3), ("across", Vec3), ("down", Vec3), ("cols", c.c_uint32), ("rows", c.c_uint32),
                ("weight", c.c_float), ("stiffness", c.c_float), ("friction", c.c_float)]


class Joint(c.Structure):
    _fields_ = [("body", c.c_uint64), ("to", c.c_uint64), ("kind", c.c_uint32), ("at", Vec3), ("axis", Vec3),
                ("limited", c.c_uint32), ("low", c.c_float), ("high", c.c_float)]


class Vertex(c.Structure):
    _fields_ = [("position", Vec3), ("normal", Vec3), ("color", Vec3), ("material", c.c_uint32)]


class Vec2(c.Structure):
    _fields_ = [("x", c.c_float), ("y", c.c_float)]


class Cell(c.Structure):
    _fields_ = [("height", c.c_float), ("cost", c.c_uint32)]


def declare(name, result, *arguments):
    """Without this ctypes would cut pointers and ids down to an int."""
    function = getattr(gly, name)
    function.restype, function.argtypes = result, list(arguments)
    return function


batch_new = declare("gly_batch_new", c.c_void_p)
batch_free = declare("gly_batch_free", None, c.c_void_p)
batch_mesh = declare("gly_batch_mesh", c.c_bool, c.c_void_p, c.POINTER(Vertex), c.c_size_t,
                     c.POINTER(c.c_uint32), c.c_size_t)
physics_new = declare("gly_physics_new", c.c_void_p, Vec3)
physics_free = declare("gly_physics_free", None, c.c_void_p)
physics_step = declare("gly_physics_step", c.c_bool, c.c_void_p, c.c_float)
body_def = declare("gly_body_def_default", BodyDef)
body_add = declare("gly_body_add", c.c_uint64, c.c_void_p, c.POINTER(BodyDef))
body_add_mesh = declare("gly_body_add_mesh", c.c_uint64, c.c_void_p, c.c_void_p)
body_transform = declare("gly_body_transform", c.c_bool, c.c_void_p, c.c_uint64,
                         c.POINTER(Vec3), c.POINTER(Quat))

joint_default = declare("gly_joint_default", Joint)
joint_add = declare("gly_joint_add", c.c_uint64, c.c_void_p, c.POINTER(Joint))
joint_position = declare("gly_joint_motor_position", c.c_bool, c.c_void_p, c.c_uint64, c.c_float, c.c_float)

cloth_def = declare("gly_cloth_def_default", ClothDef)
cloth_add = declare("gly_cloth_add", c.c_uint64, c.c_void_p, c.POINTER(ClothDef))
cloth_hold = declare("gly_cloth_hold", c.c_bool, c.c_void_p, c.c_uint64, c.c_uint32, c.c_uint32, c.c_uint64)
cloth_point = declare("gly_cloth_point", c.c_bool, c.c_void_p, c.c_uint64, c.c_uint32, c.c_uint32, c.POINTER(Vec3))

grid_new = declare("gly_grid_new", c.c_void_p, c.c_float)
grid_free = declare("gly_grid_free", None, c.c_void_p)
grid_set = declare("gly_grid_set", c.c_bool, c.c_void_p, c.c_int32, c.c_int32, c.c_size_t, c.c_size_t,
                   c.POINTER(Cell))
grid_find = declare("gly_grid_find", c.c_uint32, c.c_void_p, Vec2, Vec2, c.c_float, c.c_size_t,
                    c.POINTER(Vec3), c.c_size_t, c.POINTER(c.c_size_t))

FOUND = 1
BLOCK = 1
GROUND = 3
NO_BODY = 2**64 - 1

floor = batch_new()
up, grey = Vec3(0, 0, 1), Vec3(0.3, 0.3, 0.3)
corners = (Vertex * 4)(*(Vertex(Vec3(x, y, 0), up, grey, GROUND) for x, y in ((0, 0), (10, 0), (0, 10), (10, 10))))
assert batch_mesh(floor, corners, 4, (c.c_uint32 * 6)(0, 1, 2, 2, 1, 3), 6)

physics = physics_new(Vec3(0, 0, -9.81))
assert body_add_mesh(physics, floor) != NO_BODY
batch_free(floor)

ball = body_def()
ball.position = Vec3(5, 5, 3)
ball = body_add(physics, c.byref(ball))
assert ball != NO_BODY

cloth = cloth_def()
cloth.corner = Vec3(2, 2, 3)
cloth = cloth_add(physics, c.byref(cloth))
# Held in the air by both ends of its first row.
assert cloth_hold(physics, cloth, 0, 0, NO_BODY) and cloth_hold(physics, cloth, 15, 0, NO_BODY)
# A door, hung by its edge on the world and opened by a motor.
door = body_def()
door.shape, door.size, door.position = BLOCK, Vec3(0.5, 0.05, 1), Vec3(8.5, 8, 1)
door = body_add(physics, c.byref(door))
hinge = joint_default()
hinge.body, hinge.at = door, Vec3(8, 8, 1)
hinge = joint_add(physics, c.byref(hinge))
assert joint_position(physics, hinge, 1.5, 100)

for _ in range(180):
    assert physics_step(physics, 1 / 60)

at, turned = Vec3(), Quat()
assert body_transform(physics, ball, c.byref(at), c.byref(turned))
assert abs(at.z - 0.5) < 0.02, at.z

swung = Vec3()
assert body_transform(physics, door, c.byref(swung), c.byref(turned))
assert abs(swung.x - 8.035) < 0.05 and abs(swung.y - 8.5) < 0.05, (swung.x, swung.y)

hem = Vec3()
assert cloth_point(physics, cloth, 8, 15, c.byref(hem))
assert abs(hem.z - 2) < 0.2, hem.z

# A way round a wall that leaves the top row free.
grid = grid_new(1)
ground = (Cell * 100)(*(Cell(0, 0 if i % 10 == 5 and i < 90 else 1) for i in range(100)))
assert grid_set(grid, 0, 0, 10, 10, ground)
way, count = (Vec3 * 16)(), c.c_size_t()
assert grid_find(grid, Vec2(1.5, 1.5), Vec2(8.5, 1.5), 0, 1000, way, 16, c.byref(count)) == FOUND
assert 2 < count.value <= 16 and max(p.y for p in way) == 9.5, count.value
grid_free(grid)

# Bad input is refused with a line on stderr, never a crash.
assert body_add(physics, None) == NO_BODY
assert not physics_step(physics, float("nan"))
physics_free(physics)
print(f"the ball came to rest at height {at.z:.3f}")
