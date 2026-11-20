#!/usr/bin/env python3
"""Check the CARD18 redirected draw loss and retain exact terminal differences."""

import argparse
from itertools import combinations
import json
from pathlib import Path

from compare import BAUBLE, SEATS, check, differences, load

ENGINES = ("rust", "forge", "xmage")
CASE = "redirect-empty-destination"
THIEF = "Notion Thief"
BOWMASTERS = "Orcish Bowmasters"


def require(actual, expected, path):
    check(actual == expected, f"unexpected {path}: {differences(expected, actual, path)}")


def expected_points(caster, recipient):
    def board(battlefield, *, sacrificed=0, armies=(), life=20, library=(), hand=()):
        return {
            "life": life, "library": list(library), "hand": list(hand), "exile": [],
            "battlefield": [f"{name}|false" for name in sorted(battlefield)],
            "graveyard": [BAUBLE] * sacrificed, "armies": list(armies),
        }

    def point(own, other, stack, *, upkeep=False):
        return {
            "turn": 2 if upkeep else 1, "active": recipient if upkeep else caster,
            "step": "Upkeep" if upkeep else "PrecombatMain",
            "players": {caster: own, recipient: other}, "stack": stack,
        }

    def entry(source, kind, **kwargs):
        return {"source": source, "kind": kind, "controller": caster, **kwargs}

    sacrificed_one = board([BAUBLE, BOWMASTERS], sacrificed=1)
    sacrificed_two = board([BOWMASTERS], sacrificed=2)
    with_army = board([BOWMASTERS, "Orc Army Token"], sacrificed=2, armies=[1])
    recipient_cards = [THIEF, BOWMASTERS]
    has_mountain = board(recipient_cards, library=["Mountain"])
    drew_mountain = board(recipient_cards, hand=["Mountain"])
    damaged = board(recipient_cards, life=19, hand=["Mountain"])
    first, second = (entry(i, "draw") for i in (1, 2))
    observer = entry(BOWMASTERS, "observer", target=recipient)
    before_loss = point(with_army, damaged, [], upkeep=True)
    return {
        "initial": point(board([BAUBLE, BAUBLE, BOWMASTERS]), has_mountain, []),
        "activation_1": point(sacrificed_one, has_mountain, [entry(1, "look", target=recipient)]),
        "look_finished_1": point(sacrificed_one, has_mountain, []),
        "activation_2": point(sacrificed_two, has_mountain, [entry(2, "look", target=recipient)]),
        "look_finished_2": point(sacrificed_two, has_mountain, []),
        "upkeep_start": point(sacrificed_two, has_mountain, [first, second], upkeep=True),
        "after_draw_1": point(sacrificed_two, drew_mountain, [first, observer], upkeep=True),
        "after_observer_1": point(with_army, damaged, [first], upkeep=True),
    }, before_loss


