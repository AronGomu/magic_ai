package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.ability.AbilityKey;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CounterEnumType;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.apache.commons.lang3.tuple.ImmutablePair;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiChandraTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String CHANDRA = "Chandra, Chill of Compliance";
    private static final String CAGE = "Grafdigger's Cage";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Files.readString(Path.of(System.getProperty("magicai.chandra.input")));
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        assertFalse(game.getStack().isEmpty());
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility activate(Card walker, ApiType api) {
        return walker.getSpellAbilities().stream().filter(sa -> sa.isPwAbility() && sa.getApi() == api)
                .findFirst().orElseThrow();
    }

    private static SpellAbility play(Player actor, SpellAbility ability, Card target, Integer x) {
        var game = actor.getGame();
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        if (x != null) ability.setXManaCostPaid(x);
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, target == null ? null : sa -> {
            assertTrue(sa.canTarget(target));
            sa.getTargets().add(target);
        }), ability.toString());
        settle(game);
        return game.getStack().peekAbility();
    }

    private static JsonObject state(Player a, Card walker, Card target) {
        var game = a.getGame();
        var state = new JsonObject();
        var current = game.getCardState(walker);
        state.addProperty("loyalty", current.isInZone(ZoneType.Battlefield)
                ? current.getCounters(CounterEnumType.LOYALTY) : 0);
        state.addProperty("stack", game.getStack().size());
        state.addProperty("library", a.getCardsIn(ZoneType.Library).size());
        state.addProperty("emblems", a.getCardsIn(ZoneType.Command).stream().filter(Card::isEmblem).count());
        List.of(ZoneType.Hand, ZoneType.Graveyard, ZoneType.Exile).forEach(zone ->
                state.add(zone.name().toLowerCase(java.util.Locale.ROOT), JSON.toJsonTree(
                        game.getCardsIn(zone).stream().filter(c -> c.getOwner().equals(a))
                                .map(Card::getName).sorted().toList())));
        JsonObject targetState = null;
        if (target != null) {
            current = game.getCardState(target);
            targetState = new JsonObject();
            targetState.addProperty("tapped", current.isTapped());
            targetState.addProperty("stun", current.getCounters(CounterEnumType.STUN));
        }
        state.add("target", targetState);
        return state;
    }

    @Test(dataProvider = "windows")
    public void chandra(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a, 1);
        var walker = game.getAction().moveToPlay(addCardToZone(CHANDRA, a, ZoneType.Hand), null, AbilityKey.newMap());
        assertEquals(walker.getCounters(CounterEnumType.LOYALTY), 3);
        for (int n = 0; n < 8; n++) {
            addCardToZone("Forest", a, ZoneType.Library);
            addCardToZone("Mountain", b, ZoneType.Library);
        }
        var trace = new JsonObject();
        switch (window.get("ability").getAsString()) {
            case "surveil" -> {
                String top = window.get("top").getAsString();
                var card = addCardToZone(top, a, ZoneType.Library);
                a.getZone(ZoneType.Library).reorder(card, 0);
                addCardToZone("Lightning Bolt", a, ZoneType.Graveyard);
                if (window.has("replacement")) addCard("Dauthi Voidwalker", b);
                a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
                    @Override public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection cards) {
                        assertFalse(trace.has("looked_at"));
                        assertEquals(cards.size(), 1);
                        assertEquals(cards.getFirst().getName(), top);
                        trace.addProperty("looked_at", cards.getFirst().getName());
                        return window.get("bury").getAsBoolean()
                                ? new ImmutablePair<>(new CardCollection(), new CardCollection(cards))
                                : new ImmutablePair<>(new CardCollection(cards), new CardCollection());
                    }
                });
                settle(game);
                play(a, activate(walker, ApiType.Surveil), null, null);
                trace.add("activation", state(a, walker, null));
                resolve(game);
                assertTrue(trace.has("looked_at"));
                trace.add("final", state(a, walker, null));
            }
            case "mana" -> {
                var cage = addCardToZone(CAGE, a, ZoneType.Hand);
                var delver = addCardToZone("Delver of Secrets", a, ZoneType.Hand);
                var ability = activate(walker, ApiType.Mana);
                assertFalse(ability.isManaAbility());
                play(a, ability, null, null);
                trace.add("activation", state(a, walker, null));
                assertEquals(a.getManaPool().getAmountOfColor(MagicColor.BLUE), 0);
                resolve(game);
                trace.addProperty("resolved_blue", a.getManaPool().getAmountOfColor(MagicColor.BLUE));
                var mana = a.getManaPool().iterator().next();
                assertTrue(mana.isRestricted());
                var allowed = cage.getFirstSpellAbility();
                var forbidden = delver.getFirstSpellAbility();
                allowed.setActivatingPlayer(a);
                forbidden.setActivatingPlayer(a);
                assertTrue(mana.meetsManaRestrictions(allowed));
                assertFalse(mana.meetsManaRestrictions(forbidden));
                play(a, allowed, null, null);
                assertEquals(a.getManaPool().getAmountOfColor(MagicColor.BLUE), 0);
                trace.add("cast", state(a, walker, null));
                resolve(game);
                trace.add("final", state(a, walker, null));
            }
            case "stun" -> {
                var target = addCard(window.get("target").getAsString(), b);
                addCard("Forest", b);
                settle(game);
                var ability = activate(walker, ApiType.Tap);
                int x = window.get("x").getAsInt();
                var stack = play(a, ability, target, x);
                assertEquals(stack.getTargets().getTargetCards().getFirst(), target);
                trace.add("activation", state(a, walker, target));
                trace.addProperty("x", stack.getXManaCostPaid());
                resolve(game);
                trace.add("resolved", state(a, walker, target));
                game.onCleanupPhase();
                game.getPhaseHandler().devModeSet(PhaseType.UNTAP, b, 2);
                game.getUntap().executeAt();
                settle(game);
                trace.add("after_untap", state(a, walker, target));
            }
            case "emblem" -> {
                var creature = addCardToZone("Ornithopter", a, ZoneType.Hand);
                for (int turn : new int[]{1, 3, 5}) {
                    if (turn > 1) {
                        game.onCleanupPhase();
                        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a, turn);
                        a.drawCards(1);
                    }
                    play(a, activate(walker, ApiType.Mana), null, null);
                    resolve(game);
                    a.getManaPool().clearPool(false);
                }
                game.onCleanupPhase();
                game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a, 7);
                a.drawCards(1);
                play(a, activate(walker, ApiType.Effect), null, null);
                trace.add("activation", state(a, walker, null));
                resolve(game);
                trace.add("emblem", state(a, walker, null));
                assertTrue(play(a, creature.getFirstSpellAbility(), null, null).isTrigger());
                trace.add("cast", state(a, walker, null));
                resolve(game);
                trace.add("drawn", state(a, walker, null));
                resolve(game);
                trace.add("final", state(a, walker, null));
            }
            default -> fail("unknown window");
        }
        Files.writeString(Path.of(System.getProperty("magicai.chandra.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
