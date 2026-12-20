import hashlib
import hmac
import json
import time
from urllib.parse import urlencode

import pytest

from identity import IdentityError, authenticate

TOKEN = "123:dummy"


def signed(age=0, user=None):
    fields = {
        "user": json.dumps(user or {"id": 15, "first_name": "Ali <3"}),
        "auth_date": str(int(time.time()) - age),
        "start_param": "join_ABC123",
        "signature": "abc",
    }
    message = "\n".join(f"{k}={fields[k]}" for k in sorted(fields))
    key = hmac.new(b"WebAppData", TOKEN.encode(), hashlib.sha256).digest()
    fields["hash"] = hmac.new(key, message.encode(), hashlib.sha256).hexdigest()
    return urlencode(fields)


def test_signed_init_data():
    player = authenticate(signed(), TOKEN)
    assert player.uid == "15"
    assert player.name == "Ali <3"


@pytest.mark.parametrize("raw", [
    "", "demo:ali", signed(86401), signed(-120), signed().replace("Ali", "Vali"),
    signed() + "&user=88", signed(user={"id": "fake"}), "hash=♠", "a=x" * 5000,
])
def test_refuse_invalid_data(raw):
    with pytest.raises(IdentityError):
        authenticate(raw, TOKEN)


def test_demo_is_separate():
    assert authenticate("demo:1234567890abcdef", "").uid.startswith("demo:")
    with pytest.raises(IdentityError):
        authenticate("demo:?", "")
