"""THE EVENT CARDS' SAVES, READER ROWS AND RELEASES, through the Python API, on the 16.635 (the shipped default) and the
17.456 table.

- A Goblin Rocket Silo becomes GoblinRocketSilo1 and GoblinRocketSilo2 on a clock; `Battle.load` refused every save
  from its play until its last change (240 of 330 ticks) as an inconsistent snapshot. Every save now loads and runs on.
- The Super Elite Archer's charm (SuperEliteArcherCharm SwitchTeam, BuffTime 4000) holds a crown tower on the other side
  for 80 ticks. The tower's uid followed the side it fought for, so it read red's own uid-2 namesake (two rows of one
  uid), its `tower_slot` read -1 and `Battle.load` refused the save as a board entity outside the catalogue. It now
  keeps its uid and slot; only its `team` column changes. Every crown tower's shot in `progress_json` names it by that
  uid, the shots a charmed tower makes for the other side too (they named the other side's namesake). While the charm
  holds, the tower's row and the other side's own tower of its slot share `team` and `tower_slot` (docs/api.md: key
  crown towers by uid), and its hit points stay in its own side's player row `tower_hp`.
- BarbarianLauncherProjectile SpawnCharacter='Barbarian', SpawnCharacterDeployTime=200: each shot puts a Barbarian down.
- GoblinPartyHut DeathSpawnCharacter2='GoblinBrawler', DeathSpawnCount2=1: its death leaves a GoblinBrawler beside its 3
  SpearGoblin.

crates/royalesim/tests/event_robustness.rs pins the same scenes in Rust, with the ring's points. The charm scene here
goes red under its plants uid_from_current_team, tower_check_by_current_team, tower_slot_by_current_team and
firer_uid_from_current_team.
"""

from __future__ import annotations

import json
from collections import Counter

import pytest

FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie"]
W = 8  # ticks a loaded battle is held against the unsaved one


def battle(client, card, spawns, start=100):
    """A battle on the client's table (None: the shipped 16.635 default), both decks `card` and FILL at level 11, from
    tick `start`, with `spawns` = [(name, team, x, y, hp)] in milli-tiles standing. Returns (battle, ids, sub)."""
    royalesim = pytest.importorskip("royalesim")
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    sub = royalesim.SUBTILE_PER_MILLITILE
    deck = [ids[n] for n in [card, *FILL]]
    units = [(n, t, x * sub, y * sub, hp, 11, 0) for n, t, x, y, hp in spawns]
    b.reset(3, [deck, deck], 0, start, [10000, 10000], None, [], unit_spawns=units)
    return b, ids, sub


def rows(b):
    import royalesim

    ents = json.loads(b.state_json(extra=False))["entities"]
    return [dict(zip(royalesim.ENTITY_FIELDS, e, strict=True)) for e in ents]


