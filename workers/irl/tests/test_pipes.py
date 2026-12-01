"""Both servers are byte-mode Win32 named pipes. Every peer and payload is synthetic."""
from __future__ import annotations

import ctypes
import json
import os
import struct
import subprocess
import sys
import uuid
from contextlib import ExitStack
from dataclasses import replace
from pathlib import Path
from threading import Timer
from typing import BinaryIO, cast

import pytest
from echo.runtime import SCHEMA, digest, encode_canonical
from echo.typed_api import to_value
from echo.types import (
    ConceptRegistry, FactProjection, FailureCode, FailureReason, IrlBorrow, IrlCall,
    IrlDispatch, IrlMaterial, IrlPipeAuth, IrlPipeBudget, IrlPipeFrame, IrlPipeLink as Link,
    IrlPipeOperation as Op, ObjectRef, QueryStatus, RecordVersion, RemoteAttemptStatus, UserText,
)
from test_mapping import VECTORS, dto

from nemu_irl.process import frame
from nemu_irl.transport import BOOT, raw_ref, read, write

pytestmark = pytest.mark.skipif(sys.platform != "win32", reason="requires real Windows named pipes")


def server(name: str) -> BinaryIO:
    if sys.platform != "win32":
        raise RuntimeError("Windows only")
    import msvcrt

    api = ctypes.windll.kernel32.CreateNamedPipeW
    api.restype = ctypes.c_void_p
    # Duplex, byte-mode, one connection; handles remain private to the test.
    handle = api(name, 3, 0, 1, 65536, 65536, 0, None)
    if handle == ctypes.c_void_p(-1).value:
        raise ctypes.WinError()
    fd = msvcrt.open_osfhandle(handle, os.O_BINARY | os.O_RDWR)
    return cast(BinaryIO, open(fd, "r+b", buffering=0))


def material(obj: object) -> IrlMaterial:
    name = type(obj).__name__
    value = to_value(obj)
    data = encode_canonical(name, value, BOOT)
    ref = ObjectRef(1, bytes.fromhex(digest(name, value, BOOT)), SCHEMA["messages"][name]["tag"],
                    obj.version if isinstance(obj, ConceptRegistry) else "1", len(data))
    return IrlMaterial(1, ref, data)


