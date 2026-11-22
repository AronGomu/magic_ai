package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.SpellAbility;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.cards.Card;
import mage.choices.Choice;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiSnuffOutTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.snuffout.";
    private static final String SNUFF = "Snuff Out";
    private static final String PAY_LIFE = "Cast with alternative cost: Pay 4 life";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject window;
    private final int seat;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID handId;
    private UUID targetId;
    private int targetStamp;
    private int handStamp;
    private int stackStamp;
    private boolean sawResponse;
    private boolean costMenu;
    private boolean choseLife;

    public MagicAiSnuffOutTest(String name, JsonObject window, int seat) {
        this.window = window;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(item -> {
            JsonObject row = item.getAsJsonObject();
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{row.get("name").getAsString(), row, seat});
        });
        return rows;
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

        @Override public boolean choose(Outcome outcome, Choice choice, Game game) {
            if (!"You may choose an alternative cost".equals(choice.getMessage())) {
                return super.choose(outcome, choice, game);
            }
            assertEquals(caster.getId(), getId());
            assertFalse(costMenu);
            assertTrue(choice.getKeyChoices().values().stream().anyMatch(option -> option.startsWith(PAY_LIFE)));
            assertTrue(super.choose(outcome, choice, game));
            choseLife = choice.getKeyChoices().get(choice.getChoiceKey()).startsWith(PAY_LIFE);
            costMenu = true;
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private String field(String name) {
        return window.get(name).getAsString();
    }

    private static Zone zone(String name) {
        return name.equals("Exile") ? Zone.EXILED : Zone.valueOf(name.toUpperCase(Locale.ROOT));
    }

    private void prepare(TestPlayer player, JsonArray entries) {
        entries.forEach(entry -> {
            JsonArray row = entry.getAsJsonArray();
            String name = row.get(0).getAsString();
            addCard(zone(row.get(1).getAsString()), player, name, 1,
                    player == caster && window.has("tap_sea") && "Underground Sea".equals(name));
        });
    }

    private Card hand(Game game) {
        return game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> SNUFF.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
    }

    private SpellAbility printed(Card card) {
        SpellAbility spell = card.getSpellAbility().copy();
        spell.setControllerId(caster.getId());
        return spell;
    }

    private JsonArray targets(Game game, SpellAbility spell) {
        return JSON.toJsonTree(spell.getTargets().get(0).possibleTargets(caster.getId(), spell, game).stream()
                .map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList())).getAsJsonArray();
    }

    private JsonObject board(Game game) {
        Permanent target = game.getPermanent(targetId);
        boolean present = target != null;
        JsonObject state = new JsonObject();
        assertEquals(present, targetStamp == game.getState().getZoneChangeCounter(targetId));
        state.addProperty("target_present", present);
        state.addProperty("target_black", present && target.getColor(game).isBlack());
        state.addProperty("target_tapped", present && target.isTapped());
        List<Player> players = Arrays.asList(game.getPlayer(caster.getId()), game.getPlayer(opponent.getId()));
        state.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).collect(Collectors.toList())));
        state.add("graveyard", JSON.toJsonTree(players.stream().map(player -> player.getGraveyard().getCards(game)
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("exile", JSON.toJsonTree(players.stream().map(player -> game.getExile().getCardsOwned(game, player.getId())
                .stream().map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private void observeResponse(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN || !result.has("cast")
                || !window.has("response") || result.has("after_response")) return;
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        if (game.getStack().size() == 2 && field("response").equals(top.getName())) {
            assertEquals(opponent.getId(), top.getControllerId());
            assertEquals(targetId, top.getSpellAbility().getTargets().get(0).getFirstTarget());
            sawResponse = true;
        }
        if (sawResponse && game.getStack().size() == 1 && handId.equals(top.getSourceId())) {
            result.add("after_response", board(game));
        }
    }

    @Test
    public void snuffOut() throws Exception {
        caster = seat == 0 ? playerA : playerB;
        opponent = seat == 0 ? playerB : playerA;
        activePlayer = window.has("off_turn") ? opponent : caster;
        int initialLife = window.has("life") ? window.get("life").getAsInt() : 20;
        setLife(caster, initialLife);
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Forest", 2);
        addCard(Zone.LIBRARY, opponent, "Mountain", 2);
        addCard(Zone.HAND, caster, SNUFF);
        prepare(caster, window.getAsJsonArray("caster"));
        prepare(opponent, window.getAsJsonArray("opponent"));
        boolean blocked = "Blocked".equals(field("payment"));
        boolean life = "Life".equals(field("payment"));
        boolean alternative = window.get("alternative").getAsBoolean();
        runCode("initial targets", 1, MAIN, caster, (info, player, game) -> {
            Card card = hand(game);
            assertTrue(card.getCardType(game).contains(CardType.INSTANT) && card.getColor(game).isBlack());
            assertEquals(4, card.getManaValue());
            handId = card.getId();
            handStamp = card.getZoneChangeCounter(game);
            Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> field("target").equals(p.getName())).findFirst().orElseThrow(AssertionError::new);
            targetId = target.getId();
            targetStamp = target.getZoneChangeCounter(game);
            if (window.has("tap_sea")) {
                assertTrue(game.getBattlefield().getAllActivePermanents().stream().anyMatch(land ->
                        "Underground Sea".equals(land.getName()) && land.isTapped()));
            }
            result.add("targets", targets(game, printed(card)));
            assertEquals(window.get("targets"), result.get("targets"));
        });
        if (window.has("before")) castSpell(1, MAIN, caster, field("before"), field("target"), true);
        runCode("ready targets and cost choices", 1, MAIN, caster, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            Card card = hand(game);
            SpellAbility spell = printed(card);
            result.add("ready_targets", targets(game, spell));
            assertEquals(window.get(window.has("ready_targets") ? "ready_targets" : "targets"), result.get("ready_targets"));
            AlternativeCostSourceAbility cost = card.getAbilities(game).stream()
                    .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                    .findFirst().orElseThrow(AssertionError::new);
            boolean available = cost.isAvailable(spell, game) && cost.canActivateAlternativeCostsNow(spell, game);
            assertEquals(alternative, available);
            result.addProperty("alternative", available);
            if (blocked) assertFalse(game.getPlayer(caster.getId()).getPlayable(game, false).stream()
                    .anyMatch(ability -> handId.equals(ability.getSourceId())));
        });
        if (!blocked) {
            castSpell(1, MAIN, caster, SNUFF, field("target"));
            if (alternative) setChoice(caster, life ? PAY_LIFE : "Cast with no alternative cost:");
            runCode("paid spell", 1, MAIN, caster, (info, player, game) -> {
                assertEquals(1, game.getStack().size());
                Spell spell = (Spell) game.getStack().peek();
                assertEquals(handId, spell.getSourceId());
                assertEquals(caster.getId(), spell.getControllerId());
                stackStamp = game.getState().getZoneChangeCounter(handId);
                assertNotEquals(handStamp, stackStamp);
                assertTrue(spell.getCardType(game).contains(CardType.INSTANT) && spell.getColor(game).isBlack());
                assertEquals(1, spell.getSpellAbility().getTargets().get(0).getTargets().size());
                assertEquals(targetId, spell.getSpellAbility().getTargets().get(0).getFirstTarget());
                Permanent target = game.getPermanent(targetId);
                JsonObject paid = new JsonObject();
                paid.addProperty("mana_value", spell.getManaValue());
                paid.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
                paid.addProperty("black_paid", spell.getStackAbility().getManaCostsToPay().getPayment().getBlack());
                paid.addProperty("life_paid", initialLife - game.getPlayer(caster.getId()).getLife());
                paid.addProperty("target_controller", target.getControllerId().equals(caster.getId()) ? "caster" : "opponent");
                paid.addProperty("stack_size", game.getStack().size());
                result.add("cast", paid);
            });
        }
        if (window.has("response")) castSpell(1, MAIN, opponent, field("response"), field("target"), SNUFF);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertEquals(!blocked, result.has("cast"));
        assertEquals(!blocked && alternative, costMenu);
        assertEquals(life, choseLife);
        assertEquals(window.has("response"), result.has("after_response"));
        assertTrue(currentGame.getStack().isEmpty());
        assertEquals(zone(field("end_zone")), currentGame.getState().getZone(targetId));
        if (blocked) {
            assertEquals(Zone.HAND, currentGame.getState().getZone(handId));
        } else {
            assertNotEquals(stackStamp, currentGame.getState().getZoneChangeCounter(handId));
            boolean replaced = field("name").equals("graveyard-replacement");
            assertEquals(replaced ? Zone.EXILED : Zone.GRAVEYARD, currentGame.getState().getZone(handId));
            if (replaced) {
                for (UUID id : Arrays.asList(handId, targetId)) {
                    assertEquals(1, currentGame.getCard(id).getCounters(currentGame).getCount(CounterType.VOID));
                }
            }
        }
        result.add("settled", board(currentGame));
        String file = field("name") + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), file), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
