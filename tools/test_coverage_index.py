"""Coverage dimensions and archive preservation must not silently imply qualification."""
import copy
import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import index_coverage_reconcile as index
from audit_coverage_reconcile import build, registrations
from check_coverage_deck_admission import catalog
from verify_coverage_reconcile import read


class CoverageIndexTests(unittest.TestCase):
    def test_archive_resolution_retains_every_logical_entry_and_fails_closed(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root/'current').write_text('changed')
            (root/'original').write_text('old')
            digest = index.digest(root/'original')
            with patch.object(index, 'ROOT', root):
                rows = index.preserve({'current': digest, 'original': digest}, {digest: ['original']})
                self.assertEqual(set(rows), {'current', 'original'})
                self.assertEqual(rows['current'], {'path': 'original', 'sha256': digest})
                with self.assertRaises(AssertionError):
                    index.preserve({'current': digest}, {})
                (root/'original').write_text('tampered')
                with self.assertRaises(AssertionError):
                    index.preserve({'current': digest}, {digest: ['original']})

    def test_definition_membership_review_and_qualification_are_independent(self):
        report = build()
        self.assertEqual(report, build())
        self.assertEqual(report['counts']['turn_definitions'], 293)
        # Pin the exact live catalogue membership, independently of historical receipts.
        registered = sorted(r['name'] for r in report['cards'] if r['definition_registered'])
        self.assertEqual(hashlib.sha256(json.dumps(registered, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest(),
                         'a924af67efb711866276940c8aa24344cebdbee479969554060e2c2f2175d27b')
        for module in ('damage_family', 'cantrip_family', 'graveyard_lands_family',
                       'spells_tokens_family', 'interaction_family', 'combat_family',
                       'delver_family', 'brazen_borrower_family', 'chandra_family', 'bilbo_family',
                       'engineered_explosives_family', 'ethereal_forager_family', 'soul_guide_lantern_family',
                       'kaito_family', 'veil_family'):
            self.assertIn(f'crates/mtg-cards/src/{module}.rs', report['inputs'])

        self.assertEqual(report['counts']['reviews'], 68)
        cards = {r['name']: r for r in report['cards']}
        strix = cards['Baleful Strix']
        self.assertTrue(strix['definition_registered'])
        self.assertEqual(strix['oracle_id'], '37688720-03de-4eca-a82d-a0afe8d58adc')
        self.assertEqual(strix['bulk_oracle_matches'], [strix['oracle_id']])
        self.assertFalse(strix['whole_card_or_deck_certified'])
        hunt = cards['End of the Hunt']
        self.assertTrue(hunt['definition_registered'])
        self.assertEqual(hunt['oracle_id'], '74b8182e-54be-444a-97b1-84fc5fd3c290')
        self.assertEqual(hunt['bulk_oracle_matches'], [hunt['oracle_id']])
        self.assertFalse(hunt['whole_card_or_deck_certified'])
        consider = cards['Consider']
        self.assertTrue(consider['definition_registered'])
        self.assertEqual(consider['oracle_id'], '4c9bcba6-87b5-4fb3-97ee-6fe5b739337d')
        self.assertEqual(consider['bulk_oracle_matches'], [consider['oracle_id']])
        self.assertFalse(consider['whole_card_or_deck_certified'])
        technique = cards["Shredder's Technique"]
        self.assertTrue(technique['definition_registered'])
        self.assertEqual(technique['oracle_id'], 'd92714c0-4e22-47f9-a4d4-405894e734d0')
        self.assertEqual(technique['bulk_oracle_matches'], [technique['oracle_id']])
        self.assertFalse(technique['whole_card_or_deck_certified'])
        snapcaster = cards['Snapcaster Mage']
        self.assertTrue(snapcaster['definition_registered'])
        self.assertEqual(snapcaster['oracle_id'], '2bb2eda7-3b38-4c56-870f-c3218a1056f5')
        self.assertEqual(snapcaster['bulk_oracle_matches'], [snapcaster['oracle_id']])
        self.assertFalse(snapcaster['whole_card_or_deck_certified'])
        therapy = cards['Cabal Therapy']
        self.assertTrue(therapy['definition_registered'])
        self.assertEqual(therapy['bulk_oracle_matches'], ['018107d1-ebf7-4657-bc91-c8374af55cc5'])
        self.assertFalse(therapy['whole_card_or_deck_certified'])
        manipulator = cards['Dark Matter Manipulator']
        self.assertTrue(manipulator['definition_registered'])
        self.assertEqual(manipulator['bulk_oracle_matches'], ['6a3862f0-8dfc-4ac9-8eb9-faefcad685d4'])
        self.assertFalse(manipulator['whole_card_or_deck_certified'])
        bitter_triumph = cards['Bitter Triumph']
        self.assertTrue(bitter_triumph['definition_registered'])
        self.assertEqual(bitter_triumph['bulk_oracle_matches'], ['776341cb-d2ec-423f-9250-92dc8bd8d503'])
        self.assertFalse(bitter_triumph['whole_card_or_deck_certified'])
        betrayal = cards['Strategic Betrayal']
        self.assertTrue(betrayal['definition_registered'])
        self.assertEqual(betrayal['bulk_oracle_matches'], ['0127c13f-7b0f-44c3-8b35-97f306c5f239'])
        self.assertFalse(betrayal['whole_card_or_deck_certified'])
        barrowgoyf = cards['Barrowgoyf']
        self.assertTrue(barrowgoyf['definition_registered'])
        self.assertEqual(barrowgoyf['oracle_id'], '74c0164c-130f-4572-9066-626c77f6e2ff')
        self.assertFalse(barrowgoyf['whole_card_or_deck_certified'])
        kaito = cards['Kaito, Bane of Nightmares']
        self.assertTrue(kaito['definition_registered'])
        self.assertEqual(kaito['oracle_id'], 'fa43077b-5d8b-4fb1-8dda-2a9185e6715e')
        self.assertFalse(kaito['whole_card_or_deck_certified'])
        massacre = cards['Massacre']
        self.assertTrue(massacre['definition_registered'])
        self.assertEqual(massacre['oracle_id'], 'ce1866e9-28de-4bcc-9999-11958e6c13a6')
        self.assertFalse(massacre['whole_card_or_deck_certified'])
        glistening = cards['Glistening Deluge']
        self.assertTrue(glistening['definition_registered'])
        self.assertEqual(glistening['bulk_oracle_matches'], ['706833f7-af50-45bf-8f1d-d3a5a31cf2c8'])
        self.assertFalse(glistening['whole_card_or_deck_certified'])
        deluge = cards['Toxic Deluge']
        self.assertTrue(deluge['definition_registered'])
        self.assertEqual(deluge['oracle_id'], 'afaef788-34d1-460b-b884-9d7ae6ddeb18')
        self.assertFalse(deluge['whole_card_or_deck_certified'])
        moonshadow = cards['Moonshadow']
        self.assertTrue(moonshadow['definition_registered'])
        self.assertEqual(moonshadow['oracle_id'], 'a3635b3f-839c-4fe5-83a5-7c70e8630184')
        self.assertFalse(moonshadow['whole_card_or_deck_certified'])
        sheriff = cards['Shoot the Sheriff']
        self.assertTrue(sheriff['definition_registered'])
        self.assertEqual(sheriff['oracle_id'], '2038138e-2e52-41e4-90fc-443fa054c5c0')
        self.assertFalse(sheriff['whole_card_or_deck_certified'])
        snuff_out = cards['Snuff Out']
        self.assertTrue(snuff_out['definition_registered'])
        self.assertEqual(snuff_out['oracle_id'], '324824cb-f938-401c-b9b5-d8908b431ef0')
        self.assertFalse(snuff_out['whole_card_or_deck_certified'])
        swarm = cards['Feed the Swarm']
        self.assertTrue(swarm['definition_registered'])
        self.assertEqual(swarm['bulk_oracle_matches'], ['5825997b-10d7-4a36-972c-a80ddd90b8ed'])
        self.assertFalse(swarm['whole_card_or_deck_certified'])
        nethergoyf = cards['Nethergoyf']
        self.assertTrue(nethergoyf['definition_registered'])
        self.assertEqual(nethergoyf['oracle_id'], '040cbd8a-a9e5-454b-a5ae-9b66bb66b8e9')
        self.assertFalse(nethergoyf['whole_card_or_deck_certified'])
        spellbomb = cards['Nihil Spellbomb']
        self.assertTrue(spellbomb['definition_registered'])
        self.assertEqual(spellbomb['oracle_id'], 'b713e49f-1b13-42d1-91f2-cc7a579e7614')
        self.assertFalse(spellbomb['whole_card_or_deck_certified'])
        edict = cards["Sheoldred's Edict"]
        self.assertTrue(edict['definition_registered'])
        self.assertEqual(edict['oracle_id'], '217062f5-96f1-454c-9507-17f34ef37070')
        self.assertEqual(edict['bulk_oracle_matches'], [edict['oracle_id']])
        self.assertFalse(edict['whole_card_or_deck_certified'])
        thirst = cards["Bloodchief's Thirst"]
        self.assertTrue(thirst['definition_registered'])
        self.assertEqual(thirst['oracle_id'], '4236851b-5366-43a1-bde4-f525b4fbcbce')
        self.assertEqual(thirst['bulk_oracle_matches'], [thirst['oracle_id']])
        self.assertFalse(thirst['whole_card_or_deck_certified'])
        karn = cards['Karn, Argent Defender']
        self.assertTrue(karn['definition_registered'])
        self.assertEqual(karn['oracle_id'], 'aecc621f-67da-41a7-9d47-05ded302ae35')
        self.assertFalse(karn['whole_card_or_deck_certified'])
        totem = cards['Cursed Totem']
        self.assertTrue(totem['definition_registered'])
        self.assertEqual(totem['oracle_id'], '6225a704-430a-4f56-ad87-0e8d87f285f5')
        self.assertFalse(totem['whole_card_or_deck_certified'])
        moon = cards['Blood Moon']
        self.assertTrue(moon['definition_registered'])
        self.assertEqual(moon['oracle_id'], '94fac5fe-97d5-4c12-a80c-8efff9d853ae')
        self.assertFalse(moon['whole_card_or_deck_certified'])
        harbinger = cards['Harbinger of the Seas']
        self.assertTrue(harbinger['definition_registered'])
        self.assertEqual(harbinger['bulk_oracle_matches'], ['84910453-e5dc-4bff-8554-86a5f4ab2746'])
        self.assertFalse(harbinger['whole_card_or_deck_certified'])
        arbor = cards['Dryad Arbor']
        self.assertTrue(arbor['definition_registered'])
        self.assertEqual(arbor['bulk_oracle_matches'], ['e996cd67-739c-40f4-b276-0042acf26c71'])
        self.assertFalse(arbor['whole_card_or_deck_certified'])
        hogaak = cards['Hogaak, Arisen Necropolis']
        self.assertTrue(hogaak['definition_registered'])
        self.assertEqual(hogaak['bulk_oracle_matches'], ['97acd977-164d-49d5-b3a1-72e0d75c9016'])
        self.assertFalse(hogaak['whole_card_or_deck_certified'])
        wail = cards['Wail of the Forgotten']
        self.assertTrue(wail['definition_registered'])
        self.assertEqual(wail['bulk_oracle_matches'], ['030b5408-f216-43e4-8593-f78d22821876'])
        self.assertFalse(wail['whole_card_or_deck_certified'])
        silence = cards['Reverent Silence']
        self.assertTrue(silence['definition_registered'])
        self.assertEqual(silence['bulk_oracle_matches'], ['e670d1c9-5e28-4df8-aad9-d08d19dc74e9'])
        self.assertFalse(silence['whole_card_or_deck_certified'])
        gravestone = cards['Silent Gravestone']
        self.assertTrue(gravestone['definition_registered'])
        self.assertEqual(gravestone['bulk_oracle_matches'], ['803815c5-12be-48b3-a101-f416c1ef9b7b'])
        self.assertFalse(gravestone['whole_card_or_deck_certified'])
        keg = cards['Powder Keg']
        self.assertTrue(keg['definition_registered'])
        self.assertEqual(keg['bulk_oracle_matches'], ['ca1144c2-49a3-49b4-9085-3094141769ea'])
        self.assertFalse(keg['whole_card_or_deck_certified'])
        dread = cards['Dread of Night']
        self.assertTrue(dread['definition_registered'])
        self.assertEqual(dread['bulk_oracle_matches'], ['b431a73b-cf4c-4154-810f-82b7c6099e66'])
        self.assertFalse(dread['whole_card_or_deck_certified'])
        drown = cards['Drown in the Loch']
        self.assertTrue(drown['definition_registered'])
        self.assertEqual(drown['bulk_oracle_matches'], ['0f264e5b-264e-4e97-9a8d-8ae1d6a286ce'])
        self.assertFalse(drown['whole_card_or_deck_certified'])
        duress = cards['Duress']
        self.assertTrue(duress['definition_registered'])
        self.assertEqual(duress['bulk_oracle_matches'], ['33d405ea-7a9a-4970-b70f-9c05d90dd6f0'])
        self.assertFalse(duress['whole_card_or_deck_certified'])
        flare = cards['Flare of Malice']
        self.assertTrue(flare['definition_registered'])
        self.assertEqual(flare['bulk_oracle_matches'], ['4ce156f8-6b0b-41ce-9e8f-b2735c757406'])
        self.assertFalse(flare['whole_card_or_deck_certified'])
        once_upon_a_time = cards['Once Upon a Time']
        self.assertTrue(once_upon_a_time['definition_registered'])
        self.assertEqual(once_upon_a_time['bulk_oracle_matches'], ['d00ade82-caab-43c6-9756-6e9e6edfc519'])
        self.assertFalse(once_upon_a_time['whole_card_or_deck_certified'])
        engineer = cards['Plague Engineer']
        self.assertTrue(engineer['definition_registered'])
        self.assertEqual(engineer['bulk_oracle_matches'], ['df130616-8efe-42ed-a7f0-b58bef3f11c4'])
        self.assertFalse(engineer['whole_card_or_deck_certified'])
        lantern = cards['Soul-Guide Lantern']
        self.assertTrue(lantern['definition_registered'])
        self.assertEqual(lantern['oracle_id'], '1b5e6560-ff2e-4475-96cb-63f64c8a86db')
        self.assertFalse(lantern['whole_card_or_deck_certified'])
        explosives = cards['Engineered Explosives']
        self.assertTrue(explosives['definition_registered'])
        self.assertEqual(explosives['oracle_id'], '95fd897e-9086-42c4-8e0d-61bb02333c5f')
        self.assertFalse(explosives['whole_card_or_deck_certified'])
        vents = cards['Steam Vents']
        self.assertTrue(vents['definition_registered'])
        self.assertEqual(vents['oracle_id'], '17039058-822d-409f-938c-b727a366ba63')
        self.assertFalse(vents['whole_card_or_deck_certified'])
        watery = cards['Watery Grave']
        self.assertTrue(watery['definition_registered'])
        self.assertEqual(watery['oracle_id'], 'fc9ec820-4245-4a96-b009-5308a818ca58')
        self.assertEqual(watery['bulk_oracle_matches'], [watery['oracle_id']])
        self.assertFalse(watery['whole_card_or_deck_certified'])
        forager = cards['Ethereal Forager']
        self.assertTrue(forager['definition_registered'])
        self.assertEqual(forager['oracle_id'], 'a3f3a5b5-b931-4961-828c-501a33e5a0a0')
        self.assertFalse(forager['whole_card_or_deck_certified'])
        bilbo = cards['Bilbo, Thief in the Night']
        self.assertTrue(bilbo['definition_registered'])
        self.assertEqual(bilbo['oracle_id'], '72a9a85d-7cfc-4b3c-82db-9d35be6c0982')
        self.assertFalse(bilbo['whole_card_or_deck_certified'])
        chandra = cards['Chandra, Chill of Compliance']
        self.assertTrue(chandra['definition_registered'])
        self.assertEqual(chandra['oracle_id'], 'c3dfa1e2-6785-49a0-a194-fb842a8eb63c')
        self.assertFalse(chandra['whole_card_or_deck_certified'])
        hearse = cards['Unlicensed Hearse']
        self.assertTrue(hearse['definition_registered'])
        self.assertEqual(hearse['oracle_id'], 'c640654c-487e-4a2c-aced-126ed835b78f')
        self.assertFalse(hearse['whole_card_or_deck_certified'])
        bird = cards['Mockingbird']
        self.assertTrue(bird['definition_registered'])
        self.assertEqual(bird['oracle_id'], 'b9df2cdf-397c-458d-89cf-911568737ffa')
        self.assertFalse(bird['whole_card_or_deck_certified'])
        vacuum = cards['Ghost Vacuum']
        self.assertTrue(vacuum['definition_registered'])
        self.assertEqual(vacuum['oracle_id'], '4ef583ab-e0a0-4e4b-bd65-af766038b1fd')
        self.assertFalse(vacuum['whole_card_or_deck_certified'])
        squelcher = cards['Hexing Squelcher']
        self.assertTrue(squelcher['definition_registered'])
        self.assertEqual(squelcher['oracle_id'], '96c2d71e-0fc9-42aa-bc6b-6d0ae3f66f8b')
        self.assertFalse(squelcher['whole_card_or_deck_certified'])
        end = cards["Brotherhood's End"]
        self.assertTrue(end['definition_registered'])
        self.assertEqual(end['oracle_id'], 'fe7bf8ca-88ae-4c6d-8d71-ef170a87c0d0')
        self.assertFalse(end['whole_card_or_deck_certified'])
        sanctuary = cards['Mystic Sanctuary']
        self.assertTrue(sanctuary['definition_registered'])
        self.assertEqual(sanctuary['oracle_id'], '17b60106-a4c7-410a-8ac3-ec8e74e29a7c')
        self.assertFalse(sanctuary['whole_card_or_deck_certified'])
        maw = cards['Into the Flood Maw']
        self.assertTrue(maw['definition_registered'])
        self.assertEqual(maw['oracle_id'], '8cb36a67-9206-4665-a03f-64f52ba559c4')
        self.assertFalse(maw['whole_card_or_deck_certified'])
        self.assertTrue(cards['Fish Token']['definition_registered'])
        self.assertFalse(cards['Fish Token']['candidate_membership'])
        pierce = cards['Spell Pierce']
        self.assertTrue(pierce['definition_registered'])
        self.assertEqual(pierce['oracle_id'], 'd64b0848-0193-4025-ba62-63ecd8fb9f50')
        self.assertFalse(pierce['whole_card_or_deck_certified'])
        storm = cards['Flusterstorm']
        self.assertTrue(storm['definition_registered'])
        self.assertEqual(storm['oracle_id'], '86bf58f2-7f25-4e10-b797-25e0e8e67769')
        self.assertFalse(storm['whole_card_or_deck_certified'])
        sphere = cards['Damping Sphere']
        self.assertTrue(sphere['definition_registered'])
        self.assertEqual(sphere['oracle_id'], 'fd50d76c-7654-47b9-a5b6-d075874e4357')
        self.assertFalse(sphere['whole_card_or_deck_certified'])
        balance = cards['Counterbalance']
        self.assertTrue(balance['definition_registered'])
        self.assertEqual(balance['oracle_id'], '088dfd02-c0e0-41d1-9923-efe023fb2ad1')
        self.assertFalse(balance['whole_card_or_deck_certified'])
        stupor = cards['Sink into Stupor']
        self.assertTrue(stupor['definition_registered'])
        self.assertEqual(stupor['oracle_id'], 'bcc6eece-75ea-494c-b33a-d4477d504e0b')
        self.assertFalse(stupor['whole_card_or_deck_certified'])
        needle = cards['Pithing Needle']
        self.assertTrue(needle['definition_registered'])
        self.assertEqual(needle['oracle_id'], 'a188fe7e-68de-4c7c-806c-bfe8fc7b44bf')
        self.assertFalse(needle['whole_card_or_deck_certified'])
        chain = cards['Chain Lightning']
        self.assertTrue(chain['definition_registered'])
        self.assertEqual(chain['oracle_id'], '8785f42f-87b9-4a0a-89ce-ea423649ba9c')
        self.assertFalse(chain['whole_card_or_deck_certified'])
        rod = cards['Null Rod']
        self.assertTrue(rod['definition_registered'])
        self.assertEqual(rod['oracle_id'], '2f83ca86-e23d-40f7-8085-6928d8cfef9b')
        self.assertFalse(rod['whole_card_or_deck_certified'])
        borrower = cards['Brazen Borrower']
        self.assertTrue(borrower['definition_registered'])
        self.assertEqual(borrower['oracle_id'], 'c7b044c3-3cfa-407e-bf20-2875e8e04b7b')
        self.assertFalse(borrower['whole_card_or_deck_certified'])
        delver = cards['Delver of Secrets']
        self.assertTrue(delver['definition_registered'])
        self.assertEqual(delver['oracle_id'], 'edd531b9-f615-4399-8c8c-1c5e18c4acbf')
        self.assertFalse(delver['whole_card_or_deck_certified'])
        preordain = cards['Preordain']
        self.assertTrue(preordain['definition_registered'])
        self.assertEqual(preordain['oracle_id'], 'ac641490-ca14-48d7-8cc4-b69ce984befa')
        self.assertEqual(preordain['bulk_oracle_matches'], [preordain['oracle_id']])
        self.assertFalse(preordain['whole_card_or_deck_certified'])
        submerge = cards['Submerge']
        self.assertTrue(submerge['definition_registered'])
        self.assertEqual(submerge['oracle_id'], '99427ebe-c00d-4206-84ca-9764f6e952c6')
        self.assertFalse(submerge['whole_card_or_deck_certified'])
        stormdrake = cards['Volatile Stormdrake']
        self.assertTrue(stormdrake['definition_registered'])
        self.assertEqual(stormdrake['oracle_id'], '08d64b16-9221-4532-890c-d5cdbf181e28')
        self.assertEqual(stormdrake['bulk_oracle_matches'], [stormdrake['oracle_id']])
        self.assertFalse(stormdrake['whole_card_or_deck_certified'])
        aura = cards['Unable to Scream']
        self.assertTrue(aura['definition_registered'])
        self.assertEqual(aura['oracle_id'], '3d240726-5214-4493-8537-29bf65db1e4b')
        self.assertEqual(aura['bulk_oracle_matches'], [aura['oracle_id']])
        self.assertFalse(aura['whole_card_or_deck_certified'])
        pyroclasm = cards['Pyroclasm']
        self.assertTrue(pyroclasm['definition_registered'])
        self.assertEqual(pyroclasm['oracle_id'], 'e4bcd4ea-e7cd-4471-8f3b-18bb51d3d70c')
        self.assertEqual(pyroclasm['bulk_oracle_matches'], [pyroclasm['oracle_id']])
        self.assertFalse(pyroclasm['whole_card_or_deck_certified'])
        blast = cards['Red Elemental Blast']
        self.assertTrue(blast['definition_registered'])
        self.assertEqual(blast['oracle_id'], 'bb329a5c-b9f9-4973-a53f-090024146325')
        self.assertEqual(blast['bulk_oracle_matches'], [blast['oracle_id']])
        self.assertFalse(blast['whole_card_or_deck_certified'])
        blast = cards['Blue Elemental Blast']
        self.assertTrue(blast['definition_registered'])
        self.assertEqual(blast['oracle_id'], '65e1558c-6b09-4ddc-b520-f19f4fb972af')
        self.assertEqual(blast['bulk_oracle_matches'], [blast['oracle_id']])
        self.assertFalse(blast['whole_card_or_deck_certified'])
        charm = cards['Prismari Charm']
        self.assertTrue(charm['definition_registered'])
        self.assertEqual(charm['oracle_id'], 'c3c25a2c-f71c-4cb7-9117-0bcda9248bfd')
        self.assertFalse(charm['whole_card_or_deck_certified'])
        regent = cards['Murktide Regent']
        self.assertTrue(regent['definition_registered'])
        self.assertEqual(regent['oracle_id'], '7f993ac7-c2cd-413c-a106-2c051a77ebf6')
        self.assertEqual(regent['bulk_oracle_matches'], [regent['oracle_id']])
        self.assertFalse(regent['whole_card_or_deck_certified'])
        tamiyo = cards['Tamiyo, Inquisitive Student']
        self.assertTrue(tamiyo['definition_registered'])
        self.assertEqual(tamiyo['oracle_id'], '1ed9e351-0000-4b75-8ecb-d15bd88df68a')
        self.assertFalse(tamiyo['whole_card_or_deck_certified'])
        split = cards['Rough // Tumble']
        self.assertTrue(split['definition_registered'])
        self.assertEqual(split['oracle_id'], '5e2bf834-7f92-4da5-beac-0dad817dc233')
        self.assertFalse(split['whole_card_or_deck_certified'])
        self.assertTrue({'Rough', 'Tumble'}.isdisjoint(registered))
        for name in ('Insectile Aberration', 'Tamiyo, Seasoned Scholar', 'Clue Token', 'Petty Theft',
                     'Soporific Springs'):
            self.assertTrue(cards[name]['definition_registered'])
            self.assertFalse(cards[name]['candidate_membership'])
        for name, oracle_id in (('Snow-Covered Island', '5b2460a5-6ae5-4cad-ba94-1a9e98e6e4c0'),
                                ('Snow-Covered Mountain', 'ca9f660b-e07d-4f42-a46e-abd0ca72510c'),
                                ('Snow-Covered Swamp', 'd8239a86-7184-4005-ba1e-2dddcd756c47')):
            snow = cards[name]
            self.assertTrue(snow['definition_registered'])
            self.assertEqual(snow['oracle_id'], oracle_id)
            self.assertEqual(snow['bulk_oracle_matches'], [oracle_id])
            self.assertFalse(snow['whole_card_or_deck_certified'])
        for name in ("Stitcher's Supplier", 'Glowing One', 'Infesting Radroach', 'Zulaport Cutthroat',
                     'Gluttonous Slime', "Urza's Bauble"):
            self.assertTrue(cards[name]['definition_registered'])
            self.assertIsNotNone(cards[name]['oracle_id'])
            self.assertFalse(cards[name]['whole_card_or_deck_certified'])
        self.assertNotIn('Tarmogoyf', {r['name'] for r in report['cards'] if r['definition_registered']})
        self.assertNotIn('Sejiri Merfolk', {r['name'] for r in report['cards'] if r['definition_registered']})
        self.assertEqual(cards['Glowing One']['implementation'], 'unreviewed')
        self.assertIn('Whole-card qualification remains open', cards["Stitcher's Supplier"]['qualification'])
        self.assertGreater(report['counts']['definitions_without_review'], 0)

    def test_literal_and_loop_definitions_exclude_watcher_only_names(self):
        text = '''defs.insert("One".into(), Definition::Spell {});
let alias = "Alias";
defs.insert(alias.into(), Definition::Land {});
for (name, cost) in [("Two", 1), ("Three", 2)] {
        defs.insert(name.into(), Definition::Spell {});
    }
for (name, amount) in [("Other", 4)] {
        defs.set_death_watchers(name, amount);
    }'''
        self.assertEqual(registrations(text), {'Alias', 'One', 'Two', 'Three'})
        inline = '\n'.join(['DefinitionFamily::new("selection", [',
                             '("Four", vec![]), ("Five", vec![]),',
                             ']',' .into_iter().map(|(name, instructions)| (name.into(), Definition::Spell { instructions })) )'])
        self.assertEqual(registrations(inline), {'Four', 'Five'})


    def test_review_or_scenario_metadata_cannot_change_diagnostic_admission(self):
        matrix = read('data/card-matrix.json')
        changed = copy.deepcopy(matrix)
        changed['cards'][0].update(tests=['passed scenario'], validation='unverified')
        self.assertEqual(catalog(matrix), catalog(changed))
        self.assertTrue(all(r['implementation'] != 'validated' and r['legacy_legal'] is None
                            for r in catalog(matrix)['cards'].values()))
        changed['cards'][0]['implementation'] = 'validated'
        with self.assertRaises(AssertionError):
            catalog(changed)


if __name__ == '__main__':
    unittest.main()