@pytest.mark.parametrize("case", [
    "serial", "empty", "unknown", "duplicate", "missing", "multibyte", "reported-claim", "malformed", "truncated", "not_sent",
    "sent_unknown", "failure", "cancel_before", "cancel_after", "oversize", "session",
    "request", "auth", "direction", "length", "digest", "object_budget", "output_budget",
])
def test_worker_with_windows_peers(case: str, tmp_path: Path) -> None:
    if sys.platform != "win32":
        pytest.skip("requires real Windows named pipes")
    shared_cases = {"empty", "unknown", "duplicate", "missing", "multibyte", "reported-claim"}
    name = case if case in shared_cases else "empty"
    vector = json.loads((VECTORS / f"{name}.json").read_text("utf-8"))
    text, registry = vector["text"], dto(ConceptRegistry, vector["registry"])
    materials = [material(UserText(1, text)),
                 material(FactProjection(1, "prefix", "v1", QueryStatus.OK, [], "v1", False)),
                 material(registry)]
    if case in {"length", "digest"}:
        first = materials[0]
        ref = (replace(first.object, byte_length=len(first.data) + 1) if case == "length"
               else replace(first.object, digest=bytes(32)))
        materials[0] = replace(first, object=ref)
    loans = [IrlBorrow(1, str(i), m.object) for i, m in enumerate(materials)]
    target = replace(dto(RecordVersion, vector["source"]), content=loans[0].object)
    dispatch = IrlDispatch(1, target, *loans)
    params, disclosure = b'{"temperature":0}\n', b'{"purpose":"fixture-irl"}\n'
    (tmp_path / "params").write_bytes(params)
    (tmp_path / "permit").write_bytes(disclosure)
    profile = tmp_path / "profile.json"
    profile.write_text(json.dumps(dict(provider="fixture", requested_model="synthetic",
                                       parameters="params", disclosure="permit")), "utf-8")
    prefix = "\\\\.\\pipe\\irl-test-" + uuid.uuid4().hex
    core_name, bridge_name = prefix + "-core", prefix + "-bridge"
    auth = (IrlPipeAuth(1, 1, "core", Link.IRL_CORE_WORKER, b"a" * 32),
            IrlPipeAuth(1, 1, "bridge", Link.IRL_WORKER_BRIDGE, b"b" * 32))
    budget = IrlPipeBudget(1, "test", 65536, 1 if case == "object_budget" else 65536,
                           1 if case == "output_budget" else 65536)
    call = IrlCall(1, 1, "core", "request")
    child = replace(call, session_id="bridge")
    with ExitStack() as stack:
        core, bridge = (stack.enter_context(server(name)) for name in (core_name, bridge_name))
        env = dict(os.environ, PYTHONPATH=os.pathsep.join(str(Path(__file__).resolve().parents[1] / d)
                                                          for d in ("src", "generated")))
        proc = stack.enter_context(subprocess.Popen(
            [sys.executable, "-m", "nemu_irl", "--core-pipe", core_name, "--bridge-pipe", bridge_name,
             "--profile", str(profile)], stdin=subprocess.PIPE, stderr=subprocess.PIPE,
            stdout=subprocess.DEVNULL, env=env))
        stack.callback(proc.kill)
        # Harness-only deadlock guard. A worker waiting for input has no inference deadline.
        timer = Timer(20, proc.kill)
        timer.start()
        stack.callback(timer.cancel)
        assert proc.stdin and proc.stderr
        resource = dto(ObjectRef, vector["irl_resource"])
        grant = dto(ObjectRef, vector["irl_grant"])
        for message in (*auth, budget, resource, grant):
            write(cast(BinaryIO, proc.stdin), message, BOOT)
        proc.stdin.close()
        import msvcrt
        for pipe, expected in zip((core, bridge), auth, strict=True):
            handle = ctypes.c_void_p(msvcrt.get_osfhandle(pipe.fileno()))
            if not ctypes.windll.kernel32.ConnectNamedPipe(handle, None):
                assert ctypes.windll.kernel32.GetLastError() == 535  # ERROR_PIPE_CONNECTED
            assert read(pipe, IrlPipeAuth, BOOT) == expected
            credential = b"x" * 32 if case == "auth" and pipe == bridge else expected.launch_credential
            write(pipe, replace(expected, launch_credential=credential), BOOT)

        if case == "oversize":
            core.write(struct.pack("<I", budget.frame_bytes + 1))
        elif case != "auth":
            opening = replace(frame(call, Op.IRL_DISPATCH), dispatch=dispatch)
            if case == "session":
                opening = replace(opening, call=child)
            if case == "direction":
                opening = frame(call, Op.IRL_CANCEL_EFFECTIVE)
            write(core, opening, BOOT)

        def rejected() -> None:
            assert proc.wait(10) != 0 and proc.stderr is not None
            assert proc.stderr.read().strip() in {
                b"authentication", b"object_digest", b"frame_budget", b"object_length",
                b"dispatch", b"core_call", b"object_budget", b"output_budget"}
            assert bridge.read(1) == b""

        if case in {"session", "direction", "auth", "oversize", "object_budget"}:
            rejected()
            return
        for loan, obj in zip(loans, materials, strict=True):
            assert read(core, IrlPipeFrame, BOOT) == replace(frame(call, Op.IRL_FETCH), borrow=loan)
            if case == "cancel_before":
                write(core, frame(call, Op.IRL_CANCEL_REQUEST), BOOT)
                assert read(core, IrlPipeFrame, BOOT) == frame(call, Op.IRL_CANCEL_EFFECTIVE)
                return
            reply_call = replace(call, request_id="other") if case == "request" else call
            write(core, replace(frame(reply_call, Op.IRL_MATERIAL), borrow=loan, material=obj), BOOT)
            if case in {"request", "digest", "length"}:
                rejected()
                return
        sent = read(bridge, IrlPipeFrame, BOOT)
        assert sent.operation == Op.IRL_DELEGATE and sent.call == child and sent.delegation
        d = sent.delegation
        assert (d.link, d.parent, d.inputs) == (Link.IRL_WORKER_BRIDGE, call, materials[:2])
        assert (d.parameters, d.disclosure) == (raw_ref(params), raw_ref(disclosure))
        assert (d.provider, d.requested_model) == ("fixture", "synthetic")
        raw = b"{" if case == "malformed" else vector["model_text"].encode()
        output = IrlMaterial(1, raw_ref(raw), raw)
        success = replace(frame(child, Op.IRL_OUTPUT), output=output)
        reason = FailureReason(1, FailureCode.IRL_FAILED, None)
        outcomes = {
            "truncated": replace(frame(child, Op.IRL_TRUNCATED), output=output),
            "not_sent": replace(frame(child, Op.IRL_NOT_SENT), reason=reason,
                                remote_status=RemoteAttemptStatus.REMOTE_ATTEMPT_NOT_SENT),
            "sent_unknown": replace(frame(child, Op.IRL_SENT_UNKNOWN), reason=reason,
                                    sent_request=raw_ref(b"actual request")),
            "failure": replace(frame(child, Op.IRL_FAILURE), reason=reason),
        }
        if case == "cancel_after":
            write(core, frame(call, Op.IRL_CANCEL_REQUEST), BOOT)
            assert read(bridge, IrlPipeFrame, BOOT) == frame(child, Op.IRL_CANCEL_REQUEST)
            write(bridge, frame(child, Op.IRL_CANCEL_EFFECTIVE), BOOT)
            write(bridge, success, BOOT)
            assert read(core, IrlPipeFrame, BOOT) == frame(call, Op.IRL_CANCEL_EFFECTIVE)
            assert proc.wait(10) != 0
            assert core.read(1) == b""
            return
        write(bridge, outcomes.get(case, success), BOOT)
        if case == "output_budget":
            rejected()
            return
        result = read(core, IrlPipeFrame, BOOT)
        if case in outcomes:
            assert result == replace(outcomes[case], call=call)
        elif case in {"malformed", "missing", "duplicate"}:
            assert result == replace(frame(call, Op.IRL_FAILURE), reason=reason)
        else:
            expected_graph = dto(ObjectRef, vector["expected"]["graph"])
            assert result == replace(frame(call, Op.IRL_CANDIDATE), output=output, graph=expected_graph)
        if case == "serial":
            second = replace(call, request_id="next")
            write(core, replace(frame(second, Op.IRL_DISPATCH), dispatch=dispatch), BOOT)
            for loan, obj in zip(loans, materials, strict=True):
                assert read(core, IrlPipeFrame, BOOT) == replace(frame(second, Op.IRL_FETCH), borrow=loan)
                write(core, replace(frame(second, Op.IRL_MATERIAL), borrow=loan, material=obj), BOOT)
            delegated = read(bridge, IrlPipeFrame, BOOT)
            assert delegated.delegation and delegated.delegation.parent == second
            write(bridge, replace(success, call=replace(child, request_id="next")), BOOT)
            assert read(core, IrlPipeFrame, BOOT) == replace(result, call=second)


