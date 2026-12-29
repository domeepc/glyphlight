#!/usr/bin/env python3
"""The network from Python, without a window: a host and a guest in one program meet, talk and part.

Build the library first (`cargo build`); give its path if it is elsewhere.
"""
import ctypes as c
import sys
import time
from pathlib import Path

NAME = {"win32": "glyphlight.dll", "darwin": "libglyphlight.dylib"}.get(sys.platform, "libglyphlight.so")
gly = c.CDLL(sys.argv[1] if len(sys.argv) > 1 else str(Path(__file__).parent.parent / "target" / "debug" / NAME))


class Event(c.Structure):
    _fields_ = [("kind", c.c_uint32), ("peer", c.c_uint32), ("why", c.c_uint32),
                ("bytes", c.POINTER(c.c_uint8)), ("len", c.c_size_t)]


def declare(name, result, *arguments):
    """Without this ctypes would cut pointers down to an int."""
    function = getattr(gly, name)
    function.restype, function.argtypes = result, list(arguments)
    return function


net_key = declare("gly_net_key", c.c_bool, c.c_char * 65)
net_host = declare("gly_net_host", c.c_void_p, c.c_uint16, c.c_char_p, c.c_uint64, c.c_uint32)
net_join = declare("gly_net_join", c.c_void_p, c.c_char_p, c.c_char_p, c.c_uint64, c.c_char_p, c.c_size_t)
net_free = declare("gly_net_free", None, c.c_void_p)
net_port = declare("gly_net_port", c.c_uint16, c.c_void_p)
net_update = declare("gly_net_update", c.c_bool, c.c_void_p)
net_next = declare("gly_net_next", c.c_bool, c.c_void_p, c.POINTER(Event))
net_send = declare("gly_net_send", c.c_bool, c.c_void_p, c.c_uint32, c.c_char_p, c.c_size_t, c.c_uint32)
net_flush = declare("gly_net_flush", c.c_bool, c.c_void_p)

JOINED, LEFT, MESSAGE = range(3)
ONCE, SURELY = range(2)
VERSION = 1

key = c.create_string_buffer(65)
assert net_key(key)
host = net_host(0, key.value, VERSION, 7)
guest = net_join(b"127.0.0.1:%d" % net_port(host), key.value, VERSION, b"Ann", 3)
assert host and guest


def wait(net):
    """The next thing that happens at one end, both being kept alive as a game does each frame."""
    event, until = Event(), time.monotonic() + 5
    while time.monotonic() < until:
        assert net_update(host) and net_update(guest)
        if net_next(net, c.byref(event)):
            return event.kind, event.peer, c.string_at(event.bytes, event.len) if event.len else b""
        assert net_flush(host) and net_flush(guest)
        time.sleep(0.005)
    raise SystemExit("nothing came")


assert wait(host) == (JOINED, 1, b"Ann")
assert wait(guest) == (JOINED, 0, b"")
assert net_send(host, 1, b"welcome", 7, SURELY)
assert wait(guest) == (MESSAGE, 0, b"welcome")

# Bad input is refused with a line on stderr, never a crash.
assert not net_send(host, 1, b"x" * 1201, 1201, ONCE)
assert not net_host(0, b"no key", VERSION, 7)

net_free(host)
host = net_host(0, key.value, VERSION, 7)
assert wait(guest) == (LEFT, 0, b"")
net_free(guest)
net_free(host)
print("they met, talked and parted")
