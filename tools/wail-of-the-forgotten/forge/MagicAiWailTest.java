package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.ability.AbilityUtils;
import forge.game.ability.ApiType;
import forge.game.ability.effects.CharmEffect;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.spellability.AbilitySub;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiWailTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String WAIL = "Wail of the Forgotten";
    private static final List<ApiType> MODES = List.of(ApiType.ChangeZone, ApiType.Discard, ApiType.Dig);

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.wail.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static List<String> strings(JsonObject row, String key) {
        var result = new ArrayList<String>();
        row.getAsJsonArray(key).forEach(value -> result.add(value.getAsString()));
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
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    @Test(dataProvider = "windows")
    public void wail(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        var requestedModes = new ArrayList<Integer>();
        window.getAsJsonArray("modes").forEach(mode -> requestedModes.add(mode.getAsInt()));
        var choicesLog = new ArrayList<Map<String, ?>>();
        var revealed = new ArrayList<String>();
        int[] range = {-1, -1};

        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public List<AbilitySub> chooseModeForAbility(SpellAbility source,
                    List<AbilitySub> possible, int min, int max, boolean repeat) {
                assertEquals(source.getHostCard().getName(), WAIL);
                assertFalse(repeat);
                range[0] = min;
                range[1] = max;
                var modes = new ArrayList<AbilitySub>();
                for (int index : requestedModes) {
                    modes.add(possible.stream().filter(mode -> mode.getApi() == MODES.get(index))
                            .findFirst().orElseThrow());
                }
                assertTrue(min <= modes.size() && modes.size() <= max);
                return modes;
            }

            @Override public <T extends GameEntity> List<T> chooseEntitiesForEffect(
                    FCollectionView<T> options, int min, int max, DelayedReveal delayedReveal,
                    SpellAbility source, String title, Player related, Map<String, Object> params) {
                if (!WAIL.equals(source.getHostCard().getName())) {
                    return super.chooseEntitiesForEffect(options, min, max, delayedReveal, source, title, related, params);
                }
                assertSame(related, caster);
                assertEquals(min, 1);
                assertEquals(max, 1);
                var looked = caster.getCardsIn(ZoneType.Library).stream().limit(3).map(Card::getName).toList();
                assertEquals(options.stream().map(GameEntity::getName).toList(), looked);
                var name = window.has("keep") ? window.get("keep").getAsString() : looked.get(0);
                var chosen = options.stream().filter(card -> name.equals(card.getName())).findFirst().orElseThrow();
                choicesLog.add(Map.of("look", Map.of("looked", looked, "kept", chosen.getName())));
                return List.of(chosen);
            }
        });
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public CardCollection chooseCardsToDiscardFrom(Player player, SpellAbility source,
                    CardCollection valid, int min, int max, CardCollectionView visible) {
                if (!WAIL.equals(source.getHostCard().getName())) {
                    return super.chooseCardsToDiscardFrom(player, source, valid, min, max, visible);
                }
                assertSame(player, opponent);
                assertEquals(min, 1);
                assertEquals(max, 1);
                var available = visible.stream().map(Card::getName).sorted().toList();
                var chosen = valid.stream().filter(card -> card.getName().equals(window.get("discard").getAsString()))
                        .findFirst().orElseThrow();
                choicesLog.add(Map.of("discard", Map.of("available", available, "chosen", chosen.getName())));
                return new CardCollection(chosen);
            }

            @Override public void reveal(CardCollectionView cards, ZoneType zone, Player owner,
                    String prefix, boolean suffix) {
                if (owner == caster && zone == ZoneType.Library) {
                    cards.forEach(card -> revealed.add(card.getName()));
                }
                super.reveal(cards, zone, owner, prefix, suffix);
            }
        });

        var hand = addCardToZone(WAIL, caster, ZoneType.Hand);
        var island = addCard("Island", caster);
        var swamp = addCard("Swamp", caster);
        addCardToZone("Lightning Bolt", caster, ZoneType.Graveyard);
        addCardToZone("Swamp", opponent, ZoneType.Graveyard);
        addCardToZone("Swamp", opponent, ZoneType.Library);
        for (int i = 0; i < window.get("permanent_cards").getAsInt(); i++) {
            addCardToZone("Island", caster, ZoneType.Graveyard);
        }
        for (String name : strings(window, "hand")) addCardToZone(name, opponent, ZoneType.Hand);
        for (String name : strings(window, "library")) addCardToZone(name, caster, ZoneType.Library);
        var owner = window.has("owns_permanent") ? caster : opponent;
        var permanent = window.has("permanent") ? addCard(window.get("permanent").getAsString(), owner) : null;
        var bolt = window.has("remove_permanent") ? addCardToZone("Lightning Bolt", opponent, ZoneType.Hand) : null;
        if (bolt != null) addCard("Mountain", opponent);
        settle(game);

        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var choices = printed.getAdditionalAbilityList("Choices");
        choices.forEach(choice -> choice.setActivatingPlayer(caster));
        var available = CharmEffect.makePossibleOptions(printed).stream().map(choice -> MODES.indexOf(choice.getApi())).toList();
        int minimum = AbilityUtils.calculateAmount(hand, printed.getParam("MinCharmNum"), printed);
        int maximum = Math.min(available.size(), AbilityUtils.calculateAmount(hand, printed.getParam("CharmNum"), printed));
        var candidates = new ArrayList<List<String>>();
        for (var mode : choices) {
            var restriction = mode.getTargetRestrictions();
            candidates.add(restriction == null ? List.of() : restriction.getAllCandidates(mode)
                    .stream().map(target -> label(target, caster)).sorted().toList());
        }
        var initial = Map.of("mana_value", hand.getCMC(), "available_modes", available,
                "minimum", minimum, "maximum", maximum, "candidates", candidates);

        var stacked = cast(game, caster, hand, announce -> {
            for (var mode = announce.getSubAbility(); mode != null; mode = mode.getSubAbility()) {
                GameEntity target = switch (mode.getApi()) {
                    case ChangeZone -> permanent;
                    case Discard -> opponent;
                    default -> null;
                };
                if (target != null) {
                    assertTrue(mode.canTarget(target));
                    mode.getTargets().add(target);
                }
            }
        });
        assertEquals(range, new int[] {minimum, maximum});
        assertTrue(island.isTapped());
        assertTrue(swamp.isTapped());
        var selected = new ArrayList<Integer>();
        var targets = new ArrayList<String>();
        for (var mode = stacked.getSubAbility(); mode != null; mode = mode.getSubAbility()) {
            selected.add(MODES.indexOf(mode.getApi()));
            mode.getTargets().getTargetEntities().forEach(target -> targets.add(label(target, caster)));
        }
        assertEquals(selected, requestedModes);
        var cast = Map.of("modes", selected, "targets", targets,
                "mana_paid", stacked.getPayingMana().size(), "stack_size", game.getStack().size());

        if (bolt != null) {
            cast(game, opponent, bolt, spell -> spell.getTargets().add(permanent));
            resolve(game);
            assertTrue(game.getCardState(permanent).isInZone(ZoneType.Graveyard));
        }
        assertSame(game.getStack().peekAbility(), stacked);
        resolve(game);
        assertTrue(game.getCardState(hand).isInZone(ZoneType.Graveyard));
        assertTrue(game.getStack().isEmpty());
        var result = Map.of("initial", initial, "cast", cast, "choices", choicesLog,
                "revealed_keep", revealed, "final", board(game, caster, opponent));
        String filename = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.wail.output"), filename), JSON.toJson(result));
    }
}
