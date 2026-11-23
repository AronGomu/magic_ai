use mtg_cards::{cantrip_family, registration::*};
use mtg_core::game::{Definition, Definitions, Mana};

#[path = "../../mtg-runner/tests/common/historical_catalogue.rs"]
mod historical_catalogue;

fn family(id: &str, names: &[&str]) -> DefinitionFamily {
    DefinitionFamily::new(
        id,
        names
            .iter()
            .map(|name| ((*name).into(), Definition::BasicLand { mana: Mana::Blue })),
    )
    .unwrap()
}

#[test]
fn ordering_is_independent_of_family_and_entry_input_order() {
    let a = family("a", &["Z", "A"]);
    let reversed = family("a", &["A", "Z"]);
    let b = family("b", &["M"]);
    let mut first = Definitions::default();
    let mut second = Definitions::default();
    register_families(&mut first, &[&b, &a]).unwrap();
    register_families(&mut second, &[&reversed, &b]).unwrap();
    assert_eq!(first, second);
    assert_eq!(
        serde_json::to_vec(&first).unwrap(),
        serde_json::to_vec(&second).unwrap()
    );
    assert_eq!(
        first.keys().map(String::as_str).collect::<Vec<_>>(),
        ["A", "M", "Z"]
    );
    assert_eq!(a.id(), "a");
    assert_eq!(
        a.definitions()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["A", "Z"]
    );
}

#[test]
fn duplicate_entries_ids_and_cross_family_names_are_rejected() {
    let entries =
        ["Z", "Z", "A", "A"].map(|name| (name.into(), Definition::BasicLand { mana: Mana::Red }));
    assert_eq!(
        DefinitionFamily::new("bad", entries).unwrap_err(),
        RegistrationError::DuplicateCard("A".into())
    );
    let a = family("a", &["A"]);
    let same_id = family("a", &["B"]);
    let overlap = family("b", &["A"]);
    let valid = family("0", &["New"]);
    for families in [vec![&valid, &a, &same_id], vec![&overlap, &valid, &a]] {
        let mut destination = mtg_cards::turn_scenario_definitions();
        let before = destination.clone();
        assert!(register_families(&mut destination, &families).is_err());
        assert_eq!(destination, before);
    }
    let mut destination = Definitions::default();
    assert_eq!(
        register_families(&mut destination, &[&a, &same_id]),
        Err(RegistrationError::DuplicateFamily("a".into()))
    );
    assert_eq!(
        register_families(&mut destination, &[&overlap, &a]),
        Err(RegistrationError::DuplicateCard("A".into()))
    );
    register_families(&mut destination, &[&a]).unwrap();
    let before = destination.clone();
    assert_eq!(
        register_families(&mut destination, &[&valid, &a]),
        Err(RegistrationError::DuplicateCard("A".into()))
    );
    assert_eq!(destination, before);
}

#[test]
fn existing_auxiliary_metadata_survives_both_success_and_collision() {
    let mut destination = mtg_cards::turn_scenario_definitions();
    let before = destination.clone();
    let collision = family("collision", &["Pashalik Mons"]);
    assert!(register_families(&mut destination, &[&collision]).is_err());
    assert_eq!(destination, before);
    register_families(&mut destination, &[&family("new", &["New"])]).unwrap();
    destination.remove("New");
    assert_eq!(destination, before);
}

#[test]
fn representative_family_reassembles_exact_legacy_content_without_promoting_admission() {
    let legacy = mtg_cards::turn_scenario_definitions();
    let mut composed = legacy.clone();
    for (name, definition) in cantrip_family().definitions() {
        assert_eq!(&legacy[name], definition);
        composed.remove(name).unwrap();
    }
    register_families(&mut composed, &[cantrip_family()]).unwrap();
    assert_eq!(composed, legacy); // Includes all auxiliary metadata and naming catalogue.
    assert_eq!(
        serde_json::to_vec(&composed).unwrap(),
        serde_json::to_vec(&legacy).unwrap()
    );
    assert!(register_families(&mut composed, &[cantrip_family()]).is_err());
    for card in ["Brainstorm", "Consider", "Ponder", "Preordain", "Stock Up"] {
        let deck = mtg_cards::Deck::parse(&format!("56 Island\n4 {card}")).unwrap();
        assert!(
            deck.validate_for_play(&mtg_cards::Catalog::default())
                .is_err()
        );
    }
}

