package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.CardStateName;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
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

public class MagicAiCounterbalanceTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String BALANCE = "Counterbalance";
    private static final String BOLT = "Lightning Bolt";
    private static final String VEIL = "Veil of Summer";
    private static final String PETAL = "Lotus Petal";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.counterbalance.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) {
                rows.add(new Object[]{window.getAsJsonObject(), seat});
            }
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

    private static void cast(Game game, Player actor, SpellAbility ability, Consumer<SpellAbility> announce) {
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay(), ability.getDescription());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, announce), ability.getDescription());
        settle(game);
    }

    private static boolean live(Game game, SpellAbility spell) {
        return game.getStack().getInstanceMatchingSpellAbilityID(spell) != null;
    }

    private static final class Trace {
        SpellAbility spell;
        final JsonArray choices = new JsonArray();
        final List<String> controllerReveals = new ArrayList<>();
        boolean veilDeclined;
    }

    @Test(dataProvider = "windows")
    public void counterbalance(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var watcher = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        watcher.setLife(20, null);
        String card = input.get("card").getAsString();
        String half = input.has("half") ? input.get("half").getAsString() : null;
        var hand = addCardToZone(card, caster, ZoneType.Hand);
        addCardToZone("Island", caster, ZoneType.Library);
        int mana = input.get("mana").getAsInt();
        for (int i = 0; i < mana; i++) addCard("Mountain", caster);
        int copies = input.has("copies") ? input.get("copies").getAsInt() : 1;
        var sources = new ArrayList<Integer>();
        for (int i = 0; i < copies; i++) sources.add(addCard(BALANCE, watcher).getId());
        Card top = input.get("top").isJsonNull() ? null
                : addCardToZone(input.get("top").getAsString(), watcher, ZoneType.Library);
        if (input.has("x")) addCard(PETAL, watcher);

        var trace = new Trace();
        var answers = input.getAsJsonArray("choices");
        watcher.dangerouslySetController(new PlayerControllerAi(game, watcher, watcher.getLobbyPlayer()) {
            @Override public boolean confirmTrigger(WrappedAbility ability) {
                assertTrue(sources.contains(ability.getHostCard().getId()));
                assertSame(ability.getActivatingPlayer(), watcher);
                assertFalse(ability.usesTargeting());
                if (trace.spell == null) {
                    assertTrue(input.has("veil"));
                    assertFalse(trace.veilDeclined);
                    trace.veilDeclined = true;
                    return false;
                }
                int index = trace.choices.size();
                boolean reveal = top == null ? mana == 0 : answers.get(index).getAsBoolean();
                var choice = new JsonObject();
                choice.addProperty("spell_on_stack", live(game, trace.spell));
                choice.addProperty("reveal", reveal);
                choice.add("revealed", new JsonArray());
                trace.choices.add(choice);
                return reveal;
            }

            @Override public void reveal(CardCollectionView cards, ZoneType zone, Player owner,
                                         String prefix, boolean suffix) {
                assertSame(owner, watcher);
                assertEquals(zone, ZoneType.Library);
                assertEquals(cards.size(), 1);
                assertNotNull(top);
                assertEquals(cards.getFirst().getId(), top.getId());
                trace.controllerReveals.add(cards.getFirst().getName());
            }
        });
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public void reveal(CardCollectionView cards, ZoneType zone, Player owner,
                                         String prefix, boolean suffix) {
                assertSame(owner, watcher);
                assertEquals(zone, ZoneType.Library);
                assertEquals(cards.size(), 1);
                assertNotNull(top);
                assertEquals(cards.getFirst().getId(), top.getId());
                var choice = trace.choices.get(trace.choices.size() - 1).getAsJsonObject();
                assertTrue(choice.get("reveal").getAsBoolean());
                choice.getAsJsonArray("revealed").add(cards.getFirst().getName());
            }
        });

        if (input.has("veil")) {
            var veil = addCardToZone(VEIL, caster, ZoneType.Hand);
            addCard("Forest", caster);
            settle(game);
            cast(game, caster, veil.getFirstSpellAbility(), played -> {});
            assertEquals(game.getStack().size(), 2);
            resolve(game);
            assertTrue(trace.veilDeclined);
            resolve(game);
            assertTrue(game.getStack().isEmpty());
        }

        settle(game);
        var ability = half == null ? hand.getFirstSpellAbility()
                : hand.getState(half.equals("Rough") ? CardStateName.LeftSplit : CardStateName.RightSplit)
                    .getFirstSpellAbility();
        cast(game, caster, ability, played -> {
            if (input.has("x")) played.setXManaCostPaid(input.get("x").getAsInt());
            if (card.equals(BOLT)) {
                assertTrue(played.canTarget(watcher));
                played.getTargets().add(watcher);
            }
        });
        var triggerSources = new ArrayList<Integer>();
        for (var entry : game.getStack()) {
            var item = entry.getSpellAbility();
            if (item.isSpell()) {
                assertNull(trace.spell);
                assertEquals(item.getHostCard().getId(), hand.getId());
                assertSame(item.getActivatingPlayer(), caster);
                trace.spell = item;
            } else {
                assertTrue(item.isTrigger());
                assertSame(item.getActivatingPlayer(), watcher);
                assertFalse(item.usesTargeting());
                triggerSources.add(item.getHostCard().getId());
            }
        }
        assertNotNull(trace.spell);
        assertEquals(triggerSources.stream().sorted().toList(), sources.stream().sorted().toList());
        assertEquals(game.getStack().size(), copies + 1);
        var announced = new JsonObject();
        announced.addProperty("name", trace.spell.getHostCard().getName());
        announced.addProperty("mana_value", trace.spell.getHostCard().getCMC());
        if (input.has("x")) announced.addProperty("x", trace.spell.getXManaCostPaid());
        else announced.add("x", JsonNull.INSTANCE);
        announced.addProperty("mana_paid", trace.spell.getPayingMana().size());
        announced.addProperty("triggers", triggerSources.size());

        for (int i = 0; i < copies; i++) {
            assertTrue(game.getStack().peekAbility().isTrigger());
            resolve(game);
        }
        assertEquals(trace.controllerReveals, trace.choices.asList().stream()
                .flatMap(row -> row.getAsJsonObject().getAsJsonArray("revealed").asList().stream())
                .map(value -> value.getAsString()).toList());
        boolean countered = !live(game, trace.spell);
        if (!countered) {
            assertEquals(game.getStack().size(), 1);
            resolve(game);
        }
        assertTrue(game.getStack().isEmpty());
        if (top != null) assertEquals(watcher.getCardsIn(ZoneType.Library).getFirst().getId(), top.getId());
        var finalCard = game.getCardState(hand);
        assertSame(finalCard.getOwner(), caster);
        var settled = new JsonObject();
        settled.addProperty("countered", countered);
        settled.add("life", JSON.toJsonTree(List.of(caster.getLife(), watcher.getLife())));
        String zone = game.getZoneOf(finalCard).getZoneType().name();
        settled.addProperty("spell_zone", zone.substring(0, 1) + zone.substring(1).toLowerCase(Locale.ROOT));
        settled.addProperty("library_size", watcher.getCardsIn(ZoneType.Library).size());
        settled.addProperty("petal_on_board", watcher.getCardsIn(ZoneType.Battlefield).stream()
                .filter(permanent -> permanent.getName().equals(PETAL)).count());
        var result = new JsonObject();
        result.add("cast", announced);
        result.add("choices", trace.choices);
        result.add("settled", settled);
        Files.writeString(Path.of(System.getProperty("magicai.counterbalance.output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }
}