@pytest.mark.parametrize("case", [
    "invalid_budget", "missing_profile", "wrong_link", "missing_resource", "invalid_resource",
    "missing_grant", "invalid_grant", "mismatched_grant",
])
def test_startup_fails_before_opening_any_pipe(case: str, tmp_path: Path) -> None:
    import io

    from echo.runtime import encode_protobuf

    source = io.BytesIO()
    core = IrlPipeAuth(1, 1, "synthetic", Link.IRL_CORE_WORKER, bytes(32))
    write(source, core, BOOT)
    write(source, replace(core, link=core.link if case == "wrong_link" else Link.IRL_WORKER_BRIDGE), BOOT)
    budget = IrlPipeBudget(1, "test", 65536, 1, 1)
    data = encode_protobuf("IrlPipeBudget", to_value(budget), BOOT)
    if case == "invalid_budget":
        # A valid protobuf with an absent required frame_bytes.
        data = data.replace(bytes.fromhex("18808004"), b"")
    source.write(struct.pack("<I", len(data)) + data)
    resource = raw_ref(b"synthetic interpreter")
    grant = raw_ref(b"synthetic grant")
    profile = tmp_path / "profile.json"
    if case == "mismatched_grant":
        (tmp_path / "disclosure").write_bytes(b"another grant")
        profile.write_text(json.dumps(dict(provider="fixture", requested_model="fixture",
                                           parameters="disclosure", disclosure="disclosure")), "utf-8")
    if case != "missing_resource":
        write(source, budget if case == "invalid_resource" else resource, BOOT)
        if case != "missing_grant":
            write(source, budget if case == "invalid_grant" else grant, BOOT)
    result = subprocess.run([sys.executable, "-m", "nemu_irl", "--core-pipe", "unused-core",
                             "--bridge-pipe", "unused-bridge", "--profile", str(profile)],
                            input=source.getvalue(), capture_output=True, timeout=10)
    expected = {"invalid_budget": b"startup", "missing_profile": b"profile", "wrong_link": b"auth_link",
                "mismatched_grant": b"irl_grant"}
    assert result.returncode != 0 and result.stderr.strip() == expected.get(case, b"startup")