#[test]
fn complete_metadata_families_preserve_value_bytes_and_nameable_union() {
    let source = mtg_cards::turn_scenario_definitions();
    let full = DefinitionFamily::from_definitions("complete", source.clone()).unwrap();
    let mut destination = Definitions::default();
    register_families(&mut destination, &[&full]).unwrap();
    assert_eq!(destination, source);
    assert_eq!(
        serde_json::to_vec(&destination).unwrap(),
        serde_json::to_vec(&source).unwrap()
    );
    let mut naming = Definitions::default();
    naming.set_nameable_cards(["Independent name".into()]);
    let naming = DefinitionFamily::from_definitions("naming", naming).unwrap();
    register_families(&mut destination, &[&naming]).unwrap();
    assert!(destination.can_name_card("Independent name"));
    for name in source.nameable_cards() {
        assert!(destination.can_name_card(name));
    }
    let before = destination.clone();
    assert!(register_families(&mut destination, &[&full]).is_err());
    assert_eq!(destination, before);
}

#[test]
fn orphan_metadata_is_rejected_instead_of_overwriting_other_families() {
    for field in ["legendary", "snow"] {
        let mut raw = serde_json::to_value(Definitions::default()).unwrap();
        raw[field] = serde_json::json!(["Missing"]);
        let invalid: Definitions = serde_json::from_value(raw).unwrap();
        assert_eq!(
            DefinitionFamily::from_definitions("bad", invalid).unwrap_err(),
            RegistrationError::InvalidMetadata("Missing".into())
        );
    }
}

#[test]
fn printed_snow_round_trips_and_follows_the_registered_definition() {
    let turns = mtg_cards::turn_scenario_definitions();
    let legacy = mtg_cards::damage_scenario_definitions();
    let defs: Definitions = serde_json::from_slice(&serde_json::to_vec(&turns).unwrap()).unwrap();
    assert_eq!(defs, turns);
    for (name, plain, mana) in [
        ("Snow-Covered Island", "Island", Mana::Blue),
        ("Snow-Covered Mountain", "Mountain", Mana::Red),
        ("Snow-Covered Swamp", "Swamp", Mana::Black),
        ("Snow-Covered Forest", "Forest", Mana::Green),
        ("Snow-Covered Plains", "Plains", Mana::White),
        ("Snow-Covered Wastes", "Wastes", Mana::Colorless),
    ] {
        assert_eq!(defs[name], Definition::BasicLand { mana });
        assert!(defs.is_snow(name));
        assert!(!defs.is_snow(plain));
        assert!(!legacy.contains_key(name));

        let mut replaced = defs.clone();
        replaced.insert(name.into(), defs[plain].clone());
        assert!(!replaced.is_snow(name));

        let mut retained = defs.clone();
        retained.retain(|card, _| card != name);
        assert!(!retained.is_snow(name));
    }
}

#[test]
fn contracted_catalogues_preserve_accepted_p02b_bytes() {
    use sha2::{Digest, Sha256};

    // Accepted P02B full serialization, including every auxiliary metadata field.
    // Source identity changes independently; these are content hashes only.
    for (definitions, expected) in [
        (
            historical_catalogue::before_veil_and_later_registrations(),
            "c41a79d689af229b521e21555cb23c16ae1d8c1fc7f57c91639282fd791a02f3",
        ),
        (
            mtg_cards::damage_scenario_definitions(),
            "31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78",
        ),
    ] {
        let bytes = serde_json::to_vec(&definitions).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(bytes)), expected);
    }
}

