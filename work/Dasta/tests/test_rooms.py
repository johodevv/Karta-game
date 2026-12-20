import time

import pytest

from identity import Player
from rooms import Tables, Problem

a = Player("1", "Aziz")
b = Player("2", "Botir")
c = Player("3", "C")


def test_lobby_and_seat_permissions():
    tables = Tables()
    r = tables.create("bura", a)
    assert r.view(a)["stage"] == "waiting"
    with pytest.raises(Problem):
        r.start(a)
    with pytest.raises(Problem):
        r.view(b)
    r.join(b)
    r.join(b)
    assert len(r.players) == 2
    with pytest.raises(Problem):
        r.start(b)
    r.start(a)
    with pytest.raises(Problem):
        r.join(c)
    r.join(a)
    va, vb = r.view(a), r.view(b)
    assert va["hand"] == r.game.hands[0]
    assert vb["hand"] == r.game.hands[1]
    assert set(va["hand"]).isdisjoint(vb["hand"])
    assert "hands" not in va and "deck" not in va
    assert all("uid" not in p for p in va["players"])


def test_only_current_player_and_fresh_revision():
    r = Tables().create("bura", a)
    r.join(b)
    r.start(a)
    while r.game.over:
        r.start(a)
    current = r.game.turn
    active = r.players[current]
    other = r.players[1-current]
    v = r.view(active)
    assert not r.view(other)["options"]
    with pytest.raises(Problem):
        r.play(other, v["rev"], v["options"][0])
    with pytest.raises(Problem):
        r.play(active, v["rev"]-1, v["options"][0])
    with pytest.raises(Problem):
        r.play(active, v["rev"], {"kind":"play","cards":["FAKE"]})
    r.play(active, v["rev"], v["options"][0])
    assert r.rev > v["rev"]


def test_solo_bot_and_exit():
    tables = Tables()
    r = tables.create("bura", a, True)
    assert len(r.players) == 2
    assert r.view(a)["solo"]
    while r.game.over:
        r.start(a)
    while not r.game.over and r.game.turn == 0:
        v = r.view(a)
        r.play(a,v["rev"],v["options"][0])
    if not r.game.over:
        rev = r.rev
        r.tick(time.monotonic()+2)
        assert rev < r.rev
    tables.leave(r, a)
    with pytest.raises(Problem):
        tables.get(r.code)


def test_group_empty_lobby_host_changes_and_cleanup():
    tables = Tables()
    r = tables.create("bura")
    r.join(a)
    r.join(b)
    tables.leave(r,a)
    assert r.players == [b]
    r.join(a)
    r.start(b)
    tables.leave(r,a)
    assert r.view(b)["stage"] == "waiting"
    tables.sweep(time.monotonic()+86400)
    with pytest.raises(Problem):
        tables.get(r.code)


def test_validate_table_input():
    tables = Tables()
    for val in ["", None, [], "xyz"]:
        with pytest.raises(Problem):
            tables.create(val)
        with pytest.raises(Problem):
            tables.get(val)