def runs_on(client, card, blobs, hashes):
    """Each (k, blob) loads into a fresh battle of the same cards to hashes[k] and runs W ticks hash for hash."""
    loader, _, _ = battle(client, card, [])
    for k, blob in blobs:
        loader.load(blob)
        assert loader.state_hash() == hashes[k], f"the save after record {k} loads to another hash"
        for j in range(1, min(W, len(hashes) - 1 - k) + 1):
            loader.step([], 1)
            assert loader.state_hash() == hashes[k + j], f"the battle loaded after record {k} parts {j} ticks on"


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_goblin_rocket_silo_saved_on_any_tick_of_its_chain_loads_and_runs_on(client):
    b, _, _ = battle(client, "GoblinRocketSilo", [("GoblinRocketSilo", 0, 14500, 11500, -1)])
    types = json.loads(b.unit_types_json())
    hashes, blobs, names = [], [], []
    for k in range(280):
        b.step([], 1)
        hashes.append(b.state_hash())
        blobs.append((k, b.save()))
        names.append(
            next(
                (
                    types[e["unit_type"]]
                    for e in rows(b)
                    if e["team"] == 0 and types[e["unit_type"]].startswith("GoblinRocketSilo")
                ),
                None,
            )
        )
    # Record k is the battle k + 1 ticks after the reset made the silo: it changes on its creation + 124 and + 240 and
    # is gone on + 259 (tests/goblin_rocket_silo.rs, measured on client 15.535.29).
    first = {}
    for k, name in enumerate(names):
        first.setdefault(name, k)
    assert first == {"GoblinRocketSilo": 0, "GoblinRocketSilo1": 123, "GoblinRocketSilo2": 239, None: 258}, (
        f"the scene: the chain {first}"
    )
    runs_on(client, "GoblinRocketSilo", blobs[: first[None] + 1], hashes)


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_charmed_crown_tower_keeps_its_uid_and_slot_and_its_battle_loads(client):
    import royalesim

    b, _, sub = battle(client, "SuperEliteArcher", [("SuperEliteArcher", 0, 14500, 17500, -1)])
    tower = next(e for e in rows(b) if (e["x"], e["y"]) == (14500 * sub, 25500 * sub))
    assert (tower["team"], tower["card_id"]) == (1, -1), "the scene: red's right princess tower"
    uid, slot = tower["uid"], tower["tower_slot"]
    # every crown tower's uid, home side and point before any charm
    crowns = {e["uid"]: (e["team"], e["x"], e["y"]) for e in rows(b) if e["tower_slot"] >= 0}
    red_at = {(x // sub, y // sub): u for u, (team, x, y) in crowns.items() if team == 1}
    king, left = red_at[(9000, 29000)], red_at[(3500, 25500)]
    mate = next(e["uid"] for e in rows(b) if (e["team"], e["tower_slot"]) == (0, slot))  # blue's own tower of its slot
    hashes, blobs, charmed, shots = [], [], [], {}
    for k in range(260):
        b.step([], 1)
        hashes.append(b.state_hash())
        s = json.loads(b.state_json(extra=False))
        es = [dict(zip(royalesim.ENTITY_FIELDS, e, strict=True)) for e in s["entities"]]
        dup = [u for u, c in Counter(e["uid"] for e in es).items() if c > 1]
        assert not dup, f"record {k}: two live rows share uid {dup}"
        [t] = [e for e in es if e["uid"] == uid]
        assert ((t["x"], t["y"]), t["tower_slot"], t["card_id"]) == ((14500 * sub, 25500 * sub), slot, -1), (
            f"record {k}: {t}"
        )
        # its hit points stay in red's player row, at its own slot
        players = {p["team"]: p for p in s["players"]}
        assert players[1]["tower_hp"][slot] == t["hp"], f"record {k}: red's tower_hp {players[1]['tower_hp']}"
        # A crown tower's shot (PROJECTILE_FIELDS firer_card_id -1), first seen on the tick it was made beside the
        # tower that made it (300 from a princess tower's centre, 1100 from the king's; the towers stand 5000 and more
        # apart), names that tower's uid as its firer in progress_json, a charmed tower's shot too.
        sides = {e["uid"]: e["team"] for e in es}
        listed = json.loads(b.progress_json())["projectiles"]
        for row, shot in zip(s["projectiles"], listed, strict=True):
            if row[7] != -1:
                continue
            if shot["uid"] not in shots:
                by = min(crowns, key=lambda u: (crowns[u][1] - row[1]) ** 2 + (crowns[u][2] - row[2]) ** 2)
                assert (crowns[by][1] - row[1]) ** 2 + (crowns[by][2] - row[2]) ** 2 <= (1500 * sub) ** 2, (
                    f"record {k}: the scene: a crown tower shot far from every tower {row}"
                )
                shots[shot["uid"]] = (by, sides[by] != crowns[by][0])
            assert shot["firer_uid"] == shots[shot["uid"]][0], f"record {k}: a crown tower's shot {shot} {row}"
        if t["team"] == 0:
            charmed.append(k)
            blobs.append((k, b.save()))
            # the charmed tower's row and blue's own tower of its slot share (team, tower_slot): no key for a tower
            same = sorted(e["uid"] for e in es if (e["team"], e["tower_slot"]) == (0, slot))
            assert same == sorted([mate, uid]), f"record {k}: the rows reading team 0 and tower_slot {slot}"
        else:
            assert t["team"] == 1, f"record {k}: {t}"
    assert charmed[:80] == list(range(charmed[0], charmed[0] + 80)), "the first charm holds 80 ticks"
    assert len(charmed) == 80 or charmed[80] > charmed[0] + 80, "the first charm ends after 80 ticks"
    # The scene: the shots named while their tower was charmed, the right tower's 7 at red's king in its two charms,
    # red's king's 1 at the Archer on the tick her arrow charms the king (its Attack ran first, on red's side), and the
    # left tower's 1 once the next arrow charms it.
    assert Counter(by for by, while_charmed in shots.values() if while_charmed) == {king: 1, uid: 7, left: 1}
    runs_on(client, "SuperEliteArcher", blobs, hashes)


@pytest.mark.parametrize("client", [None, "17.456"])
def test_every_barbarian_launcher_shot_puts_one_barbarian_down(client):
    b, ids, sub = battle(
        client,
        "BarbarianLauncher",
        [("BarbarianLauncher", 0, 9500, 10500, -1), ("Elixir Collector", 1, 9500, 20500, -1)],
    )
    types = json.loads(b.unit_types_json())
    seen = {e["uid"] for e in rows(b)}
    landed, new = [], []
    for _ in range(300):
        before = [p for p in json.loads(b.state_json())["projectiles"] if p[7] == ids["BarbarianLauncher"]]
        b.step([], 1)
        s = json.loads(b.state_json())
        after = [p for p in s["projectiles"] if p[7] == ids["BarbarianLauncher"]]
        if len(after) < len(before):
            landed.append(s["tick"])
        for e in rows(b):
            if e["uid"] not in seen:
                seen.add(e["uid"])
                new.append(
                    (
                        s["tick"],
                        types[e["unit_type"]],
                        e["team"],
                        e["x"] // sub,
                        e["y"] // sub,
                        e["hp"],
                        e["level"],
                        e["card_id"],
                    )
                )
    assert [u for u in new if u[2] == 0] == [
        (t, "Barbarian", 0, 9500, 20350, 716, 11, ids["BarbarianLauncher"]) for t in landed
    ]
    assert len(landed) == 3, f"the scene: the Launcher's shots that landed {landed}"


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_goblin_party_hut_leaves_its_goblin_brawler(client):
    b, ids, sub = battle(
        client, "GoblinPartyHut", [("GoblinPartyHut", 0, 9000, 10000, 5), ("MiniPekka", 1, 9000, 11800, -1)], start=0
    )
    types = json.loads(b.unit_types_json())
    seen = {e["uid"] for e in rows(b)}
    new = []
    for _ in range(40):
        b.step([], 1)
        for e in rows(b):
            if e["uid"] not in seen:
                seen.add(e["uid"])
                new.append((types[e["unit_type"]], e["x"] - 9000 * sub, e["y"] - 10000 * sub, e["level"], e["card_id"]))
    r, d, hut = 1500 * sub, 19080, ids["GoblinPartyHut"]
    assert new == [
        ("SpearGoblin", -r, 0, 11, hut),
        ("SpearGoblin", 0, -r, 11, hut),
        ("SpearGoblin", r, 0, 11, hut),
        ("GoblinBrawler", d, d, 11, hut),
        ("Goblin_Stab", 0, 0, 11, hut),
        ("Goblin_Stab", 0, 0, 11, hut),
        ("Goblin_Stab", 0, 0, 11, hut),
    ]
