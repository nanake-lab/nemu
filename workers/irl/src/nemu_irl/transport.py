"""Length-prefixed generated messages on the two authenticated local links."""
from __future__ import annotations

import ctypes
import hashlib
import hmac
import re
import sys
from dataclasses import replace
from typing import BinaryIO, cast

from echo.runtime import SCHEMA, Limits, decode_canonical, decode_protobuf, digest, encode_protobuf
from echo.semantic_evidence import check_semantic_evidence
from echo.typed_api import from_value, to_value
from echo.types import IrlMaterial, IrlPipeAuth, IrlPipeFrame, ObjectRef

# Gateway-style bounded bootstrap before the per-call byte settings are available.
BOOT = Limits(65536, 4096, 32)
RAW = "nemu.storage.raw-bytes-v1"


class ProtocolError(Exception):
    pass


def require(condition: bool, code: str) -> None:
    if not condition:
        raise ProtocolError(code)


def local_pipe(path: str) -> str:
    prefix = "\\\\.\\pipe\\"
    name = path.removeprefix(prefix)
    require(re.fullmatch(r"[\w.-]+", name) is not None and name not in {".", ".."}, "pipe_name")
    return prefix + name


def available(stream: BinaryIO) -> int:
    if sys.platform != "win32":
        raise ProtocolError("windows_required")
    import msvcrt

    count = ctypes.c_ulong()
    handle = ctypes.c_void_p(msvcrt.get_osfhandle(stream.fileno()))
    require(bool(ctypes.windll.kernel32.PeekNamedPipe(handle, None, 0, None,
                                                     ctypes.byref(count), None)), "pipe_closed")
    return count.value


def exact(stream: BinaryIO, size: int) -> bytes:
    result = bytearray()
    while len(result) < size:
        part = stream.read(size - len(result))
        if not part:
            raise EOFError
        result.extend(part)
    return bytes(result)


def read[T](stream: BinaryIO, cls: type[T], limits: Limits) -> T:
    size = int.from_bytes(exact(stream, 4), "little")
    require(0 < size <= limits.max_bytes, "frame_budget")
    value = decode_protobuf(cls.__name__, exact(stream, size), limits)
    return cast(T, from_value(cls.__name__, value, limits))


class FrameReader:
    """Incremental reads let core cancellation proceed during a partial bridge reply."""
    def __init__(self, pipe: BinaryIO, limits: Limits) -> None:
        self.pipe = pipe
        self.limits = limits
        self.partial = bytearray()
        self.body_size = 0

    def poll(self) -> IrlPipeFrame | None:
        remaining = available(self.pipe)
        while remaining:
            needed = (self.body_size or 4) - len(self.partial)
            chunk = self.pipe.read(min(needed, remaining))
            if not chunk:
                raise EOFError
            self.partial.extend(chunk)
            remaining -= len(chunk)
            if len(chunk) < needed:
                return None
            if self.body_size:
                value = decode_protobuf("IrlPipeFrame", bytes(self.partial), self.limits)
                self.partial.clear()
                self.body_size = 0
                return cast(IrlPipeFrame, from_value("IrlPipeFrame", value, self.limits))
            self.body_size = int.from_bytes(self.partial, "little")
            self.partial.clear()
            require(0 < self.body_size <= self.limits.max_bytes, "frame_budget")
        return None


def write(stream: BinaryIO, message: object, limits: Limits) -> None:
    payload = encode_protobuf(type(message).__name__, to_value(message), limits)
    require(0 < len(payload) <= limits.max_bytes, "frame_budget")
    frame = memoryview(len(payload).to_bytes(4, "little") + payload)
    while frame:
        sent = stream.write(frame)
        require(sent > 0, "pipe_write")
        frame = frame[sent:]
    stream.flush()


def authenticate(stream: BinaryIO, expected: IrlPipeAuth, limits: Limits) -> None:
    write(stream, expected, limits)
    peer = read(stream, IrlPipeAuth, limits)
    require(hmac.compare_digest(expected.launch_credential, peer.launch_credential)
            and replace(peer, launch_credential=b"") == replace(expected, launch_credential=b""),
            "authentication")


def raw_ref(data: bytes) -> ObjectRef:
    return ObjectRef(1, hashlib.sha256(data).digest(), RAW, "1", len(data))


def unpack(material: IrlMaterial, permitted: tuple[type, ...], limits: Limits) -> object:
    ref = material.object
    require(len(material.data) == ref.byte_length <= limits.max_bytes, "object_length")
    for cls in permitted:
        name = cls.__name__
        if ref.object_type == SCHEMA["messages"][name]["tag"]:
            val = decode_canonical(name, material.data, limits)
            require(ref.digest == bytes.fromhex(digest(name, val, limits)), "object_digest")
            check_semantic_evidence(name, val, limits)
            return from_value(name, val, limits)
    raise ProtocolError("object_type")
