import json
from pathlib import Path
from typing import Any, cast

import pytest
from echo.bridge import from_json, to_json
from echo.runtime import encode_canonical
from echo.typed_api import from_value, to_value
from echo.types import ConceptRegistry, ObjectRef, RecordVersion

from nemu_irl.mapping import graph_ref, map_output
from nemu_irl.transport import BOOT

VECTORS = Path(__file__).parent / "vectors" / "irl-map"


def dto[T](cls: type[T], fields: dict[str, Any]) -> T:
    name = cls.__name__
    return cast(T, from_value(name, from_json(name, fields), BOOT))


@pytest.mark.parametrize("path", sorted(VECTORS.glob("*.json")), ids=lambda p: p.stem)
def test_shared_mapping_vector(path: Path) -> None:
    v = json.loads(path.read_text("utf-8"))
    args = (v["model_text"].encode(), v["text"], dto(RecordVersion, v["source"]),
            dto(ConceptRegistry, v["registry"]), dto(ObjectRef, v["registry_ref"]), BOOT)
    resource = dto(ObjectRef, v["irl_resource"])
    grant = dto(ObjectRef, v["irl_grant"])
    expected = v["expected"]
    if "error" in expected:
        with pytest.raises(ValueError, match=expected["error"]):
            map_output(*args, irl_resource=resource, irl_grant=grant)
        return
    graph = map_output(*args, irl_resource=resource, irl_grant=grant)
    assert encode_canonical("SemanticGraphV2", to_value(graph), BOOT).hex() == expected["canonical"]
    assert to_json("ObjectRef", to_value(graph_ref(graph, BOOT))) == expected["graph"]
