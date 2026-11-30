"""Deterministic mapping of located P0-08 nodes to registered graph operands."""
from __future__ import annotations

from typing import cast

from echo.runtime import SCHEMA, Limits, digest, encode_canonical
from echo.semantic_evidence import check_semantic_evidence
from echo.typed_api import to_value
from echo.types import (
    ActV2, ClaimModality, ClaimTimeKind, ClaimV2, ConceptLifecycle, ConceptRef,
    ConceptRegistry, Derivation, EpistemicType, ObjectRef, RecordVersion, RefV2,
    ResolutionState, RoleBinding, SemanticGraphV2, SemanticNodeKind, SourceLocation,
    SourceMetadataV2,
)

from .worker import Json, parse_output


def graph_ref(graph: SemanticGraphV2, limits: Limits) -> ObjectRef:
    name = type(graph).__name__
    value = to_value(graph)
    check_semantic_evidence(name, value, limits)
    return ObjectRef(1, bytes.fromhex(digest(name, value, limits)), SCHEMA["messages"][name]["tag"],
                     "1", len(encode_canonical(name, value, limits)))


def map_output(output: bytes, text: str, source: RecordVersion, registry: ConceptRegistry,
               registry_ref: ObjectRef, limits: Limits, *, producer: ObjectRef | None = None,
               validity: ObjectRef | None = None) -> SemanticGraphV2:
    wire, locations = parse_output(output, text, source, limits)
    nodes = cast(list[dict[str, Json]], wire["nodes"])
    if not nodes:
        raise ValueError("unresolved_source")
    graph = SemanticGraphV2(1, source.record_id, [], [], [], [], registry_ref)
    entries = {entry.concept_id: entry for entry in registry.entries}
    targets: dict[str, tuple[SemanticNodeKind, ConceptRef | None]] = {}

    def metadata(node: dict[str, Json]) -> SourceMetadataV2:
        if producer is None or validity is None:
            raise ValueError("missing_source_provenance")
        location = cast(SourceLocation, locations[str(node["id"])])
        epistemic = str(node["epistemicType"]).upper()
        return SourceMetadataV2(
            1, Derivation[str(node["derivation"]).upper()],
            EpistemicType["EPISTEMIC_UNKNOWN" if epistemic == "UNKNOWN" else epistemic],
            ResolutionState.EXISTING, str(node["representationVersion"]), [location],
            [source], [], producer, validity, None, None)

    for node in nodes:
        key = str(node["id"])
        if node["kind"] == "Ref" and str(node["mention"]) in entries:
            ref = ConceptRef(1, str(node["mention"]), registry.version)
            graph.references.append(RefV2(1, key, ref, metadata(node)))
            targets[key] = (SemanticNodeKind.SEM_NODE_REF, ref)
        elif node["kind"] == "Act" and node["actType"] in registry.interaction_kinds:
            graph.actions.append(ActV2(1, key, str(node["actType"]), metadata(node)))
            targets[key] = (SemanticNodeKind.SEM_NODE_ACT, None)

    for node in nodes:
        if node["kind"] != "Claim":
            continue
        predicate = entries.get(str(node["predicateLabel"]))
        if (predicate is None or predicate.lifecycle != ConceptLifecycle.CONCEPT_LIFE_STABLE
                or not predicate.allows_reported_text or node["modality"] != "reported"
                or node["time"] is not None):
            continue
        start, end = cast(list[int], node["sourceSpan"])
        if node["value"] != text[start:end]:
            continue
        signature = {role.role: role for role in predicate.roles}
        bindings: dict[str, RoleBinding] = {}
        for operand in cast(list[dict[str, str]], node["roles"]):
            role = signature.get(operand["role"])
            target = targets.get(operand["value"])
            if (role is None or role.role in bindings or target is None or target[0] != role.node_kind
                    or role.domain is not None and role.domain != target[1]):
                break
            bindings[role.role] = RoleBinding(1, role.role, operand["value"])
        else:
            if any(role.mandatory and role.role not in bindings for role in signature.values()):
                continue
            meta = metadata(node)
            graph.statements.append(ClaimV2(
                1, str(node["id"]), ConceptRef(1, predicate.concept_id, registry.version),
                list(bindings.values()), node["polarity"] == "positive", meta, meta.locations[0],
                ClaimModality.CLAIM_MODE_REPORTED, ClaimTimeKind.CLAIM_TIME_UNKNOWN, None))
    return graph
