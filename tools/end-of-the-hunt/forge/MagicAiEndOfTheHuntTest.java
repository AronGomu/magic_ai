package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.ability.AbilityKey;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;

import static org.testng.Assert.*;

/** Drives the printed spell, recording the legal choice supplied by Forge. */
public class MagicAiEndOfTheHuntTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.hunt.";
    private static final String CARD = "End of the Hunt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static String name(Card card) {
        String name = card.getName();
        return card.isToken() && !name.endsWith(" Token") ? name + " Token" : name;
    }

    private static JsonObject publicState(Game game, Player caster, Player opponent) {
        var state = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            state.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(List.of(caster, opponent).stream()
                    .map(owner -> game.getCardsIn(zone).stream().filter(card -> card.getOwner() == owner)
                            .map(MagicAiEndOfTheHuntTest::name).sorted().toList()).toList()));
        }
        state.add("life", JSON.toJsonTree(List.of(caster.getLife(), opponent.getLife())));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    @Test(dataProvider = "windows")
    public void endOfTheHunt(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var selected = window.get("selected");
        var result = new JsonObject();
        result.add("decision", JsonNull.INSTANCE);
        result.add("after_response", JsonNull.INSTANCE);
        var chosen = new ArrayList<Card>();
        var beforeResolution = new JsonObject[1];
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);

        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public CardCollectionView chooseCardsForEffect(CardCollectionView offered,
                    SpellAbility ability, String title, int min, int max, boolean optional, Map<String, Object> params) {
                assertNotEquals(ability.getHostCard().getName(), CARD, "caster received the exile choice");
                return super.chooseCardsForEffect(offered, ability, title, min, max, optional, params);
            }
        });
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public CardCollectionView chooseCardsForEffect(CardCollectionView offered,
                    SpellAbility ability, String title, int min, int max, boolean optional, Map<String, Object> params) {
                if (!CARD.equals(ability.getHostCard().getName())) {
                    return super.chooseCardsForEffect(offered, ability, title, min, max, optional, params);
                }
                assertEquals(ability.getActivatingPlayer(), caster);
                assertEquals(ability.getTargets().getFirstTargetedPlayer(), opponent);
                assertEquals(min, 1);
                assertEquals(max, 1);
                assertFalse(optional);
                var names = offered.stream().map(MagicAiEndOfTheHuntTest::name).sorted().toList();
                assertEquals(JSON.toJsonTree(names), window.get("candidates"));
                if (offered.isEmpty()) {
                    assertTrue(selected.isJsonNull());
                    return CardCollection.EMPTY;
                }
                assertTrue(chosen.isEmpty());
                assertTrue(offered.stream().allMatch(card -> card.getController() == opponent
                        && (card.isCreature() || card.getType().isPlaneswalker())));
                var card = offered.stream().filter(c -> name(c).equals(selected.getAsString()))
                        .findFirst().orElseThrow();
                chosen.add(card);
                var duringChoice = publicState(game, caster, opponent);
                // Forge has popped the resolving spell. Count it with the prior stack frame.
                duringChoice.add("stack_size", beforeResolution[0].get("stack_size"));
                assertEquals(duringChoice, beforeResolution[0]);
                var decision = new JsonObject();
                decision.addProperty("chooser", "opponent");
                decision.add("candidates", JSON.toJsonTree(names));
                decision.addProperty("selected", name(card));
                decision.add("public", duringChoice);
                result.add("decision", decision);
                return new CardCollection(card);
            }
        });

        var hand = addCardToZone(CARD, caster, ZoneType.Hand);
        var swamp = addCard("Swamp", caster);
        var island = addCard("Island", caster);
        addCard("Goblin Piker", caster);
        var casterGrave = addCardToZone("Ponder", caster, ZoneType.Graveyard);
        addCardToZone("Plains", caster, ZoneType.Library);
        addCardToZone("Forest", opponent, ZoneType.Library);
        addCardToZone("Brainstorm", opponent, ZoneType.Hand);
        var opponentGrave = addCardToZone("Preordain", opponent, ZoneType.Graveyard);
        var opponentExile = addCardToZone("Spell Pierce", opponent, ZoneType.Exile);
        for (var entry : window.getAsJsonArray("battlefield")) {
            var card = entry.getAsString();
            if ("Fish Token".equals(card)) addToken("u_1_1_fish", opponent);
            else if (card.startsWith("Chandra,") || card.startsWith("Kaito,")) {
                var walker = addCardToZone(card, opponent, ZoneType.Hand);
                game.getAction().moveToPlay(walker, null, AbilityKey.newMap());
            } else addCard(card, opponent);
        }
        Card response = null;
        boolean hexproof = window.has("response") && "Veil of Summer".equals(window.get("response").getAsString());
        if (window.has("response")) {
            response = addCardToZone(window.get("response").getAsString(), opponent, ZoneType.Hand);
            addCard(hexproof ? "Forest" : "Mountain", opponent);
        }
        settle(game);
        game.getPhaseHandler().setPriority(caster);

        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(hand.getType().isSorcery());
        assertTrue(hand.getColor().hasBlack() && hand.getColor().countColors() == 1);
        assertEquals(hand.getCMC(), 2);
        assertNotEquals(hand.getGameTimestamp(), 0L);
        assertTrue(printed.canPlay());
        assertFalse(printed.canTarget(caster));
        assertTrue(printed.canTarget(opponent));
        assertTrue(game.getCardsIn(ZoneType.Battlefield).stream().noneMatch(printed::canTarget));
        assertEquals(printed.getMinTargets(), 1);
        assertEquals(printed.getMaxTargets(), 1);
        var initial = new JsonObject();
        initial.add("public", publicState(game, caster, opponent));
        initial.addProperty("mana_value", hand.getCMC());
        initial.add("target_options", JSON.toJsonTree(List.of("opponent")));
        initial.add("target_count", JSON.toJsonTree(List.of(printed.getMinTargets(), printed.getMaxTargets())));
        result.add("initial", initial);

        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, printed, announced -> {
            assertTrue(announced.canTarget(opponent));
            announced.getTargets().add(opponent);
        }));
        settle(game);
        var spell = game.getStack().peekAbility();
        var onStack = spell.getHostCard();
        assertEquals(onStack.getId(), hand.getId());
        assertTrue(onStack.isInZone(ZoneType.Stack));
        long stackTimestamp = onStack.getGameTimestamp();
        assertNotEquals(stackTimestamp, hand.getGameTimestamp());
        assertTrue(swamp.isTapped() && island.isTapped());
        assertEquals(spell.getActivatingPlayer(), caster);
        assertEquals(spell.getTargets().size(), 1);
        assertEquals(spell.getTargets().getFirstTargetedPlayer(), opponent);
        var cast = new JsonObject();
        cast.addProperty("target", "opponent");
        cast.addProperty("mana_value", onStack.getCMC());
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.addProperty("black_paid", spell.getPayingMana().stream()
                .filter(unit -> unit.getColor() == MagicColor.BLACK).count());
        cast.add("public", publicState(game, caster, opponent));
        result.add("cast", cast);

        if (response != null) {
            game.getPhaseHandler().setPriority(opponent);
            var reply = response.getFirstSpellAbility();
            reply.setActivatingPlayer(opponent);
            assertTrue(reply.canPlay());
            assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, reply, announced -> {
                if (hexproof) return;
                var maximum = opponent.getCreaturesInPlay().stream()
                        .filter(c -> "Murktide Regent".equals(c.getName())).findFirst().orElseThrow();
                assertTrue(announced.canTarget(maximum));
                announced.getTargets().add(maximum);
            }));
            assertEquals(game.getStack().size(), 2);
            game.getStack().resolveStack();
            settle(game);
            assertEquals(game.getStack().size(), 1);
            assertEquals(spell.canTarget(opponent), !hexproof);
            result.add("after_response", publicState(game, caster, opponent));
        }

        beforeResolution[0] = publicState(game, caster, opponent);
        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        assertEquals(chosen.size(), selected.isJsonNull() ? 0 : 1);
        for (var old : chosen) {
            assertFalse(game.getCardsIn(ZoneType.Battlefield).contains(old));
            if (old.isToken()) {
                assertFalse(game.getCardsIn(ZoneType.Exile).contains(old));
            } else {
                var moved = game.getCardState(old);
                assertTrue(moved.isInZone(ZoneType.Exile));
                assertNotEquals(moved.getGameTimestamp(), old.getGameTimestamp());
            }
        }
        assertSame(game.getCardState(casterGrave), casterGrave);
        assertSame(game.getCardState(opponentGrave), opponentGrave);
        assertSame(game.getCardState(opponentExile), opponentExile);
        boolean replaced = window.getAsJsonArray("battlefield").contains(JSON.toJsonTree("Leyline of the Void"));
        var resolved = game.getCardState(onStack);
        assertTrue(resolved.isInZone(replaced ? ZoneType.Exile : ZoneType.Graveyard));
        assertNotEquals(resolved.getGameTimestamp(), stackTimestamp);
        result.add("final", publicState(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
