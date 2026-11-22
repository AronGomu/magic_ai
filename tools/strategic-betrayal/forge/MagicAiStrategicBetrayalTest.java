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
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;

import static org.testng.Assert.*;

/** Casts the pinned printed card through native targeting, payment, and resolution. */
public class MagicAiStrategicBetrayalTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.betrayal.";
    private static final String CARD = "Strategic Betrayal";
    private static final String REGENT = "Murktide Regent";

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
                            .map(MagicAiStrategicBetrayalTest::name).sorted().toList()).toList()));
        }
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    @Test(dataProvider = "windows")
    public void strategicBetrayal(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var selection = window.get("selected");
        var result = new JsonObject();
        result.add("decision", JsonNull.INSTANCE);
        result.add("after_response", JsonNull.INSTANCE);
        var choices = new ArrayList<Card>();
        // Forge removes the currently resolving ability from its stack collection.
        // Capture the last pre-resolution state while the printed spell is still there.
        var beforeResolution = new JsonObject[1];
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public CardCollectionView chooseCardsForEffect(CardCollectionView cards,
                    SpellAbility ability, String title, int min, int max, boolean optional, Map<String, Object> params) {
                assertNotEquals(ability.getHostCard().getName(), CARD, "caster received the creature choice");
                return super.chooseCardsForEffect(cards, ability, title, min, max, optional, params);
            }
        });
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public CardCollectionView chooseCardsForEffect(CardCollectionView cards,
                    SpellAbility ability, String title, int min, int max, boolean optional, Map<String, Object> params) {
                if (!CARD.equals(ability.getHostCard().getName())) {
                    return super.chooseCardsForEffect(cards, ability, title, min, max, optional, params);
                }
                assertEquals(ability.getActivatingPlayer(), caster);
                assertEquals(ability.getTargets().getFirstTargetedPlayer(), opponent);
                assertEquals(min, 1);
                assertEquals(max, 1);
                assertFalse(optional);
                var names = cards.stream().map(MagicAiStrategicBetrayalTest::name).sorted().toList();
                assertEquals(JSON.toJsonTree(names), window.get("candidates"));
                if (cards.isEmpty()) {
                    assertTrue(selection.isJsonNull());
                    return CardCollection.EMPTY;
                }
                assertTrue(choices.isEmpty());
                assertTrue(cards.stream().allMatch(card -> card.getController() == opponent && card.isCreature()));
                var chosen = cards.stream().filter(card -> name(card).equals(selection.getAsString()))
                        .findFirst().orElseThrow();
                choices.add(chosen);
                var duringChoice = publicState(game, caster, opponent);
                duringChoice.add("stack_size", beforeResolution[0].get("stack_size"));
                assertEquals(duringChoice, beforeResolution[0]);
                var decision = new JsonObject();
                decision.addProperty("chooser", "opponent");
                decision.add("candidates", JSON.toJsonTree(names));
                decision.addProperty("selected", name(chosen));
                decision.add("public", duringChoice);
                result.add("decision", decision);
                return new CardCollection(chosen);
            }
        });

        var hand = addCardToZone(CARD, caster, ZoneType.Hand);
        var swamp = addCard("Swamp", caster);
        var island = addCard("Island", caster);
        addCard("Goblin Piker", caster);
        addCardToZone("Ponder", caster, ZoneType.Graveyard);
        addCardToZone("Plains", caster, ZoneType.Library);
        addCardToZone("Forest", opponent, ZoneType.Library);
        addCardToZone("Brainstorm", opponent, ZoneType.Hand);
        addCardToZone("Preordain", opponent, ZoneType.Exile);
        window.getAsJsonArray("opponent_battlefield").forEach(entry -> {
            if ("Fish Token".equals(entry.getAsString())) addToken("u_1_1_fish", opponent);
            else addCard(entry.getAsString(), opponent);
        });
        window.getAsJsonArray("opponent_graveyard").forEach(entry ->
                addCardToZone(entry.getAsString(), opponent, ZoneType.Graveyard));
        Card response = null;
        if (window.has("response")) {
            var card = window.get("response").getAsString();
            response = addCardToZone(card, opponent, ZoneType.Hand);
            addCard("Lightning Bolt".equals(card) ? "Mountain" : "Forest", opponent);
        }
        settle(game);
        game.getPhaseHandler().setPriority(caster);

        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(hand.getType().isSorcery());
        assertTrue(hand.getColor().hasBlack() && hand.getColor().countColors() == 1);
        assertEquals(hand.getCMC(), 2);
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
        assertEquals(spell.getHostCard().getId(), hand.getId());
        assertNotSame(spell.getHostCard(), hand);
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        long stackTimestamp = spell.getHostCard().getGameTimestamp();
        assertTrue(swamp.isTapped() && island.isTapped());
        assertEquals(spell.getActivatingPlayer(), caster);
        assertEquals(spell.getTargets().size(), 1);
        assertEquals(spell.getTargets().getFirstTargetedPlayer(), opponent);
        var cast = new JsonObject();
        cast.addProperty("target", "opponent");
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.addProperty("black_paid", spell.getPayingMana().stream()
                .filter(unit -> unit.getColor() == MagicColor.BLACK).count());
        cast.add("public", publicState(game, caster, opponent));
        result.add("cast", cast);

        boolean hexproof = response != null && "Veil of Summer".equals(response.getName());
        if (response != null) {
            game.getPhaseHandler().setPriority(opponent);
            var reply = response.getFirstSpellAbility();
            reply.setActivatingPlayer(opponent);
            assertTrue(reply.canPlay());
            assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, reply, announcement -> {
                if (hexproof) return;
                var bears = opponent.getCreaturesInPlay().stream()
                        .filter(card -> "Grizzly Bears".equals(card.getName())).findFirst().orElseThrow();
                assertTrue(announcement.canTarget(bears));
                announcement.getTargets().add(bears);
            }));
            assertEquals(game.getStack().size(), 2);
            game.getStack().resolveStack();
            settle(game);
            assertEquals(game.getStack().size(), 1);
            assertEquals(spell.canTarget(opponent), !hexproof);
            result.add("after_response", publicState(game, caster, opponent));
        }

        beforeResolution[0] = publicState(game, caster, opponent);
        var graveyard = opponent.getCardsIn(ZoneType.Graveyard).stream().toList();
        game.getStack().resolveStack();
        settle(game);
        if (!selection.isJsonNull() && REGENT.equals(selection.getAsString())) {
            result.add("after_exile", publicState(game, caster, opponent));
            if (!game.getStack().isEmpty()) {
                assertEquals(game.getStack().size(), 1);
                var trigger = game.getStack().peekAbility();
                assertTrue(trigger.isTrigger());
                assertEquals(trigger.getHostCard().getName(), REGENT);
                assertEquals(trigger.getActivatingPlayer(), opponent);
                game.getStack().resolveStack();
                settle(game);
            }
        }
        assertTrue(game.getStack().isEmpty());
        assertEquals(choices.size(), selection.isJsonNull() ? 0 : 1);
        for (var old : choices) {
            assertFalse(game.getCardsIn(ZoneType.Battlefield).contains(old));
            if (old.isToken()) {
                assertFalse(game.getCardsIn(ZoneType.Exile).contains(old));
            } else {
                var moved = game.getCardState(old);
                assertTrue(moved.isInZone(ZoneType.Exile));
                assertNotEquals(moved.getGameTimestamp(), old.getGameTimestamp());
            }
        }
        for (var old : graveyard) {
            var moved = game.getCardState(old);
            assertTrue(moved.isInZone(hexproof ? ZoneType.Graveyard : ZoneType.Exile));
            assertEquals(moved.getGameTimestamp() == old.getGameTimestamp(), hexproof);
        }
        var resolved = game.getCardState(hand);
        assertTrue(resolved.isInZone(ZoneType.Graveyard));
        assertNotEquals(resolved.getGameTimestamp(), stackTimestamp);
        result.add("final", publicState(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
