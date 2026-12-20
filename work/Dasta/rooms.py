"""In-memory tables for one asynchronous worker, with private per-player views."""
import secrets
import time
from dataclasses import dataclass, field

from game import Game
from identity import Player

ALPHABET = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"
MAX_PLAYERS = 4
GAMES = {"bura": "Bura", "krit": "6 krit"}


class Problem(ValueError):
    """A short message that can safely be shown to players."""


@dataclass
class Room:
    code: str
    mode: str
    solo: bool
    players: list[Player] = field(default_factory=list)
    game: Game | None = None
    rev: int = 0
    changed: float = field(default_factory=time.monotonic)
    note: str = ""

    def seat(self, player: Player) -> int:
        for index, seated in enumerate(self.players):
            if seated.uid == player.uid:
                return index
        raise Problem("Avval stolga qo‘shiling.")

    def update(self) -> None:
        self.rev += 1
        self.changed = time.monotonic()

    def join(self, player: Player) -> None:
        if any(p.uid == player.uid for p in self.players):
            return
        if self.solo or self.game:
            raise Problem("O‘yin boshlangan. Yangi stol oching.")
        if len(self.players) >= MAX_PLAYERS:
            raise Problem("Stol to‘lgan. Yangi stol oching.")
        self.players.append(player)
        self.update()

    def start(self, player: Player) -> None:
        if self.seat(player) != 0:
            raise Problem("O‘yinni stol egasi boshlaydi.")
        if len(self.players) < 2:
            raise Problem("Kamida ikki o‘yinchi kerak.")
        if self.game and not self.game.over:
            raise Problem("O‘yin allaqachon boshlangan.")
        self.game = Game(self.mode, len(self.players))
        self.note = ""
        self.update()

    def play(self, player: Player, rev: int, move: dict) -> None:
        index = self.seat(player)
        g = self.game
        if not g or g.over or rev != self.rev:
            raise Problem("Stol yangilandi. Yangi holatni tekshiring.")
        if g.turn != index:
            raise Problem("Raqibning navbatini kuting.")
        if move not in g.options():
            raise Problem("Bu yurish mumkin emas.")
        g.play(move)
        self.update()

    def tick(self, now: float) -> None:
        g = self.game
        if self.solo and g and not g.over and g.turn == 1 and now - self.changed >= 1.15:
            g.play(g.choose())
            self.update()

    def view(self, player: Player) -> dict:
        me = self.seat(player)
        g = self.game
        result = {
            "code": self.code, "mode": self.mode, "solo": self.solo,
            "rev": self.rev, "me": me, "note": self.note,
            "stage": ("over" if g.over else "play") if g else "waiting",
            "players": [{
                "name": p.name,
                "count": len(g.hands[i]) if g else 0,
                "points": g.points[i] if g else 0,
            } for i, p in enumerate(self.players)],
        }
        if g:
            result.update(
                hand=self.game.hands[me][:], stock=len(g.deck), trump=g.trump,
                table=g.table, last=g.last, turn=g.turn, phase=g.phase,
                winner=g.winner, reason=g.reason, leader=g.leader,
                options=g.options() if not g.over and g.turn == me else [],
            )
        return result


class Tables:
    def __init__(self) -> None:
        self.rooms: dict[str, Room] = {}

    def sweep(self, now: float) -> None:
        for code, r in list(self.rooms.items()):
            if now - r.changed > (7200 if r.game else 3600):
                del self.rooms[code]

    def create(self, mode: str, player: Player | None = None, solo: bool = False) -> Room:
        if not isinstance(mode, str) or mode not in GAMES or (solo and not player):
            raise Problem("O‘yinni tanlang.")
        if len(self.rooms) >= 3000:
            raise Problem("Stollar band. Birozdan keyin urinib ko‘ring.")
        while True:
            code = "".join(secrets.choice(ALPHABET) for _ in range(8))
            if code not in self.rooms:
                break
        room = Room(code, mode, solo)
        if player:
            room.players.append(player)
            if solo:
                room.players.append(Player("bot", "Dasta bot"))
                room.start(player)
        self.rooms[code] = room
        return room

    def get(self, code: str) -> Room:
        if not isinstance(code,str) or code.upper() not in self.rooms:
            raise Problem("Stol topilmadi yoki muddati tugagan.")
        return self.rooms[code.upper()]

    def leave(self, room: Room, player: Player) -> None:
        index = room.seat(player)
        if room.solo or len(room.players) == 1:
            del self.rooms[room.code]
            return
        room.game = None
        room.note = f"{room.players.pop(index).name} stoldan chiqdi."
        room.update()
