"""Verify Telegram initData on the server. Demo identities are local only."""
import hmac
import json
import re
import time
from dataclasses import dataclass
from urllib.parse import parse_qsl


@dataclass(frozen=True)
class Player:
    uid: str
    name: str


class IdentityError(ValueError):
    pass


def authenticate(raw: str, token: str) -> Player:
    if not token:
        if re.fullmatch(r"demo:[a-f0-9]{16}", raw):
            return Player(raw, "Mehmon " + raw[-4:].upper())
        raise IdentityError

    if not raw or len(raw) > 8192:
        raise IdentityError
    try:
        pairs = parse_qsl(raw, keep_blank_values=True, strict_parsing=True, max_num_fields=40)
        data = dict(pairs)
        if len(data) != len(pairs):
            raise IdentityError
        signature = data.pop("hash")
        check = "\n".join(f"{k}={data[k]}" for k in sorted(data))
        key = hmac.digest(b"WebAppData", token.encode(), "sha256")
        expected = hmac.digest(key, check.encode(), "sha256").hex()
        if not hmac.compare_digest(expected, signature):
            raise IdentityError
        if not -60 <= time.time() - int(data["auth_date"]) <= 86400:
            raise IdentityError
        user = json.loads(data["user"])
        if type(user["id"]) is not int or user["id"] <= 0:
            raise IdentityError
        name = " ".join(str(user.get("first_name", "")).split())[:32]
        return Player(str(user["id"]), name or "O‘yinchi")
    except (KeyError, TypeError, ValueError, RecursionError) as exc:
        raise IdentityError from exc
