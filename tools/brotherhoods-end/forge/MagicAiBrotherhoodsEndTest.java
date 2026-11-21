package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.effects.CharmEffect;
import forge.game.card.Card;
import forge.game.card.CounterEnumType;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.AbilitySub;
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
import java.util.TreeMap;
import java.util.function.Function;

import static org.testng.Assert.*;

public class MagicAiBrotherhoodsEndTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String END = "Brotherhood's End";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Path.of(System.getProperty("magicai.brotherhoods-end.input"));
        JsonParser.parseString(Files.readString(input)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static JsonObject publicState(Game game, Player caster, Player opponent) {
        var result = new JsonObject();
        var players = List.of(caster, opponent);
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            result.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(players.stream()
                    .map(player -> game.getCardsIn(zone).stream().filter(card -> card.getOwner() == player)
                            .map(Card::getName).sorted().toList()).toList()));
        }
        for (var key : List.of("damage", "loyalty", "mana_values")) {
            Function<Card, Integer> counter = switch (key) {
                case "damage" -> card -> card.getDamage() > 0 ? card.getDamage() : null;
                case "loyalty" -> card -> card.getType().isPlaneswalker() ? card.getCurrentLoyalty() : null;
                default -> Card::getCMC;
            };
            result.add(key, JSON.toJsonTree(players.stream().map(player -> {
                var values = new TreeMap<String, Integer>();
                for (var card : game.getCardsIn(ZoneType.Battlefield)) {
                    if (card.getOwner() == player) {
                        var value = counter.apply(card);
                        if (value != null) values.put(card.getName(), value);
                    }
                }
                return values;
            }).toList()));
        }
        result.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        result.addProperty("stack_size", game.getStack().size());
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

    private static SpellAbility cast(Game game, Player actor, Card card, SpellAbility target) {
        game.getPhaseHandler().setPriority(actor);
        var ability = card.getFirstSpellAbility();
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, played -> {
            if (target != null) {
                assertTrue(played.canTargetSpellAbility(target));
                played.getTargets().add(target);
            }
        }));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertTrue(stacked.isSpell());
        assertEquals(stacked.getHostCard().getId(), card.getId());
        return stacked;
    }

    private static JsonObject spellState(SpellAbility spell, List<AbilitySub> choices, int mode) {
        var chosen = spell.getSubAbility();
        assertNotNull(chosen);
        assertNull(chosen.getSubAbility());
        var modeIndex = choices.stream().map(SpellAbility::getApi).toList().indexOf(chosen.getApi());
        assertEquals(modeIndex, mode);
        assertTrue(spell.getTargets().isEmpty());
        assertTrue(chosen.getTargets().isEmpty());
        var state = new JsonObject();
        state.addProperty("mode", modeIndex);
        state.addProperty("mana_value", spell.getHostCard().getCMC());
        state.add("targets", JSON.toJsonTree(List.of()));
        return state;
    }

    private void addPermanents(JsonObject window, String key, Player player) {
        window.getAsJsonArray(key).forEach(entry -> {
            var card = addCard(entry.getAsString(), player);
            // AITest inserts the board directly, so give planeswalkers their printed counters.
            if (card.getType().isPlaneswalker()) {
                card.setCounters(CounterEnumType.LOYALTY, Integer.parseInt(card.getBaseLoyalty()));
            }
        });
    }

    @Test(dataProvider = "windows")
    public void brotherhoodsEnd(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var mode = window.get("mode").getAsInt();
        var name = window.get("name").getAsString();
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        var selectedModes = new ArrayList<Integer>();
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public List<AbilitySub> chooseModeForAbility(SpellAbility source,
                    List<AbilitySub> possible, int min, int max, boolean repeat) {
                assertEquals(source.getHostCard().getName(), END);
                assertEquals(min, 1);
                assertEquals(max, 1);
                var choices = source.getAdditionalAbilityList("Choices");
                var choice = choices.get(mode);
                assertTrue(possible.contains(choice));
                selectedModes.add(choices.indexOf(choice));
                return new ArrayList<>(List.of(choice));
            }
        });
        var hand = addCardToZone(END, caster, ZoneType.Hand);
        var mountains = addCards("Mountain", 2, caster);
        var island = addCard("Island", caster);
        addCardToZone("Lightning Bolt", opponent, ZoneType.Hand);
        addCardToZone("Swamp", caster, ZoneType.Library);
        addCardToZone("Plains", opponent, ZoneType.Library);
        addPermanents(window, "caster_battlefield", caster);
        addPermanents(window, "opponent_battlefield", opponent);
        var twincast = window.has("twincast") ? addCardToZone("Twincast", opponent, ZoneType.Hand) : null;
        if (twincast != null) addCards("Island", 2, opponent);
        settle(game);

        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(hand.getType().isSorcery());
        var choices = printed.getAdditionalAbilityList("Choices");
        choices.forEach(choice -> choice.setActivatingPlayer(caster));
        var modes = CharmEffect.makePossibleOptions(printed).stream().map(choices::indexOf).toList();
        var counts = choices.stream().map(choice -> {
            assertNull(choice.getTargetRestrictions());
            return List.of(0, 0);
        }).toList();
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        initial.add("modes", JSON.toJsonTree(modes));
        initial.add("target_counts", JSON.toJsonTree(counts));
        var result = new JsonObject();
        result.add("initial", initial);

        var spell = cast(game, caster, hand, null);
        assertEquals(selectedModes, List.of(mode));
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertTrue(island.isTapped());
        assertTrue(mountains.stream().allMatch(Card::isTapped));
        var announced = spellState(spell, choices, mode);
        announced.addProperty("mana_paid", spell.getPayingMana().size());
        announced.add("public", publicState(game, caster, opponent));
        result.add("cast", announced);

        if (twincast != null) {
            cast(game, opponent, twincast, spell);
            resolve(game);
            assertEquals(game.getStack().size(), 2);
            var copy = game.getStack().peekAbility();
            assertTrue(copy.isCopied());
            assertEquals(copy.getActivatingPlayer(), opponent);
            assertNotEquals(copy.getHostCard().getId(), spell.getHostCard().getId());
            result.add("copy", spellState(copy, choices, mode));
            resolve(game);
            assertEquals(game.getStack().peekAbility(), spell);
            result.add("after_copy", publicState(game, caster, opponent));
        }
        resolve(game);
        if (name.equals("damage-simultaneous")) {
            assertEquals(game.getStack().size(), 2);
            result.add("after_damage", publicState(game, caster, opponent));
            for (int i = 0; i < 2; i++) {
                var trigger = game.getStack().peekAbility();
                assertTrue(trigger.isTrigger());
                assertEquals(trigger.getHostCard().getName(), "Zulaport Cutthroat");
                assertEquals(trigger.getActivatingPlayer(), opponent);
                resolve(game);
            }
        }
        assertTrue(game.getStack().isEmpty());
        var resolved = game.getCardState(hand);
        assertTrue(resolved.isInZone(name.equals("artifacts-exile") ? ZoneType.Exile : ZoneType.Graveyard));
        assertNotEquals(resolved.getGameTimestamp(), spell.getHostCard().getGameTimestamp());
        result.add("final", publicState(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty("magicai.brotherhoods-end.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
