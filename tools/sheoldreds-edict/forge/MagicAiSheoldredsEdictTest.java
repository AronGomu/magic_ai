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
import forge.game.ability.effects.CharmEffect;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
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

import static org.testng.Assert.*;

/** Casts the printed modal spell and observes the affected player's native choice. */
public class MagicAiSheoldredsEdictTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String EDICT = "Sheoldred's Edict";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Path.of(System.getProperty("magicai.edict.input"));
        JsonParser.parseString(Files.readString(input)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static String name(Card card) {
        String name = card.getName();
        return card.isToken() && !name.endsWith(" Token") ? name + " Token" : name;
    }

    private static JsonObject publicState(Game game, Player caster, Player opponent) {
        var state = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            state.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(List.of(caster, opponent).stream()
                    .map(owner -> game.getCardsIn(zone).stream().filter(card -> card.getOwner() == owner)
                            .map(MagicAiSheoldredsEdictTest::name).sorted().toList()).toList()));
        }
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private void addPermanents(JsonObject window, String key, Player player) {
        window.getAsJsonArray(key).forEach(entry -> {
            var card = switch (entry.getAsString()) {
                case "Fish Token" -> addToken("u_1_1_fish", player);
                case "Soldier Token" -> addToken("w_1_1_soldier", player);
                default -> addCard(entry.getAsString(), player);
            };
            if (card.getType().isPlaneswalker()) {
                card.setCounters(CounterEnumType.LOYALTY, Integer.parseInt(card.getBaseLoyalty()));
            }
        });
    }

    @Test(dataProvider = "windows")
    public void sheoldredsEdict(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var active = window.has("off_turn") && window.get("off_turn").getAsBoolean() ? opponent : caster;
        var mode = window.get("mode").getAsInt();
        var selection = window.get("sacrifice");
        var result = new JsonObject();
        result.add("decision", JsonNull.INSTANCE);
        var modeChoices = new ArrayList<Integer>();
        var sacrifices = new ArrayList<Card>();
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, active);
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public List<AbilitySub> chooseModeForAbility(SpellAbility source,
                    List<AbilitySub> possible, int min, int max, boolean repeat) {
                assertEquals(source.getHostCard().getName(), EDICT);
                assertEquals(min, 1);
                assertEquals(max, 1);
                var option = source.getAdditionalAbilityList("Choices").get(mode);
                assertTrue(possible.contains(option));
                modeChoices.add(mode);
                return new ArrayList<>(List.of(option));
            }

            @Override public CardCollectionView choosePermanentsToSacrifice(SpellAbility source,
                    int min, int max, CardCollectionView candidates, String message) {
                throw new AssertionError("the caster received the sacrifice decision");
            }
        });
        opponent.dangerouslySetController(new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
            @Override public CardCollectionView choosePermanentsToSacrifice(SpellAbility source,
                    int min, int max, CardCollectionView candidates, String message) {
                assertEquals(source.getHostCard().getName(), EDICT);
                assertEquals(source.getActivatingPlayer(), caster);
                assertEquals(min, 1);
                assertEquals(max, 1);
                var names = candidates.stream().map(MagicAiSheoldredsEdictTest::name).sorted().toList();
                assertEquals(JSON.toJsonTree(names), window.get("candidates"));
                if (candidates.isEmpty()) {
                    assertTrue(selection.isJsonNull());
                    return CardCollection.EMPTY;
                }
                assertTrue(result.get("decision").isJsonNull());
                assertTrue(candidates.stream().allMatch(card -> card.getController() == opponent));
                var chosen = candidates.stream().filter(card -> name(card).equals(selection.getAsString()))
                        .findFirst().orElseThrow();
                sacrifices.add(chosen);
                var decision = new JsonObject();
                decision.addProperty("chooser", "opponent");
                decision.add("candidates", JSON.toJsonTree(names));
                decision.addProperty("selected", name(chosen));
                result.add("decision", decision);
                return new CardCollection(chosen);
            }
        });
        var hand = addCardToZone(EDICT, caster, ZoneType.Hand);
        var swamp = addCard("Swamp", caster);
        var island = addCard("Island", caster);
        addCardToZone("Plains", caster, ZoneType.Library);
        addCardToZone("Forest", opponent, ZoneType.Library);
        addCardToZone("Ponder", opponent, ZoneType.Hand);
        addPermanents(window, "caster_battlefield", caster);
        addPermanents(window, "opponent_battlefield", opponent);
        settle(game);

        game.getPhaseHandler().setPriority(caster);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        assertTrue(hand.getType().isInstant());
        var options = printed.getAdditionalAbilityList("Choices");
        options.forEach(option -> option.setActivatingPlayer(caster));
        var initial = new JsonObject();
        initial.add("public", publicState(game, caster, opponent));
        initial.addProperty("mana_value", hand.getCMC());
        initial.add("modes", JSON.toJsonTree(CharmEffect.makePossibleOptions(printed).stream()
                .map(options::indexOf).toList()));
        initial.add("target_counts", JSON.toJsonTree(options.stream().map(option -> {
            assertNull(option.getTargetRestrictions());
            return List.of(0, 0);
        }).toList()));
        result.add("initial", initial);

        assertTrue(printed.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, printed, played -> {}));
        settle(game);
        var spell = game.getStack().peekAbility();
        assertEquals(modeChoices, List.of(mode));
        assertTrue(spell.isSpell());
        assertEquals(spell.getActivatingPlayer(), caster);
        assertEquals(spell.getHostCard().getId(), hand.getId());
        assertNotSame(spell.getHostCard(), hand);
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(caster.getCardsIn(ZoneType.Hand).contains(hand));
        // The pinned Forge moveToStack keeps the original timestamp.
        long stackTimestamp = spell.getHostCard().getGameTimestamp();
        assertTrue(swamp.isTapped() && island.isTapped());
        assertEquals(spell.getPayingMana().size(), 2);
        var chosen = spell.getSubAbility();
        assertNotNull(chosen);
        var chosenMode = options.stream().map(option -> option.getParam("SacValid")).toList()
                .indexOf(chosen.getParam("SacValid"));
        assertEquals(chosenMode, mode);
        assertTrue(spell.getTargets().isEmpty() && chosen.getTargets().isEmpty());
        var cast = new JsonObject();
        cast.addProperty("mode", chosenMode);
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        cast.add("targets", JSON.toJsonTree(List.of()));
        cast.add("tapped", JSON.toJsonTree(List.of(island.getName(), swamp.getName())));
        cast.add("public", publicState(game, caster, opponent));
        result.add("cast", cast);

        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        assertEquals(sacrifices.size(), selection.isJsonNull() ? 0 : 1);
        for (var sacrificed : sacrifices) {
            var moved = game.getCardState(sacrificed);
            var destination = window.has("exile") && window.get("exile").getAsBoolean()
                    ? ZoneType.Exile : ZoneType.Graveyard;
            assertFalse(game.getCardsIn(ZoneType.Battlefield).contains(sacrificed));
            if (!sacrificed.isToken()) {
                assertTrue(moved.isInZone(destination));
                assertNotEquals(moved.getGameTimestamp(), sacrificed.getGameTimestamp());
            } else {
                assertFalse(game.getCardsIn(destination).contains(sacrificed));
            }
        }
        var resolved = game.getCardState(hand);
        assertTrue(resolved.isInZone(ZoneType.Graveyard));
        assertNotEquals(resolved.getGameTimestamp(), stackTimestamp);
        result.add("final", publicState(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty("magicai.edict.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
