pub fn before_veil_and_later_registrations() -> mtg_core::game::Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Compare the frozen catalogue before subsequent registrations.
    for name in [
        "Clue Token",
        "Boseiju, Who Endures",
        "Blue Elemental Blast",
        "Brazen Borrower",
        "Chain Lightning",
        "Delver of Secrets",
        "Insectile Aberration",
        "Tormod's Crypt",
        "Veil of Summer",
        "Disenchant",
        "Eon Hub",
        "Fire Magic",
        "Grafdigger's Cage",
        "Invoke the Winds",
        "Lazotep Plating",
        "Meltdown",
        "Meditate",
        "Murktide Regent",
        "Notion Thief",
        "Null Rod",
        "Obstinate Familiar",
        "Pithing Needle",
        "Preordain",
        "Petty Theft",
        "Prismari Charm",
        "Pyroclasm",
        "Red Elemental Blast",
        "Rough // Tumble",
        "Rough",
        "Snow-Covered Island",
        "Snow-Covered Mountain",
        "Spirit of the Labyrinth",
        "Submerge",
        "Tamiyo, Inquisitive Student",
        "Tamiyo, Seasoned Scholar",
        "Time Walk",
        "Tumble",
        "Unable to Scream",
        "Urza's Bauble",
        "Volatile Stormdrake",
    ] {
        defs.remove(name).unwrap();
    }
    defs
}