#[test]
fn contracted_turn_composition_excludes_damage_fixtures_and_preserves_naming() {
    let turns = mtg_cards::turn_scenario_definitions();
    let damage = mtg_cards::damage_scenario_definitions();
    assert_eq!(turns.len(), 296);
    assert!(turns.contains_key("Veil of Summer"));
    assert!(turns["Mystic Sanctuary"].is_nonbasic_land());
    assert_eq!(
        turns.nameable_cards().collect::<Vec<_>>(),
        mtg_cards::nameable_card_names()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    for (name, definition) in damage.iter() {
        if matches!(definition, Definition::CreatureFixture { .. }) {
            assert!(!matches!(
                turns.get(name),
                Some(Definition::CreatureFixture { .. })
            ));
        } else {
            assert_eq!(turns.get(name), Some(definition));
        }
    }
    for card in [
        "Barrowgoyf",
        "Bilbo, Thief in the Night",
        "Bitter Triumph",
        "Blood Moon",
        "Bloodchief's Thirst",
        "Boseiju, Who Endures",
        "Bojuka Bog",
        "Otawara, Soaring City",
        "Opposition Agent",
        "Liliana's Defeat",
        "Stern Scolding",
        "Ashiok, Dream Render",
        "Dark Ritual",
        "Cabal Ritual",
        "Personal Tutor",
        "Enlightened Tutor",
        "Unmask",
        "Spell Snare",
        "Thought Scour",
        "Swan Song",
        "Ashes to Ashes",
        "Supreme Verdict",
        "Ruination",
        "Breeding Pool",
        "Blood Crypt",
        "Sacred Foundry",
        "Godless Shrine",
        "Hallowed Fountain",
        "Tranquil Thicket",
        "Sheltered Thicket",
        "Xander's Lounge",
        "Zagoth Triome",
        "Pest Control",
        "Chart a Course",
        "Minor Misstep",
        "Izzet Charm",
        "Rip Apart",
        "Nature's Claim",
        "Exorcise",
        "Unearth",
        "Reanimate",
        "Hooting Mandrills",
        "Abrupt Decay",
        "Vault of Whispers",
        "Seat of the Synod",
        "Great Furnace",
        "Elvish Visionary",
        "Sear",
        "Stony Silence",
        "Collector Ouphe",
        "Sphere of Resistance",
        "Thorn of Amethyst",
        "Defense Grid",
        "Tune the Narrative",
        "Celestial Purge",
        "Path to Exile",
        "Erode",
        "Assassin's Trophy",
        "Witch Enchanter",
        "Boggart Trawler",
        "Boggart Bog",
        "Infernal Contract",
        "Sudden Impact",
        "Weather the Storm",
        "Empty the Warrens",
        "Grapeshot",
        "Tendrils of Agony",
        "Elemental Eruption",
        "Choke",
        "Back to Basics",
        "Basalt Monolith",
        "Grim Monolith",
        "Narset, Parter of Veils",
        "Mistrise Village",
        "Mox Opal",
        "Dragon Elemental",
        "Witch-Blessed Meadow",
        "Thalia, Guardian of Thraben",
        "Wastes",
        "Snow-Covered Wastes",
        "Snow-Covered Plains",
        "Snow-Covered Forest",
        "Blue Elemental Blast",
        "Brotherhood's End",
        "Brazen Borrower",
        "Chain Lightning",
        "Chandra, Chill of Compliance",
        "Counterbalance",
        "Cursed Totem",
        "Damping Sphere",
        "Dark Matter Manipulator",
        "Delver of Secrets",
        "Dread of Night",
        "Dress Down",
        "Drown in the Loch",
        "Dryad Arbor",
        "Duress",
        "Feed the Swarm",
        "Flare of Malice",
        "Ghost Vacuum",
        "Glistening Deluge",
        "Harbinger of the Seas",
        "Hogaak, Arisen Necropolis",
        "Hurkyl's Recall",
        "Mockingbird",
        "Moonshadow",
        "Nethergoyf",
        "Nihil Spellbomb",
        "Once Upon a Time",
        "Sheoldred's Edict",
        "Shoot the Sheriff",
        "Snuff Out",
        "Toxic Deluge",
        "Unlicensed Hearse",
        "Tormod's Crypt",
        "Fracturing Gust",
        "Dauthi Voidwalker",
        "Stitcher's Supplier",
        "Zulaport Cutthroat",
        "Disenchant",
        "Dismember",
        "Long Goodbye",
        "Mystical Dispute",
        "Sudden Edict",
        "Eon Hub",
        "Engineered Explosives",
        "Ethereal Forager",
        "Fire Magic",
        "Flusterstorm",
        "Grafdigger's Cage",
        "Hexing Squelcher",
        "Invoke the Winds",
        "Kaito, Bane of Nightmares",
        "Karn, Argent Defender",
        "Lazotep Plating",
        "Meltdown",
        "Meditate",
        "Murktide Regent",
        "Notion Thief",
        "Null Rod",
        "Obstinate Familiar",
        "Pithing Needle",
        "Powder Keg",
        "Prismatic Vista",
        "Ratchet Bomb",
        "Sphere of Annihilation",
        "Preordain",
        "Prismari Charm",
        "Red Elemental Blast",
        "Reverent Silence",
        "Silent Gravestone",
        "Snapcaster Mage",
        "Soul-Guide Lantern",
        "Spell Pierce",
        "Spirit of the Labyrinth",
        "Steam Vents",
        "Strategic Betrayal",
        "Submerge",
        "Time Walk",
        "Urza's Bauble",
        "Volatile Stormdrake",
        "Watery Grave",
    ] {
        assert!(turns.contains_key(card));
        let deck = mtg_cards::Deck::parse(&format!("56 Island\n4 {card}")).unwrap();
        assert!(
            deck.validate_for_play(&mtg_cards::Catalog::default())
                .is_err()
        );
    }
}