def validate(engine, trace, caster, recipient, pre_loss, before_loss):
    require(trace["caster"], caster, "/caster")
    require(trace["looks"], [
        {"actor": caster, "owner": recipient, "source": i, "card": "Mountain"} for i in (1, 2)
    ], "/looks")
    require(trace["replacements"], [], "/replacements")
    ordering = trace["ordering"]
    check(isinstance(ordering, dict), "missing ordering prompt")
    ordering = {**ordering, "offered": sorted(ordering["offered"])}
    require(ordering, {"actor": caster, "offered": [1, 2], "bottom_to_top": [1, 2]}, "/ordering")
    targets = [{**target, "offered_players": sorted(target["offered_players"])}
               for target in trace["targets"]]
    require(targets, [{
        "actor": caster, "source": BOWMASTERS, "offered_players": list(SEATS), "target": recipient,
    }], "/targets")

    points = trace["points"]
    terminal = points["terminal"]
    require({key: value for key, value in points.items() if key != "terminal"}, pre_loss, "/points")
    diagnostics = trace["diagnostics"]
    if engine == "rust":
        require(diagnostics["loss_draw_flags"], [seat == recipient for seat in SEATS], "/loss_draw_flags")
        require(diagnostics["decision_actor"], None, "/decision_actor")
    else:
        require(diagnostics["game_over"], True, "/game_over")
        require(diagnostics["before_loss"], before_loss, "/before_loss")
    if engine == "forge":
        require(diagnostics["forced_replacement_callbacks"], [
            {"turn": 2, "step": "Upkeep", "actor": caster, "source": THIEF, "bauble": i} for i in (2, 1)
        ], "/forced_replacement_callbacks")
        require(diagnostics["draws_this_turn"], {caster: 0, recipient: 1}, "/draws_this_turn")
        require(diagnostics["loss_reason"], "Milled", "/loss_reason")
        require(diagnostics["end_reason"], "AllOpponentsLost", "/end_reason")
    if engine == "xmage":
        require(diagnostics["pending"], {
            "initial": [], "activation_1": [], "look_finished_1": [1], "activation_2": [1],
            "look_finished_2": [1, 2], "upkeep_start": [], "after_draw_1": [], "after_observer_1": [],
        }, "/pending")
        require(diagnostics["drawn_events"], [{"card": "Mountain", "player": recipient}], "/drawn_events")
        require(diagnostics["redirected_attempts"], [
            {"bauble": 2, "recipient": recipient, "requested": 1, "drawn": 1, "empty_draw": False},
            {"bauble": 1, "recipient": recipient, "requested": 1, "drawn": 0, "empty_draw": True},
        ], "/redirected_attempts")
        require(diagnostics["loser_has_left"], True, "/loser_has_left")

    expected_terminal = {**before_loss, "winner": caster}
    if engine == "xmage":
        players = before_loss["players"]
        expected_terminal["players"] = {
            **players, recipient: {**players[recipient], "hand": []},
        }
    require(terminal, expected_terminal, "/terminal")
    return terminal


def compare(directories):
    report = {}
    for caster, recipient in (SEATS, SEATS[::-1]):
        pre_loss, before_loss = expected_points(caster, recipient)
        terminals = {}
        for engine in ENGINES:
            try:
                trace = load(directories[engine], f"{CASE}-{caster}")
                terminals[engine] = validate(engine, trace, caster, recipient, pre_loss, before_loss)
            except (KeyError, ValueError) as error:
                raise ValueError(f"{caster} / {engine}: {error}") from error
        report[caster] = {
            "exact_pre_loss_priority_checkpoints": sorted(pre_loss),
            "last_successful_draw": {"bauble": 2, "recipient": recipient, "card": "Mountain"},
            "observer": {"controller": caster, "target": recipient, "damage": 1, "army_counters": [1]},
            "failed_draw": {"bauble": 1, "recipient": recipient},
            "terminal": {key: value for key, value in terminals["rust"].items() if key != "players"},
            "terminal_differences": {
                f"{left}/{right}": differences(terminals[left], terminals[right], "/points/terminal")
                for left, right in combinations(ENGINES, 2)
            },
        }
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ENGINES:
        parser.add_argument(engine, type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--expected", type=Path)
    args = parser.parse_args()
    try:
        report = compare({engine: getattr(args, engine) for engine in ENGINES})
        projection = (json.dumps(report, indent=2, sort_keys=True) + "\n").encode()
        if args.expected:
            check(projection == args.expected.read_bytes(), "retained comparison changed")
        args.output.write_bytes(projection)
    except (OSError, ValueError) as error:
        raise SystemExit(str(error)) from error
    for caster, result in report.items():
        print(f"{caster}: {len(result['exact_pre_loss_priority_checkpoints'])} exact pre-loss checkpoints, "
              f"{result['failed_draw']['recipient']} loses in turn 2 upkeep")


if __name__ == "__main__":
    main()
