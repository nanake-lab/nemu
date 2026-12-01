"""Host-launched IRL worker."""
from __future__ import annotations

import argparse
import sys
from dataclasses import replace
from pathlib import Path

from echo.types import IrlPipeAuth, IrlPipeBudget, IrlPipeLink, ObjectRef

from .process import Profile, Session
from .transport import BOOT, ProtocolError, authenticate, local_pipe, read, require


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--core-pipe", required=True)
    parser.add_argument("--bridge-pipe", required=True)
    parser.add_argument("--profile", type=Path, required=True)
    args = parser.parse_args()
    code = "startup"
    try:
        core_auth = read(sys.stdin.buffer, IrlPipeAuth, BOOT)
        bridge_auth = read(sys.stdin.buffer, IrlPipeAuth, BOOT)
        budget = read(sys.stdin.buffer, IrlPipeBudget, BOOT)
        require(core_auth.link == IrlPipeLink.IRL_CORE_WORKER and
                bridge_auth.link == IrlPipeLink.IRL_WORKER_BRIDGE, "auth_link")
        irl_resource = read(sys.stdin.buffer, ObjectRef, BOOT)
        irl_grant = read(sys.stdin.buffer, ObjectRef, BOOT)
        code = "profile"
        profile = Profile.load(args.profile)
        require(irl_grant == profile.disclosure, "irl_grant")
        left, right = local_pipe(args.core_pipe), local_pipe(args.bridge_pipe)
        require(left.casefold() != right.casefold(), "pipe_name")
        limits = replace(BOOT, max_bytes=budget.frame_bytes)
        code = "authentication"
        with open(left, "r+b", buffering=0) as core, open(right, "r+b", buffering=0) as bridge:
            authenticate(core, core_auth, limits)
            authenticate(bridge, bridge_auth, limits)
            code = "protocol"
            Session(core, bridge, (core_auth, bridge_auth), budget, profile, irl_resource, irl_grant).run()
    except ProtocolError as exc:
        code = str(exc)
    except Exception:
        pass
    print(code, file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
