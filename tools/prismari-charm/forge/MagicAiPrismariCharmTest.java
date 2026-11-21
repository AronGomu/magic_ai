package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.ability.effects.CharmEffect;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.AbilitySub;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.apache.commons.lang3.tuple.ImmutablePair;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiPrismariCharmTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String CHARM = "Prismari Charm";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.prismari.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static List<String> strings(JsonObject row, String key) {
        var result = new ArrayList<String>();
        if (row.has(key)) row.getAsJsonArray(key).forEach(value -> result.add(value.getAsString()));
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

    private static SpellAbility cast(Game game, Player caster, Card card, Consumer<SpellAbility> select) {
        game.getPhaseHandler().setPriority(caster);
        var printed = card.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(printed.canPlay(), card.getName());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, printed, select), card.getName());
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), card.getId());
        return stacked;
    }

    private static String label(GameEntity target, Player caster) {
        if (target instanceof Player) return target == caster ? "Caster" : "Opponent";
        return target.getName();
    }

    private static JsonObject board(Game game, Player caster, Player opponent) {
        var players = List.of(caster, opponent);
        var result = new JsonObject();
        result.add("battlefield", JSON.toJsonTree(players.stream().map(player -> game.getCardsIn(ZoneType.Battlefield)
                .stream().filter(card -> card.getOwner() == player).map(Card::getName).sorted().toList()).toList()));
        result.add("graveyard", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        result.add("hands", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Hand)
                .stream().map(Card::getName).sorted().toList()).toList()));
        result.add("library_sizes", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Library).size()).toList()));
        result.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        result.add("damage", JSON.toJsonTree(players.stream().map(player -> game.getCardsIn(ZoneType.Battlefield)
                .stream().filter(card -> card.getOwner() == player && card.getDamage() > 0)
                .map(card -> List.of(card.getName(), card.getDamage())).toList()).toList()));
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    @Test(dataProvider = "windows")
    public void prismari(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var owner = window.has("own_permanents") ? caster : opponent;
        var mode = window.get("mode").getAsInt();
        var selectedNames = strings(window, "targets");
        var topNames = strings(window, "top");
        var result = new JsonObject();
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        int[] selectedMode = {-1};
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public List<AbilitySub> chooseModeForAbility(SpellAbility source,
                    List<AbilitySub> possible, int min, int max, boolean repeat) {
                assertEquals(source.getHostCard().getName(), CHARM);
                assertEquals(min, 1);
                assertEquals(max, 1);
                var choices = source.getAdditionalAbilityList("Choices");
                var choice = choices.get(mode);
                assertTrue(possible.contains(choice));
                selectedMode[0] = choices.indexOf(choice);
                return new ArrayList<>(List.of(choice));
            }

            @Override public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection cards) {
                assertEquals(mode, 0);
                assertFalse(result.has("surveil"));
                var looked = cards.stream().map(Card::getName).toList();
                assertEquals(looked, List.of("Ponder", "Mountain"));
                assertTrue(caster.getCardsIn(ZoneType.Hand).isEmpty());
                var top = new CardCollection();
                for (var name : topNames) top.add(cards.stream().filter(card -> card.getName().equals(name)).findFirst().orElseThrow());
                var graveyard = new CardCollection();
                for (var card : cards) if (!top.contains(card)) graveyard.add(card);
                var surveil = new JsonObject();
                surveil.add("looked", JSON.toJsonTree(looked));
                surveil.add("top", JSON.toJsonTree(top.stream().map(Card::getName).toList()));
                surveil.add("graveyard", JSON.toJsonTree(graveyard.stream().map(Card::getName).toList()));
                result.add("surveil", surveil);
                return new ImmutablePair<>(top, graveyard);
            }
        });

        var hand = addCardToZone(CHARM, caster, ZoneType.Hand);
        var island = addCard("Island", caster);
        var mountain = addCard("Mountain", caster);
        addCardToZone("Brainstorm", opponent, ZoneType.Hand);
        var permanents = new LinkedHashMap<String, Card>();
        for (var name : strings(window, "permanents")) permanents.put(name, addCard(name, owner));
        var bolt = window.has("bolt") ? addCardToZone("Lightning Bolt", opponent, ZoneType.Hand) : null;
        if (bolt != null) addCard("Mountain", opponent);
        for (var name : List.of("Ponder", "Mountain", "Forest")) addCardToZone(name, caster, ZoneType.Library);
        for (var name : List.of("Swamp", "Plains", "Forest")) addCardToZone(name, opponent, ZoneType.Library);
        settle(game);

        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var choices = printed.getAdditionalAbilityList("Choices");
        choices.forEach(choice -> choice.setActivatingPlayer(caster));
        var modes = CharmEffect.makePossibleOptions(printed).stream().map(choices::indexOf).toList();
        var candidates = new ArrayList<List<String>>();
        var counts = new ArrayList<List<Integer>>();
        for (var choice : choices) {
            var restriction = choice.getTargetRestrictions();
            if (restriction == null) {
                candidates.add(List.of());
                counts.add(List.of(0, 0));
            } else {
                candidates.add(restriction.getAllCandidates(choice).stream().map(target -> label(target, caster)).sorted().toList());
                counts.add(List.of(restriction.getMinTargets(hand, choice), restriction.getMaxTargets(hand, choice)));
            }
        }
        assertTrue(modes.contains(mode));
        var initial = new JsonObject();
        initial.addProperty("mana_value", hand.getCMC());
        initial.add("modes", JSON.toJsonTree(modes));
        initial.add("candidates", JSON.toJsonTree(candidates));
        initial.add("target_counts", JSON.toJsonTree(counts));
        result.add("initial", initial);

        List<GameEntity> selected = selectedNames.stream().map(name -> switch (name) {
            case "Caster" -> (GameEntity) caster;
            case "Opponent" -> opponent;
            default -> permanents.get(name);
        }).toList();
        var stacked = cast(game, caster, hand, announce -> {
            var ability = announce.getSubAbility();
            for (var target : selected) {
                assertTrue(ability.canTarget(target));
                ability.getTargets().add(target);
            }
        });
        assertEquals(selectedMode[0], mode);
        assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
        assertTrue(island.isTapped());
        assertTrue(mountain.isTapped());
        assertEquals(stacked.getSubAbility().getTargets().size(), selected.size());
        for (var target : selected) assertTrue(stacked.getSubAbility().getTargets().contains(target));
        var announced = new JsonObject();
        announced.addProperty("mode", selectedMode[0]);
        announced.add("targets", JSON.toJsonTree(selected.stream().map(target -> label(target, caster)).sorted().toList()));
        announced.addProperty("mana_paid", stacked.getPayingMana().size());
        announced.addProperty("stack_size", game.getStack().size());
        result.add("cast", announced);

        if (bolt != null) {
            var target = permanents.get(window.get("bolt").getAsString());
            cast(game, opponent, bolt, spell -> {
                assertTrue(spell.canTarget(target));
                spell.getTargets().add(target);
            });
            resolve(game);
            assertTrue(game.getCardState(target).isInZone(ZoneType.Graveyard));
        }
        assertSame(game.getStack().peekAbility(), stacked);
        var before = new JsonObject();
        before.add("remaining_targets", JSON.toJsonTree(selected.stream()
                .filter(target -> stacked.getSubAbility().canTarget(target, true)).map(target -> label(target, caster)).sorted().toList()));
        before.addProperty("stack_size", game.getStack().size());
        result.add("before_resolution", before);
        resolve(game);
        assertTrue(game.getCardState(hand).isInZone(ZoneType.Graveyard));
        assertTrue(game.getStack().isEmpty());
        assertEquals(result.has("surveil"), mode == 0);
        result.add("final", board(game, caster, opponent));
        var filename = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.prismari.output"), filename), JSON.toJson(result));
    }
}
