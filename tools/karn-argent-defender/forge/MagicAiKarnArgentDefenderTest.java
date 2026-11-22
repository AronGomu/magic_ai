package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.CardType.Supertype;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

import static org.testng.Assert.*;

/** Headless authored windows. The printed card script and trigger engine are unmodified. */
public class MagicAiKarnArgentDefenderTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.karn.";
    private static final String KARN = "Karn, Argent Defender";
    private static final String WARDEN = "Essence Warden";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static Card inZone(Player owner, ZoneType zone, int id) {
        return owner.getCardsIn(zone).stream().filter(c -> c.getId() == id).findFirst().orElseThrow();
    }

    private static JsonObject printed(Card karn) {
        assertTrue(karn.isArtifact() && karn.isCreature());
        assertTrue(karn.getType().hasSupertype(Supertype.Legendary));
        assertEquals(karn.getType().getSubtypes().stream().sorted().toList(), List.of("Golem"));
        assertEquals(karn.getNetPower(), 1);
        assertEquals(karn.getNetToughness(), 3);
        assertEquals(karn.getCMC(), 2);
        assertTrue(karn.isColorless());
        var row = new JsonObject();
        row.add("types", JSON.toJsonTree(karn.getType().getCoreTypes().stream().map(Enum::name).sorted().toList()));
        row.add("supertypes", JSON.toJsonTree(karn.getType().getSupertypes().stream().map(Enum::name).sorted().toList()));
        row.add("subtypes", JSON.toJsonTree(karn.getType().getSubtypes().stream().sorted().toList()));
        row.add("stats", JSON.toJsonTree(List.of(karn.getNetPower(), karn.getNetToughness())));
        row.addProperty("mana_value", karn.getCMC());
        row.addProperty("colorless", karn.isColorless());
        return row;
    }

    private static void tap(Player player, Card land) {
        var ability = land.getManaAbilities().getFirst().copy(player);
        assertFalse(land.isTapped());
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.playNoStack(player, ability, player.getGame(), false));
        assertTrue(land.isTapped());
    }

    private static SpellAbility announce(Player player, SpellAbility spell, Card target) {
        var game = player.getGame();
        game.getPhaseHandler().setPriority(player);
        spell.setActivatingPlayer(player);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, announced -> {
            if (target != null) {
                assertTrue(announced.canTarget(target));
                announced.getTargets().add(target);
            }
        }));
        settle(game);
        assertEquals(game.getStack().size(), 1);
        var stacked = game.getStack().peekAbility();
        assertSame(stacked.getActivatingPlayer(), player);
        assertEquals(stacked.getHostCard().getId(), spell.getHostCard().getId());
        assertEquals(stacked.getTargets().size(), target == null ? 0 : 1);
        return stacked;
    }

    private static SpellAbility cast(Player player, Card hand, Card target) {
        assertTrue(hand.isInZone(ZoneType.Hand));
        var stacked = announce(player, hand.getFirstSpellAbility(), target);
        assertTrue(stacked.isSpell());
        assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
        return stacked;
    }

    private static long count(Player player, ZoneType zone, String name) {
        return player.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).count();
    }

    private static JsonObject state(Player a, Player b, String probe) {
        assertTrue(a.getGame().getStack().isEmpty());
        var row = new JsonObject();
        row.add("life", JSON.toJsonTree(List.of(a.getLife(), b.getLife())));
        row.addProperty("caster_library", a.getCardsIn(ZoneType.Library).size());
        row.addProperty("probe_battlefield", count(a, ZoneType.Battlefield, probe));
        row.addProperty("probe_graveyard", count(a, ZoneType.Graveyard, probe));
        return row;
    }

    private static JsonObject triggersAndState(Player a, Player b, String probe) {
        var game = a.getGame();
        var triggers = new ArrayList<String>();
        for (var item : game.getStack()) {
            var trigger = item.getSpellAbility();
            assertTrue(trigger.isTrigger());
            String role = trigger.getActivatingPlayer() == a ? "caster" : "opponent";
            triggers.add(role + ":" + trigger.getHostCard().getName());
        }
        Collections.sort(triggers);
        for (int i = 0; i < triggers.size(); i++) resolve(game);
        var row = new JsonObject();
        row.add("triggers", JSON.toJsonTree(triggers));
        row.add("state", state(a, b, probe));
        return row;
    }

    @Test(dataProvider = "windows")
    public void karn(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        for (var player : List.of(a, b)) {
            player.setLife(20, null);
            addCard(WARDEN, player);
            for (int i = 0; i < 8; i++) {
                addCardToZone(player == a ? "Island" : "Forest", player, ZoneType.Library);
            }
        }
        addCardToZone("Ponder", b, ZoneType.Hand);
        var karnHand = addCardToZone(KARN, a, ZoneType.Hand);
        var karakas = addCard("Karakas", a);
        var funding = addCards("Mountain", 2, a);
        String probe = window.get("spell").getAsString();
        var first = addCardToZone(probe, a, ZoneType.Hand);
        var second = addCardToZone(probe, a, ZoneType.Hand);
        var firstLands = new ArrayList<Card>();
        var secondLands = new ArrayList<Card>();
        window.getAsJsonArray("lands").forEach(land -> {
            firstLands.add(addCard(land.getAsString(), a));
            secondLands.add(addCard(land.getAsString(), a));
        });
        game.getPhaseHandler().setPriority(a);
        settle(game);
        funding.forEach(land -> tap(a, land));
        var spell = cast(a, karnHand, null);
        long karnStackStamp = spell.getHostCard().getGameTimestamp();
        // This Forge pin preserves the card timestamp when moving onto the stack.
        assertEquals(count(a, ZoneType.Hand, KARN), 0);
        var cast = new JsonObject();
        cast.add("printed", printed(spell.getHostCard()));
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.addProperty("targets", spell.getTargets().size());
        resolve(game);
        var karn = inZone(a, ZoneType.Battlefield, karnHand.getId());
        long karnBattlefieldStamp = karn.getGameTimestamp();
        assertNotEquals(karnStackStamp, karnBattlefieldStamp);
        assertSame(karn.getController(), a);
        var resolved = new JsonObject();
        resolved.add("printed", printed(karn));
        resolved.add("state", state(a, b, probe));

        firstLands.forEach(land -> tap(a, land));
        cast(a, first, null);
        resolve(game);
        var firstPermanent = inZone(a, ZoneType.Battlefield, first.getId());
        var result = new JsonObject();
        result.add("cast", cast);
        result.add("resolved", resolved);
        result.add("under", triggersAndState(a, b, probe));
        if (window.has("removal")) {
            var mountain = addCard("Mountain", a);
            var removal = addCardToZone(window.get("removal").getAsString(), a, ZoneType.Hand);
            tap(a, mountain);
            cast(a, removal, firstPermanent);
            resolve(game);
            inZone(a, ZoneType.Graveyard, first.getId());
            result.add("death", triggersAndState(a, b, probe));
        }

        var returnAbility = karakas.getSpellAbilities().stream().filter(SpellAbility::usesTargeting)
                .findFirst().orElseThrow();
        returnAbility.setActivatingPlayer(a);
        assertFalse(returnAbility.canTarget(firstPermanent));
        var returned = announce(a, returnAbility, karn);
        assertFalse(returned.isSpell());
        assertSame(returned.getTargets().getTargetCards().getFirst(), karn);
        assertEquals(inZone(a, ZoneType.Battlefield, karn.getId()).getGameTimestamp(), karnBattlefieldStamp);
        var bounce = new JsonObject();
        bounce.addProperty("target", returned.getTargets().getTargetCards().getFirst().getName());
        bounce.addProperty("karakas_tapped", karakas.isTapped());
        resolve(game);
        assertNotEquals(inZone(a, ZoneType.Hand, karn.getId()).getGameTimestamp(), karnBattlefieldStamp);
        assertEquals(count(a, ZoneType.Battlefield, KARN), 0);
        assertTrue(game.getStack().isEmpty());
        bounce.addProperty("karn_returned", true);
        result.add("return", bounce);

        secondLands.forEach(land -> tap(a, land));
        cast(a, second, null);
        resolve(game);
        inZone(a, ZoneType.Battlefield, second.getId());
        result.add("restored", triggersAndState(a, b, probe));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
