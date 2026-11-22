package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.event.GameEventCardTapped;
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
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiSoulGuideLanternTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Soul-Guide Lantern";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.lantern.input"))))
                .getAsJsonArray().forEach(entry -> {
                    for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{entry.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    public static final class TapTrace {
        private final int card;
        private final List<Integer> controllers = new ArrayList<>();

        TapTrace(Card card) { this.card = card.getId(); }

        @Subscribe public void tapped(GameEventCardTapped event) {
            if (event.tapped() && event.card().getId() == card) {
                controllers.add(event.card().getController().getId());
            }
        }
    }

    private static boolean flag(JsonObject window, String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private static JsonObject zones(Player a, Player b) {
        var seats = List.of(a, b);
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone == ZoneType.Graveyard ? "graveyards" : "exile", JSON.toJsonTree(
                    seats.stream().map(p -> p.getCardsIn(zone).stream()
                            .filter(c -> c.getOwner() == p).map(Card::getName).sorted().toList()).toList()));
        }
        result.add("hand_sizes", JSON.toJsonTree(seats.stream().map(p -> p.getCardsIn(ZoneType.Hand).size()).toList()));
        result.add("library_sizes", JSON.toJsonTree(seats.stream().map(p -> p.getCardsIn(ZoneType.Library).size()).toList()));
        result.add("life", JSON.toJsonTree(seats.stream().map(Player::getLife).toList()));
        return result;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility play(Game game, Player actor, SpellAbility ability, Consumer<SpellAbility> targets) {
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, targets));
        settle(game);
        return game.getStack().peekAbility();
    }

    private static void mana(Game game, Player actor, Card land) {
        game.getPhaseHandler().setPriority(actor);
        var ability = land.getManaAbilities().getFirst();
        ability.setActivatingPlayer(actor);
        assertTrue(ComputerUtil.playNoStack(actor, ability, game, false));
    }

    private void requireNewZone(Game game, Card card, ZoneType zone, long oldStamp) {
        var current = game.getCardState(card);
        assertTrue(current.isInZone(zone));
        assertNotEquals(current.getGameTimestamp(), oldStamp);
    }

    @Test(dataProvider = "windows")
    public void lantern(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        var hand = addCardToZone(CARD, a, ZoneType.Hand);
        addCardToZone("Counterspell", a, ZoneType.Hand);
        addCardToZone("Forest", b, ZoneType.Hand);
        addCardToZone("Swamp", a, ZoneType.Library);
        addCardToZone("Plains", b, ZoneType.Library);
        var lands = addCards("Island", 2, a);
        var island = addCard("Island", b);
        var mountain = addCard("Mountain", b);
        window.getAsJsonArray("own").forEach(c -> addCardToZone(c.getAsString(), a, ZoneType.Graveyard));
        window.getAsJsonArray("opponent").forEach(c -> addCardToZone(c.getAsString(), b, ZoneType.Graveyard));
        if (flag(window, "leyline")) addCard("Leyline of the Void", b);
        if (flag(window, "thrull")) addCard("Doorkeeper Thrull", b);
        boolean draw = flag(window, "draw");
        String response = window.has("response") ? window.get("response").getAsString() : "";
        var reply = switch (response) {
            case "vacuum" -> addCard("Ghost Vacuum", b);
            case "stifle" -> addCardToZone("Stifle", b, ZoneType.Hand);
            case "bolt" -> addCardToZone("Lightning Bolt", b, ZoneType.Hand);
            default -> null;
        };
        String targetName = window.has("target") ? window.get("target").getAsString() : null;

        var candidates = new ArrayList<String>();
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                for (var ability : abilities) {
                    assertEquals(ability.getHostCard().getName(), CARD);
                    assertSame(ability.getActivatingPlayer(), a);
                    assertEquals(ability.getMinTargets(), 1);
                    assertEquals(ability.getMaxTargets(), 1);
                    var options = ability.getTargetRestrictions().getAllCandidates(ability);
                    options.forEach(c -> candidates.add(c.getName()));
                    if (options.isEmpty()) {
                        super.orderAndPlaySimultaneousSa(List.of(ability));
                        continue;
                    }
                    var target = options.stream().filter(c -> c.getName().equals(targetName))
                            .findFirst().orElseThrow();
                    ability.resetTargets();
                    ability.getTargets().add(target);
                    assertTrue(game.getStack().hasLegalTargeting(ability));
                    assertTrue(ComputerUtil.playStack(ability, a, game));
                }
            }
        });
        settle(game);

        mana(game, a, lands.get(0));
        var spell = play(game, a, hand.getFirstSpellAbility(), ignored -> {});
        assertTrue(spell.isSpell());
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(a.getCardsIn(ZoneType.Hand).contains(hand));
        var cast = new JsonObject();
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        long stackStamp = spell.getHostCard().getGameTimestamp();

        resolve(game);
        requireNewZone(game, hand, ZoneType.Battlefield, stackStamp);
        var source = game.getCardState(hand);
        long battlefieldStamp = source.getGameTimestamp();
        assertSame(source.getController(), a);
        assertFalse(source.isTapped());
        assertEquals(game.getStack().size(), targetName == null ? 0 : 1);
        var entry = zones(a, b);
        entry.add("legal_targets", JSON.toJsonTree(candidates.stream().sorted().toList()));
        if (targetName != null) {
            var trigger = game.getStack().peekAbility();
            assertTrue(trigger.isTrigger());
            assertSame(trigger.getActivatingPlayer(), a);
            assertEquals(trigger.getHostCard().getId(), source.getId());
            var target = trigger.getTargets().getFirstTargetedCard();
            assertEquals(target.getName(), targetName);
            entry.addProperty("target", target.getName());
            long graveStamp = target.getGameTimestamp();
            if (response.equals("vacuum")) {
                var vacuum = reply.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.ChangeZone)
                        .findFirst().orElseThrow();
                play(game, b, vacuum, ability -> {
                    ability.getTargets().add(target);
                    assertTrue(game.getStack().hasLegalTargeting(ability));
                });
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                requireNewZone(game, target, ZoneType.Exile, graveStamp);
                graveStamp = game.getCardState(target).getGameTimestamp();
            }
            resolve(game);
            var exiled = game.getCardState(target);
            assertTrue(exiled.isInZone(ZoneType.Exile));
            if (response.equals("vacuum")) assertEquals(exiled.getGameTimestamp(), graveStamp);
            else assertNotEquals(exiled.getGameTimestamp(), graveStamp);
        }
        assertTrue(game.getStack().isEmpty());
        var entryFinal = zones(a, b);

        var abilities = source.getSpellAbilities().stream().filter(SpellAbility::isAbility).toList();
        var costs = abilities.stream().map(sa -> sa.getPayCosts().getTotalMana().getCMC()).sorted().toList();
        assertEquals(costs, List.of(0, 1));
        entry.add("activation_costs", JSON.toJsonTree(costs));
        var ability = abilities.stream().filter(sa -> sa.getApi() == (draw ? ApiType.Draw : ApiType.ChangeZoneAll))
                .findFirst().orElseThrow();
        var tap = new TapTrace(source);
        game.subscribeToEvents(tap);
        if (draw) mana(game, a, lands.get(1));
        var activation = play(game, a, ability, ignored -> {});
        assertEquals(tap.controllers, List.of(a.getId()));
        assertEquals(game.getStack().size(), 1);
        assertTrue(activation.isAbility() && !activation.isTrigger() && !activation.usesTargeting());
        assertSame(activation.getActivatingPlayer(), a);
        assertEquals(activation.getHostCard().getGameTimestamp(), battlefieldStamp);
        var zone = flag(window, "leyline") ? ZoneType.Exile : ZoneType.Graveyard;
        requireNewZone(game, source, zone, battlefieldStamp);
        var paid = zones(a, b);
        paid.addProperty("mana_paid", activation.getPayingMana().size());
        paid.addProperty("targets", activation.getTargets().size());
        paid.addProperty("stack_size", game.getStack().size());

        if (response.equals("stifle")) {
            mana(game, b, island);
            play(game, b, reply.getFirstSpellAbility(), sa -> {
                sa.getTargets().add(activation);
                assertTrue(game.getStack().hasLegalTargeting(sa));
            });
            assertEquals(game.getStack().size(), 2);
            resolve(game);
        } else if (response.equals("bolt")) {
            mana(game, b, mountain);
            play(game, b, reply.getFirstSpellAbility(), sa -> {
                sa.getTargets().add(a);
                assertTrue(game.getStack().hasLegalTargeting(sa));
            });
            assertEquals(game.getStack().size(), 2);
            resolve(game);
        }
        var beforeResolution = zones(a, b);
        if (!response.equals("stifle")) {
            assertEquals(game.getStack().size(), 1);
            var affected = b.getCardsIn(ZoneType.Graveyard).stream().toList();
            resolve(game);
            if (!draw) {
                for (var card : affected) requireNewZone(game, card, ZoneType.Exile, card.getGameTimestamp());
            }
        }
        assertTrue(game.getStack().isEmpty());

        var result = new JsonObject();
        result.add("cast", cast);
        result.add("entry", entry);
        result.add("entry_final", entryFinal);
        result.add("activation", paid);
        result.add("before_resolution", beforeResolution);
        result.add("final", zones(a, b));
        Files.writeString(Path.of(System.getProperty("magicai.lantern.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
