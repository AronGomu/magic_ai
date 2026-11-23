package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.SpellAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.constants.WatcherScope;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.target.Target;
import mage.watchers.Watcher;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiFeedTheSwarmTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.swarm.";
    private static final String CARD = "Feed the Swarm";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID spellId;
    private UUID targetId;
    private int handStamp;
    private int stackStamp;
    private int targetStamp;
    private boolean sawResponse;

    public MagicAiFeedTheSwarmTest(String name, JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))), StandardCharsets.UTF_8))
                .getAsJsonArray().forEach(item -> {
                    JsonObject row = item.getAsJsonObject();
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {row.get("name").getAsString(), row, seat});
                });
        return rows;
    }

    public static final class LifeLossTrace extends Watcher {
        private final UUID caster;
        private final UUID target;
        private final List<Zone> targetZones = new ArrayList<>();

        LifeLossTrace(UUID caster, UUID target) {
            super(WatcherScope.GAME);
            this.caster = caster;
            this.target = target;
        }

        @Override public void watch(GameEvent event, Game game) {
            if (event.getType() == GameEvent.EventType.LOST_LIFE && caster.equals(event.getPlayerId())) {
                targetZones.add(game.getState().getZone(target));
            }
        }
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            observeResponse(game);
            boolean acted = super.priority(game);
            observeResponse(game);
            return acted;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private String field(String name) {
        return window.get(name).getAsString();
    }

    private JsonObject checkpoint(Game game) {
        Permanent current = game.getPermanent(targetId);
        Zone zone = game.getState().getZone(targetId);
        JsonObject state = new JsonObject();
        state.add("life", JSON.toJsonTree(Arrays.asList(
                game.getPlayer(caster.getId()).getLife(), game.getPlayer(opponent.getId()).getLife())));
        state.addProperty("stack_size", game.getStack().size());
        switch (zone) {
            case BATTLEFIELD: state.addProperty("target_zone", "Battlefield"); break;
            case GRAVEYARD: state.addProperty("target_zone", "Graveyard"); break;
            case EXILED: state.addProperty("target_zone", "Exile"); break;
            default: throw new AssertionError("unexpected target zone " + zone);
        }
        state.addProperty("same_target", targetStamp == game.getState().getZoneChangeCounter(targetId));
        state.addProperty("target_tapped", current != null && current.isTapped());
        if (current == null) {
            state.add("target_mana_value", JsonNull.INSTANCE);
        } else {
            assertEquals(opponent.getId(), current.getControllerId());
            state.addProperty("target_mana_value", current.getManaValue());
        }
        return state;
    }

    private void observeResponse(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN
                || !window.has("response") || !result.has("cast") || result.has("after_response")) return;
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell spell = (Spell) game.getStack().getFirstOrNull();
        JsonObject response = window.getAsJsonObject("response");
        if (game.getStack().size() == 2 && response.get("card").getAsString().equals(spell.getName())) {
            assertEquals(opponent.getId(), spell.getControllerId());
            if (response.get("targets_permanent").getAsBoolean()) {
                assertEquals(targetId, spell.getSpellAbility().getTargets().get(0).getFirstTarget());
            }
            sawResponse = true;
        }
        if (sawResponse && game.getStack().size() == 1 && spellId.equals(spell.getSourceId())) {
            result.add("after_response", checkpoint(game));
        }
    }

    @Test
    public void feedTheSwarm() throws Exception {
        caster = seat == 0 ? playerA : playerB;
        opponent = seat == 0 ? playerB : playerA;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Plains", 2);
        addCard(Zone.LIBRARY, opponent, "Forest", 2);
        addCard(Zone.HAND, caster, CARD);
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.BATTLEFIELD, caster, "Plains");
        window.getAsJsonArray("caster").forEach(card -> addCard(Zone.BATTLEFIELD, caster, card.getAsString()));
        window.getAsJsonArray("opponent").forEach(card -> addCard(Zone.BATTLEFIELD, opponent, card.getAsString()));
        JsonObject response = window.getAsJsonObject("response");
        if (response != null) {
            addCard(Zone.HAND, opponent, response.get("card").getAsString());
            response.getAsJsonArray("lands").forEach(land -> addCard(Zone.BATTLEFIELD, opponent, land.getAsString()));
        }

        runCode("identify the hand card and the target", 1, MAIN, caster, (info, player, game) -> {
            Card hand = player.getHand().getCards(game).stream()
                    .filter(card -> CARD.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
            spellId = hand.getId();
            handStamp = hand.getZoneChangeCounter(game);
            Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getControllerId().equals(opponent.getId()) && field("target").equals(card.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            targetId = target.getId();
            game.getState().addWatcher(new LifeLossTrace(caster.getId(), targetId));
            targetStamp = target.getZoneChangeCounter(game);
            assertEquals(window.get("mana_value").getAsInt(), target.getManaValue());
        });
        castSpell(1, MAIN, caster, CARD, field("target"));
        runCode("observe the announced target and payment", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(caster.getId(), spell.getControllerId());
            assertEquals(spellId, spell.getSourceId());
            stackStamp = game.getState().getZoneChangeCounter(spellId);
            assertNotEquals(handStamp, stackStamp);
            assertTrue(spell.getCardType(game).contains(CardType.SORCERY));
            assertTrue(spell.getColor(game).isBlack() && spell.getColor(game).getColorCount() == 1);
            SpellAbility ability = spell.getSpellAbility();
            assertEquals(1, ability.getTargets().size());
            Target target = ability.getTargets().get(0);
            assertEquals(targetId, target.getFirstTarget());
            target = target.copy();
            target.clearChosen();
            JsonElement candidates = JSON.toJsonTree(target.possibleTargets(caster.getId(), ability, game).stream()
                    .map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList()));
            assertEquals(window.get("targets"), candidates);
            Mana payment = spell.getStackAbility().getManaCostsToPay().getPayment();
            JsonObject cast = checkpoint(game);
            cast.add("candidates", candidates);
            cast.addProperty("target", game.getPermanent(targetId).getName());
            cast.addProperty("spell_mana_value", spell.getManaValue());
            cast.addProperty("mana_paid", payment.count());
            cast.addProperty("black_paid", payment.getBlack());
            result.add("cast", cast);
        });
        if (response != null) {
            String name = response.get("card").getAsString();
            String target = response.get("targets_permanent").getAsBoolean() ? field("target") : null;
            castSpell(1, MAIN, opponent, name, target, CARD);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(result.has("cast"));
        assertEquals(response != null, result.has("after_response"));
        if (response == null) result.add("after_response", JsonNull.INSTANCE);
        assertTrue(currentGame.getStack().isEmpty());
        assertEquals(Zone.GRAVEYARD, currentGame.getState().getZone(spellId));
        assertNotEquals(stackStamp, currentGame.getState().getZoneChangeCounter(spellId));
        JsonObject end = checkpoint(currentGame);
        assertEquals(window.get("destination"), end.get("target_zone"));
        assertEquals(20 - window.get("life_loss").getAsInt(), end.getAsJsonArray("life").get(0).getAsInt());
        assertEquals("Battlefield".equals(field("destination")), end.get("same_target").getAsBoolean());
        assertEquals("regeneration".equals(field("name")), end.get("target_tapped").getAsBoolean());
        List<Zone> observedZones = currentGame.getState().getWatcher(LifeLossTrace.class).targetZones;
        if (window.get("life_loss").getAsInt() == 0) {
            assertTrue(observedZones.isEmpty());
        } else {
            Zone expectedZone = Boolean.getBoolean(IO + "corrected")
                    ? currentGame.getState().getZone(targetId) : Zone.BATTLEFIELD;
            assertEquals(Arrays.asList(expectedZone), observedZones);
        }
        System.out.println("MagicAI life-loss target zone " + field("name") + "-" + (seat == 0 ? "One" : "Two")
                + " " + observedZones);
        result.add("final", end);
        Files.write(Paths.get(System.getProperty(IO + "output"),
                field("name") + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
