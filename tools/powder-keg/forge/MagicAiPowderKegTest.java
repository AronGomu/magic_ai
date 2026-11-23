package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CounterEnumType;
import forge.game.combat.Combat;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiPowderKegTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.keg.";
    private static final String KEG = "Powder Keg";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(input -> {
                    for (int seat = 0; seat < 2; seat++) {
                        rows.add(new Object[]{input.getAsJsonObject(), seat});
                    }
                });
        return rows.toArray(Object[][]::new);
    }

    private static JsonArray list(JsonObject input, String key) {
        return input.has(key) ? input.getAsJsonArray(key) : new JsonArray();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static void play(Game game, Player actor, SpellAbility ability, Consumer<SpellAbility> announce) {
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, announce));
        settle(game);
        assertSame(game.getStack().peekAbility().getActivatingPlayer(), actor);
    }

    private static JsonObject board(Game game, Player owner, Player opponent) {
        var state = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            state.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(
                    List.of(owner, opponent).stream().map(seat -> game.getCardsIn(zone).stream()
                            .filter(card -> card.getOwner() == seat)
                            .map(Card::getName).sorted().toList()).toList()));
        }
        return state;
    }

    private static void upkeep(Game game, Player actor) {
        var phase = game.getPhaseHandler();
        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.UPKEEP,
                () -> assertTrue(game.getStack().isEmpty())));
        assertSame(phase.getPlayerTurn(), actor);
        settle(game);
    }

    private static void stifle(Game game, Player opponent, Card spell, SpellAbility target) {
        play(game, opponent, spell.getFirstSpellAbility(), ability -> ability.getTargets().add(target));
        resolve(game);
    }

    private static JsonObject activate(Game game, Player owner, Player opponent, Card source, Card answer) {
        var ability = source.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.DestroyAll)
                .findFirst().orElseThrow();
        int waiting = game.getStack().size();
        long battlefieldStamp = source.getGameTimestamp();
        play(game, owner, ability, announced -> assertFalse(announced.usesTargeting()));
        var activated = game.getStack().peekAbility();
        var departed = game.getCardState(source);
        assertFalse(departed.isInZone(ZoneType.Battlefield));
        assertNotEquals(departed.getGameTimestamp(), battlefieldStamp);
        assertEquals(departed.getCounters(CounterEnumType.FUSE), 0);
        assertEquals(game.getStack().size(), waiting + 1);
        assertFalse(activated.isSpell() || activated.isTrigger());
        var state = new JsonObject();
        state.addProperty("targets", activated.getTargets().size());
        state.addProperty("stack_size", game.getStack().size());
        state.add("board", board(game, owner, opponent));
        if (answer == null) {
            resolve(game);
        } else {
            stifle(game, opponent, answer, activated);
        }
        assertEquals(game.getStack().size(), waiting);
        return state;
    }

    @Test(dataProvider = "windows")
    public void powderKeg(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var owner = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, owner);
        for (var player : List.of(owner, opponent)) {
            player.setLife(20, null);
            for (int i = 0; i < 2; i++) addCardToZone("Forest", player, ZoneType.Library);
        }
        var hand = addCardToZone(KEG, owner, ZoneType.Hand);
        var answer = addCardToZone("Stifle", opponent, ZoneType.Hand);
        addCardToZone("Lightning Bolt", owner, ZoneType.Hand);
        addCards("Island", 2, owner);
        addCard("Island", opponent);
        list(input, "own").forEach(name -> addCard(name.getAsString(), owner));
        list(input, "opponent").forEach(name -> addCard(name.getAsString(), opponent));
        var plans = list(input, "upkeep");
        var choices = new ArrayList<Boolean>();
        var upkeep = new JsonArray();
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public void declareAttackers(Player attacker, Combat combat) {
                // The authored turn passes through combat with no attackers.
            }
        });
        owner.dangerouslySetController(new PlayerControllerAi(game, owner, owner.getLobbyPlayer()) {
            @Override public void declareAttackers(Player attacker, Combat combat) {
                // The authored turn passes through combat with no attackers.
            }

            @Override public boolean confirmTrigger(WrappedAbility wrapper) {
                if (!KEG.equals(wrapper.getHostCard().getName())) return super.confirmTrigger(wrapper);
                assertEquals(phase.getPhase(), PhaseType.UPKEEP);
                assertSame(phase.getPlayerTurn(), owner);
                assertFalse(wrapper.isMandatory());
                String plan = plans.get(upkeep.size()).getAsString();
                boolean put = plan.equals("put") || (plan.equals("activate")
                        && "accept-absent".equals(System.getProperty(IO + "mode")));
                choices.add(put);
                return put;
            }
        });

        settle(game);
        play(game, owner, hand.getFirstSpellAbility(), spell -> assertFalse(spell.usesTargeting()));
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isSpell() && stacked.getHostCard().isInZone(ZoneType.Stack));
        long stamp = stacked.getHostCard().getGameTimestamp();
        var cast = new JsonObject();
        cast.addProperty("mana_value", stacked.getHostCard().getCMC());
        cast.addProperty("mana_paid", stacked.getPayingMana().size());
        resolve(game);
        var source = game.getCardState(hand);
        assertTrue(source.isInZone(ZoneType.Battlefield));
        assertNotEquals(source.getGameTimestamp(), stamp);
        var entry = new JsonObject();
        entry.addProperty("mana_value", source.getCMC());
        entry.addProperty("fuse", source.getCounters(CounterEnumType.FUSE));
        entry.addProperty("tapped", source.isTapped());
        cast.add("entry", entry);

        JsonObject activation = null;
        for (var plan : plans) {
            upkeep(game, opponent);
            assertTrue(game.getStack().isEmpty());
            upkeep(game, owner);
            assertEquals(game.getStack().size(), 1);
            var trigger = game.getStack().peekAbility();
            assertTrue(trigger.isTrigger());
            assertSame(trigger.getActivatingPlayer(), owner);
            assertEquals(trigger.getHostCard().getId(), source.getId());
            var state = new JsonObject();
            state.addProperty("fuse_before", source.getCounters(CounterEnumType.FUSE));
            state.addProperty("targets", trigger.getTargets().size());
            state.addProperty("stack_size", game.getStack().size());
            int previousChoices = choices.size();
            switch (plan.getAsString()) {
                case "counter" -> stifle(game, opponent, answer, trigger);
                case "activate" -> {
                    activation = activate(game, owner, opponent, source, null);
                    assertTrue(game.getStack().peekAbility().isTrigger());
                    resolve(game);
                }
                default -> resolve(game);
            }
            assertTrue(game.getStack().isEmpty());
            assertTrue(choices.size() <= previousChoices + 1);
            state.add("choice", choices.size() == previousChoices ? JsonNull.INSTANCE
                    : JSON.toJsonTree(choices.get(choices.size() - 1)));
            var current = game.getCardState(source);
            state.add("fuse_after", current.isInZone(ZoneType.Battlefield)
                    ? JSON.toJsonTree(current.getCounters(CounterEnumType.FUSE)) : JsonNull.INSTANCE);
            upkeep.add(state);
        }

        String timing = input.has("activation") ? input.get("activation").getAsString() : "normal";
        if (timing.equals("opposing")) {
            upkeep(game, opponent);
            assertTrue(game.getStack().isEmpty());
        }
        if (timing.equals("blocked")) {
            var ability = source.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.DestroyAll)
                    .findFirst().orElseThrow();
            phase.setPriority(owner);
            ability.setActivatingPlayer(owner);
            assertFalse(ability.canPlay() && ability.checkRestrictions(owner));
        } else if (activation == null) {
            activation = activate(game, owner, opponent, source, timing.equals("countered") ? answer : null);
        }
        assertTrue(game.getStack().isEmpty());
        var result = new JsonObject();
        result.add("cast", cast);
        result.add("upkeep", upkeep);
        result.add("activation", activation == null ? JsonNull.INSTANCE : activation);
        result.add("final", board(game, owner, opponent));
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }
}
