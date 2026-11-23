package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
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
import java.util.List;
import java.util.function.Consumer;
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiSnapcasterMageTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.snapcaster.";
    private static final String MAGE = "Snapcaster Mage";
    private static final String CRYPT = "Tormod's Crypt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var cases = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(entry -> {
                    for (int seat : new int[]{0, 1}) cases.add(new Object[]{entry.getAsJsonObject(), seat});
                });
        return cases.toArray(Object[][]::new);
    }

    private static String field(JsonObject row, String key) {
        return row.has(key) && !row.get(key).isJsonNull() ? row.get(key).getAsString() : "";
    }

    private static boolean flag(JsonObject row, String key) {
        return row.has(key) && row.get(key).getAsBoolean();
    }

    private static List<String> names(Stream<Card> cards) {
        return cards.map(Card::getName).sorted().toList();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility play(Player actor, SpellAbility ability, Consumer<SpellAbility> target) {
        var game = actor.getGame();
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, target));
        return game.getStack().peekAbility();
    }

    private static SpellAbility offer(Card grave, Player actor) {
        if (grave == null || !grave.isInZone(ZoneType.Graveyard)) return null;
        return grave.getAllPossibleAbilities(actor, false).stream()
                .filter(SpellAbility::isFlashback).peek(sa -> sa.setActivatingPlayer(actor))
                .filter(SpellAbility::canPlay).findFirst().orElse(null);
    }

    @Test(dataProvider = "windows")
    public void flashback(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        var active = flag(input, "opponent_turn") ? b : a;
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, active, 1);
        a.setLife(20, null);
        b.setLife(20, null);
        for (var player : List.of(a, b)) {
            for (int i = 0; i < 3; i++) addCardToZone("Island", player, ZoneType.Library);
            addCardToZone("Forest", player, ZoneType.Hand);
        }
        for (int i = 0; i < 3; i++) addCard("Island", a);
        for (int i = 0; i < 2; i++) addCard("Mountain", a);
        var hand = addCardToZone(MAGE, a, ZoneType.Hand);
        addCardToZone("Island", a, ZoneType.Graveyard);
        addCardToZone("Grizzly Bears", a, ZoneType.Graveyard);
        addCardToZone("Spell Pierce", b, ZoneType.Graveyard);
        String name = field(input, "card");
        Card grave = name.isEmpty() ? null : addCardToZone(name, a, ZoneType.Graveyard);
        long graveStamp = grave == null ? -1 : grave.getGameTimestamp();
        if (grave != null) addCardToZone("Ponder", a, ZoneType.Graveyard);
        String permanent = field(input, "permanent");
        if (!permanent.isEmpty()) addCard(permanent, b);
        String response = field(input, "response");
        Card answer = response.isEmpty() || response.equals(CRYPT) ? null : addCardToZone(response, b, ZoneType.Hand);
        if (answer != null) {
            int mana = response.equals("Sink into Stupor") ? 3 : 2;
            for (int i = 0; i < mana; i++) addCard("Island", b);
        }
        Card crypt = response.equals(CRYPT) ? addCard(CRYPT, b) : null;
        var trace = new JsonObject();
        trace.add("target_candidates", JSON.toJsonTree(List.of()));
        trace.add("chosen", JsonNull.INSTANCE);
        trace.add("flashback_cast", JsonNull.INSTANCE);
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                for (var ability : abilities) {
                    assertEquals(ability.getHostCard().getName(), MAGE);
                    assertSame(ability.getActivatingPlayer(), a);
                    assertEquals(ability.getMinTargets(), 1);
                    var candidates = Stream.concat(a.getCardsIn(ZoneType.Graveyard).stream(),
                            b.getCardsIn(ZoneType.Graveyard).stream()).filter(ability::canTarget).toList();
                    trace.add("target_candidates", JSON.toJsonTree(names(candidates.stream())));
                    if (candidates.isEmpty()) {
                        super.orderAndPlaySimultaneousSa(List.of(ability));
                        continue;
                    }
                    assertTrue(candidates.contains(grave));
                    ability.resetTargets();
                    ability.getTargets().add(grave);
                    assertTrue(game.getStack().hasLegalTargeting(ability));
                    assertTrue(ComputerUtil.playStack(ability, a, game));
                }
            }
        });
        settle(game);
        var castMage = play(a, hand.getFirstSpellAbility(), null);
        assertNotSame(castMage.getHostCard(), hand);
        assertTrue(castMage.getHostCard().isInZone(ZoneType.Stack));
        long mageStackStamp = castMage.getHostCard().getGameTimestamp();
        assertEquals(castMage.getPayingMana().size(), 2);
        resolve(game);
        var mage = game.getCardState(hand);
        assertTrue(mage.isInPlay());
        assertNotEquals(mage.getGameTimestamp(), mageStackStamp);
        assertSame(mage.getController(), a);
        assertEquals(mage.getNetPower(), 2);
        assertEquals(mage.getNetToughness(), 1);

        if (!game.getStack().isEmpty()) {
            assertEquals(game.getStack().size(), 1);
            var trigger = game.getStack().peekAbility();
            assertTrue(trigger.isTrigger());
            assertEquals(trigger.getHostCard().getGameTimestamp(), mage.getGameTimestamp());
            assertEquals(trigger.getTargets().getTargetCards().getFirst().getGameTimestamp(), graveStamp);
            trace.addProperty("chosen", trigger.getTargets().getTargetCards().getFirst().getName());
            if (crypt != null) {
                var activation = crypt.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.ChangeZoneAll)
                        .findFirst().orElseThrow();
                play(b, activation, sa -> {
                    assertTrue(sa.canTarget(a));
                    sa.getTargets().add(a);
                });
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                assertEquals(game.getStack().size(), 1);
            }
            resolve(game);
        }

        phase.setPriority(a);
        var flashback = offer(grave == null ? null : game.getCardState(grave), a);
        String file = field(input, "name") + (seat == 0 ? "-One.json" : "-Two.json");
        boolean playable = flashback != null;
        if (permanent.equals("Grafdigger's Cage")) {
            // Forge checks origin-based restrictions when the cast is announced.
            assertNotNull(flashback);
            flashback.resetTargets();
            flashback.getTargets().add(b);
            long tapped = a.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isTapped).count();
            playable = ComputerUtil.playStack(flashback, a, game);
            assertFalse(playable);
            assertTrue(game.getStack().isEmpty());
            var remaining = game.getCardState(grave);
            assertTrue(remaining.isInZone(ZoneType.Graveyard));
            assertEquals(remaining.getGameTimestamp(), graveStamp);
            assertEquals(a.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isTapped).count(), tapped);
            var probe = new JsonObject();
            probe.addProperty("preliminary_offer", true);
            probe.addProperty("announcement_accepted", playable);
            Files.writeString(Path.of(System.getProperty(IO + "output"), "..", "candidate-probes", file),
                    JSON.toJson(probe));
        }
        trace.addProperty("offer", playable);
        if (input.has("payment")) {
            assertNotNull(flashback);
            var spell = play(a, flashback, sa -> {
                assertTrue(sa.canTarget(b));
                sa.getTargets().add(b);
            });
            assertTrue(spell.isFlashback());
            assertSame(spell.getActivatingPlayer(), a);
            assertEquals(spell.getTargets().getFirstTargetedPlayer(), b);
            assertNotSame(spell.getHostCard(), grave);
            assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
            long stackStamp = spell.getHostCard().getGameTimestamp();
            var payment = new JsonObject();
            payment.addProperty("mana_paid", spell.getPayingMana().size());
            payment.addProperty("mana_value", spell.getHostCard().getCMC());
            trace.add("flashback_cast", payment);
            if (answer != null) {
                play(b, answer.getFirstSpellAbility(), sa -> {
                    assertTrue(sa.canTargetSpellAbility(spell));
                    sa.getTargets().add(spell);
                });
                resolve(game);
            }
            if (!game.getStack().isEmpty()) resolve(game);
            var exiled = game.getCardState(grave);
            assertTrue(exiled.isInZone(ZoneType.Exile));
            assertNotEquals(exiled.getGameTimestamp(), stackStamp);
        }
        assertTrue(game.getStack().isEmpty());
        trace.add("life", JSON.toJsonTree(List.of(a.getLife(), b.getLife())));
        trace.add("graveyards", JSON.toJsonTree(List.of(
                names(a.getCardsIn(ZoneType.Graveyard).stream()), names(b.getCardsIn(ZoneType.Graveyard).stream()))));
        trace.add("exile", JSON.toJsonTree(List.of(a, b).stream().map(owner -> names(
                game.getCardsIn(ZoneType.Exile).stream().filter(card -> card.getOwner().equals(owner)))).toList()));

        if (flag(input, "cleanup")) {
            phase.devModeSet(PhaseType.END_OF_TURN, active);
            assertTrue(phase.devAdvanceToPhase(PhaseType.CLEANUP));
            assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.UPKEEP, null));
            settle(game);
            phase.setPriority(a);
            trace.addProperty("after_cleanup_offer", offer(game.getCardState(grave), a) != null);
        }
        Files.writeString(Path.of(System.getProperty(IO + "output"), file), JSON.toJson(trace));
    }
}
