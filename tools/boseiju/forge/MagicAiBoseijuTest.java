package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardView;
import forge.game.event.GameEventShuffle;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;

import static org.testng.Assert.*;

public class MagicAiBoseijuTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();
    private static final String BOSEIJU = "Boseiju, Who Endures";
    private static final String ISAMARU = "Isamaru, Hound of Konda";
    private static final String LEYLINE = "Leyline of the Void";

    @DataProvider
    public Object[][] windows() throws Exception {
        var spec = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.boseiju.input")))).getAsJsonObject();
        var rows = new ArrayList<Object[]>();
        spec.getAsJsonArray("windows").forEach(window -> rows.add(new Object[] {spec, window.getAsJsonObject()}));
        return rows.toArray(Object[][]::new);
    }

    public static final class ShuffleTrace {
        final Player searcher;
        int shuffles;
        ShuffleTrace(Player searcher) { this.searcher = searcher; }

        @Subscribe public void shuffle(GameEventShuffle event) {
            assertEquals(event.player().getId(), searcher.getId());
            shuffles++;
        }
    }

    @Test(dataProvider = "windows")
    public void channel(JsonObject spec, JsonObject window) throws Exception {
        Game game = initAndCreateGame();
        Player a = game.getPlayers().get(0), b = game.getPlayers().get(1);
        a.setLife(20, null);
        b.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        Card source = addCardToZone(BOSEIJU, a, ZoneType.Hand);
        List<Card> forests = addCards("Forest", 2, a);
        addCard("Karakas", a);
        addCard("Forest", b);
        addCard(ISAMARU, b);
        addCard("Wasteland", b);
        addCard("Torpor Orb", b);
        String targetName = window.get("target").getAsString();
        if (targetName.equals(LEYLINE)) addCard(LEYLINE, b);
        var legends = window.getAsJsonArray("legends");
        legends.forEach(name -> addCard(name.getAsString(), a));
        spec.getAsJsonArray("activator_library").forEach(name -> addCardToZone(name.getAsString(), a, ZoneType.Library));
        spec.getAsJsonArray("opponent_library").forEach(name -> addCardToZone(name.getAsString(), b, ZoneType.Library));
        settle(game);
        Card target = findCardWithName(game, targetName);
        assertNotNull(target);
        var events = new ShuffleTrace(b);
        game.subscribeToEvents(events);
        boolean search = window.get("search").getAsBoolean();
        String selected = JSON.fromJson(window.get("find"), String.class);
        var result = new JsonObject();
        var searchTrace = new JsonObject();
        searchTrace.addProperty("offered", false);
        searchTrace.addProperty("accepted", false);
        searchTrace.add("candidates", JSON.toJsonTree(List.of()));
        searchTrace.add("seen", JSON.toJsonTree(List.of()));
        b.dangerouslySetController(new PlayerControllerAi(game, b, b.getLobbyPlayer()) {
            @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                    String message, List<String> options, Card card, Map<String, Object> params) {
                if (mode != PlayerActionConfirmMode.ChangeZoneGeneral) {
                    return super.confirmAction(ability, mode, message, options, card, params);
                }
                assertEquals(ability.getHostCard().getName(), BOSEIJU);
                assertFalse(b.getCardsIn(ZoneType.Battlefield).contains(target));
                // Forge can ask for confirmation again after the player selects no card.
                if (searchTrace.get("offered").getAsBoolean()) {
                    assertTrue(search);
                    assertNull(selected);
                    return true;
                }
                searchTrace.addProperty("offered", true);
                searchTrace.addProperty("accepted", search);
                return search;
            }

            @Override public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                    String prompt, boolean optional, Player decider) {
                assertSame(decider, b);
                assertEquals(destination, ZoneType.Battlefield);
                assertEquals(origin, List.of(ZoneType.Library));
                assertTrue(optional && searchTrace.get("accepted").getAsBoolean());
                assertNotNull(reveal);
                searchTrace.add("candidates", JSON.toJsonTree(choices.stream().map(Card::getName).sorted().toList()));
                searchTrace.add("seen", JSON.toJsonTree(reveal.getCards().stream().map(CardView::getName).sorted().toList()));
                return selected == null ? null :
                        choices.stream().filter(c -> c.getName().equals(selected)).findFirst().orElseThrow();
            }
        });

        SpellAbility ability = source.getSpellAbilities().stream()
                .filter(sa -> sa.getApi() == ApiType.Destroy).findFirst().orElseThrow();
        ability.setActivatingPlayer(a);
        result.add("legal_targets", JSON.toJsonTree(game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(ability::canTarget).map(Card::getName).sorted().toList()));
        int expected = legends.isEmpty() ? 2 : 1;
        for (Card forest : forests.subList(0, expected)) {
            SpellAbility mana = forest.getManaAbilities().getFirst();
            mana.setActivatingPlayer(a);
            assertTrue(ComputerUtil.playNoStack(a, mana, game, false));
        }
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(a, ability, playing -> {
            assertTrue(playing.canTarget(target));
            playing.getTargets().add(target);
        }));
        settle(game);
        assertEquals(game.getStack().size(), 1);
        SpellAbility stacked = game.getStack().peekAbility();
        assertTrue(stacked.isAbility() && !stacked.isSpell());
        assertEquals(stacked.getHostCard().getId(), source.getId());
        assertEquals(stacked.getTargets().iterator().next(), target);
        assertTrue(b.getCardsIn(ZoneType.Battlefield).contains(target));
        assertEquals(stacked.getPayingMana().size(), expected);
        long paidGreen = stacked.getPayingMana().stream().filter(m -> m.getColor() == MagicColor.GREEN).count();
        assertEquals(paidGreen, (long) expected);
        ZoneType discardZone = targetName.equals(LEYLINE) ? ZoneType.Exile : ZoneType.Graveyard;
        Card discarded = a.getCardsIn(discardZone).stream()
                .filter(c -> c.getId() == source.getId()).findFirst().orElseThrow();
        assertNotEquals(discarded.getGameTimestamp(), source.getGameTimestamp());
        assertFalse(searchTrace.get("offered").getAsBoolean());
        assertEquals(events.shuffles, 0);
        var activation = new JsonObject();
        activation.addProperty("paid_green", paidGreen);
        activation.addProperty("source_zone", discardZone.name());
        activation.addProperty("target_on_battlefield", true);
        activation.addProperty("ability_on_stack", true);
        result.add("activation", activation);

        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        assertTrue(b.getCardsIn(ZoneType.Graveyard).stream().anyMatch(c -> c.getId() == target.getId()));
        searchTrace.addProperty("shuffles", events.shuffles);
        result.add("search", searchTrace);
        var end = new JsonObject();
        end.addProperty("target_zone", "Graveyard");
        var found = b.getCardsIn(ZoneType.Battlefield).stream().filter(c -> c.getName().equals("Volcanic Island")).findFirst();
        found.ifPresent(land -> {
            assertSame(land.getController(), b);
            assertFalse(land.isTapped());
        });
        end.add("found", JSON.toJsonTree(found.map(Card::getName).orElse(null)));
        end.add("library_sizes", JSON.toJsonTree(List.of(a.getCardsIn(ZoneType.Library).size(), b.getCardsIn(ZoneType.Library).size())));
        result.add("final", end);
        Files.writeString(Path.of(System.getProperty("magicai.boseiju.output"),
                window.get("name").getAsString() + ".json"), JSON.toJson(result));
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }
}
