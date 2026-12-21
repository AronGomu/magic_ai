//! Inert observations shared with the baseline harness. No match or command endpoint.
use mtg_core::{
    Player, PublicObject, Zone,
    game::{Combat, View},
};
use serde_json::{from_value, json};

pub(in crate::client) fn card(id: u64, name: &str, owner: Player, zone: Zone) -> PublicObject {
    from_value(json!({
        "id": id, "card": name, "owner": owner, "controller": owner, "zone": zone,
        "tapped": false, "token": false, "class_level": 0
    }))
    .unwrap()
}

pub(in crate::client) fn board(actor: Player) -> View {
    let other = actor.opponent();
    // Use the same serialized defaults as the transport for unused rules fields.
    from_value(json!({
        "state": {
            "actor": actor, "priority": actor, "life": [20, 20],
            "hand_sizes": [3, 3], "library_sizes": [54, 54],
            "own_hand": [
                card(1, "Twin Currents", actor, Zone::Hand),
                card(2, "River Ward", actor, Zone::Hand),
                card(3, "Island", actor, Zone::Hand)
            ],
            "public_objects": [
                card(4, "Cliff Sentry", other, Zone::Battlefield),
                card(5, "River Scout", actor, Zone::Battlefield),
                card(6, "Island", actor, Zone::Battlefield)
            ]
        },
        "creatures": [
            {"object": 4, "power": 3, "toughness": 3, "damage": 0},
            {"object": 5, "power": 2, "toughness": 2, "damage": 0}
        ],
        "mana": ([[0; 6]; 2]), "delayed_triggers": [], "stack": [], "progress": "Active",
        "turn": {
            "number": 4, "active": actor, "step": "PrecombatMain", "spells_cast": [0, 0],
            "lands_played": 0, "combat": Combat::default()
        }
    }))
    .unwrap()
}
