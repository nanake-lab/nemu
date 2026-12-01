"""Single active core dispatch; the core and bridge retain separate call identities."""
from __future__ import annotations

import json
from dataclasses import dataclass, replace
from pathlib import Path
from time import sleep
from typing import BinaryIO, cast

from echo.types import (
    ConceptRegistry, FactProjection, FailureCode, FailureReason, IrlCall, IrlDelegation,
    IrlDispatch, IrlMaterial, IrlPipeAuth, IrlPipeBudget, IrlPipeFrame, IrlPipeLink,
    IrlPipeOperation as Op, ObjectRef, UserText, UserUtterance,
)

from .mapping import graph_ref, map_output
from .transport import BOOT, FrameReader, available, raw_ref, read, require, unpack, write


@dataclass(frozen=True)
class Profile:
    provider: str
    model: str
    parameters: ObjectRef
    disclosure: ObjectRef

    @classmethod
    def load(cls, path: Path) -> Profile:
        info = json.loads(path.read_bytes())
        fields = [info[k] for k in ("provider", "requested_model", "parameters", "disclosure")]
        require(all(isinstance(s, str) and s for s in fields), "profile")
        return cls(fields[0], fields[1], raw_ref((path.parent / fields[2]).read_bytes()),
                   raw_ref((path.parent / fields[3]).read_bytes()))


def frame(call: IrlCall, op: Op) -> IrlPipeFrame:
    return IrlPipeFrame(1, call, op, None, None, None, None, None, None, None, None, None)


class Session:
    def __init__(self, core: BinaryIO, bridge: BinaryIO, auth: tuple[IrlPipeAuth, IrlPipeAuth],
                 budget: IrlPipeBudget, profile: Profile, irl_resource: ObjectRef, irl_grant: ObjectRef) -> None:
        self.core, self.bridge = core, bridge
        self.core_id, self.bridge_id = (item.session_id for item in auth)
        self.irl_resource = irl_resource
        self.irl_grant = irl_grant
        self.profile = profile
        self.budget = budget
        self.limits = replace(BOOT, max_bytes=budget.frame_bytes)

        self.readers = (FrameReader(core, self.limits), FrameReader(bridge, self.limits))

    def next(self) -> tuple[bool, IrlPipeFrame]:
        # Synchronous Windows pipe handles serialize read/write. Select a readable
        # link before reading so an idle read cannot lock out its outgoing frame.
        while True:
            for index, reader in enumerate(self.readers):
                item = reader.poll()
                if item is not None:
                    return index == 0, item
            sleep(0.01)  # Avoid spinning when both peers are idle. No call deadline.

    def run(self) -> None:
        while True:
            core, opening = self.next()
            require(core and opening.call.session_id == self.core_id and
                    opening.operation == Op.IRL_DISPATCH, "dispatch")
            assert opening.dispatch is not None  # Enforced by the generated discriminator.
            self.execute(opening.call, opening.dispatch)

    def execute(self, call: IrlCall, dispatch: IrlDispatch) -> None:
        loans = (dispatch.payload, dispatch.facts, dispatch.registry)
        require(dispatch.target.content == dispatch.payload.object, "target")
        require(sum(loan.object.byte_length for loan in loans) <= self.budget.object_bytes,
                "object_budget")
        materials: list[IrlMaterial] = []
        objects = []
        classes = ((UserText, UserUtterance), (FactProjection,), (ConceptRegistry,))
        for loan, allowed in zip(loans, classes, strict=True):
            write(self.core, replace(frame(call, Op.IRL_FETCH), borrow=loan), self.limits)
            core, reply = self.next()
            require(core and reply.call == call, "core_call")
            if reply.operation == Op.IRL_CANCEL_REQUEST:
                write(self.core, frame(call, Op.IRL_CANCEL_EFFECTIVE), self.limits)
                return
            material = reply.material
            require(reply.operation == Op.IRL_MATERIAL and reply.borrow == loan and
                    material is not None and material.object == loan.object, "material")
            assert material is not None
            objects.append(unpack(material, allowed, self.limits))
            materials.append(material)

        registry = cast(ConceptRegistry, objects[2])
        require(dispatch.registry.object.resource_version == registry.version, "registry_version")
        require(not (available(self.bridge) or self.readers[1].partial or self.readers[1].body_size), "early_bridge_operation")
        if available(self.core):
            pending = read(self.core, IrlPipeFrame, self.limits)
            require(pending.call == call and pending.operation == Op.IRL_CANCEL_REQUEST, "core_operation")
            write(self.core, frame(call, Op.IRL_CANCEL_EFFECTIVE), self.limits)
            return
        child = replace(call, session_id=self.bridge_id)
        p = self.profile
        delegation = IrlDelegation(1, IrlPipeLink.IRL_WORKER_BRIDGE, call, materials[:2],
                                   p.parameters, p.provider, p.model, p.disclosure, None, None)
        write(self.bridge, replace(frame(child, Op.IRL_DELEGATE), delegation=delegation), self.limits)
        cancelling = False
        while True:
            core, reply = self.next()
            if core:
                require(reply.call == call and reply.operation == Op.IRL_CANCEL_REQUEST
                        and not cancelling, "core_operation")
                write(self.bridge, frame(child, Op.IRL_CANCEL_REQUEST), self.limits)
                cancelling = True
                continue
            require(reply.call == child, "bridge_call")
            require(reply.operation in {Op.IRL_OUTPUT, Op.IRL_FAILURE, Op.IRL_NOT_SENT,
                    Op.IRL_TRUNCATED, Op.IRL_SENT_UNKNOWN, Op.IRL_CANCEL_EFFECTIVE}, "bridge_operation")
            require(reply.operation != Op.IRL_CANCEL_EFFECTIVE or cancelling, "unexpected_cancel")
            break
        output = reply.output
        if output is not None:
            require(len(output.data) <= self.budget.output_bytes, "output_budget")
            require(output.object == raw_ref(output.data), "output_object")
        if reply.operation == Op.IRL_OUTPUT:
            assert output is not None
            try:
                graph = map_output(output.data, cast(UserText | UserUtterance, objects[0]).text,
                                   dispatch.target, registry,
                                   dispatch.registry.object, self.limits, irl_resource=self.irl_resource,
                                   irl_grant=self.irl_grant)
                reply = replace(frame(call, Op.IRL_CANDIDATE), graph=graph_ref(graph, self.limits),
                                output=output)
            except Exception:
                reply = replace(frame(call, Op.IRL_FAILURE),
                                reason=FailureReason(1, FailureCode.IRL_FAILED, None))
        write(self.core, replace(reply, call=call), self.limits)
