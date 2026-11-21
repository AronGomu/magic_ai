package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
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

public class MagicAiDelverTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String FRONT = "Delver of Secrets";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.delver.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) {
                rows.add(new Object[]{window.getAsJsonObject(), seat});
            }
        });
        return rows.toArray(Object[][]::new);
    }

    private static JsonObject face(Card card, int id, long stamp) {
        assertTrue(card.isCreature());
        JsonObject result = new JsonObject();
        result.addProperty("name", card.getName());
        result.addProperty("power", card.getNetPower());
        result.addProperty("toughness", card.getNetToughness());
        result.addProperty("blue", card.getColor().hasBlue() && card.getColor().isMonoColor());
        result.addProperty("human", card.getType().hasSubtype("Human"));
        result.addProperty("wizard", card.getType().hasSubtype("Wizard"));
        result.addProperty("insect", card.getType().hasSubtype("Insect"));
        result.addProperty("flying", card.hasKeyword(Keyword.FLYING));
        result.addProperty("mana_value", card.getCMC());
        result.addProperty("same_object", card.getId() == id && card.getGameTimestamp() == stamp);
        return result;
    }

    private static List<Integer> libraryIds(Player player) {
        return player.getCardsIn(ZoneType.Library).stream().map(Card::getId).toList();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    @Test(dataProvider = "windows")
    public void delver(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var owner = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, owner);
        phase.setPriority(owner);
        var hand = addCardToZone(FRONT, owner, ZoneType.Hand);
        var island = addCard("Island", owner);
        var mountain = addCard("Mountain", opponent);
        var response = addCardToZone(
                input.has("response") ? input.get("response").getAsString() : "Stifle",
                opponent, ZoneType.Hand);
        input.getAsJsonArray("library").forEach(card ->
                addCardToZone(card.getAsString(), owner, ZoneType.Library));
        addCardToZone("Plains", opponent, ZoneType.Library);
        var ids = libraryIds(owner);
        var looked = new ArrayList<String>();
        var revealed = new ArrayList<String>();
        var look = new JsonObject();

        owner.dangerouslySetController(new PlayerControllerAi(game, owner, owner.getLobbyPlayer()) {
            @Override public void reveal(CardCollectionView cards, ZoneType zone, Player cardOwner,
                                         String prefix, boolean suffix) {
                assertSame(cardOwner, owner);
                assertEquals(zone, ZoneType.Library);
                assertEquals(cards.size(), Math.min(1, ids.size()));
                cards.forEach(card -> looked.add(card.getName()));
            }

            @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                                                   String prompt, List<String> options, Card card,
                                                   Map<String, Object> params) {
                if (ability.getApi() != ApiType.PeekAndReveal) {
                    return super.confirmAction(ability, mode, prompt, options, card, params);
                }
                assertEquals(phase.getPhase(), PhaseType.UPKEEP);
                assertSame(phase.getPlayerTurn(), owner);
                assertEquals(card.getId(), ids.get(0).intValue());
                assertEquals(looked, List.of(card.getName()));
                assertTrue(revealed.isEmpty());
                assertFalse(look.has("card"));
                boolean answer = input.get("reveal").getAsBoolean();
                look.addProperty("card", card.getName());
                look.addProperty("reveal", answer);
                return answer;
            }
        });
        opponent.dangerouslySetController(
                new PlayerControllerAi(game, opponent, opponent.getLobbyPlayer()) {
                    @Override public void reveal(CardCollectionView cards, ZoneType zone, Player cardOwner,
                                                 String prefix, boolean suffix) {
                        assertTrue(look.has("reveal") && look.get("reveal").getAsBoolean());
                        assertSame(cardOwner, owner);
                        assertEquals(zone, ZoneType.Library);
                        assertEquals(cards.size(), 1);
                        assertEquals(cards.getFirst().getId(), ids.get(0).intValue());
                        revealed.add(cards.getFirst().getName());
                    }
                });

        settle(game);
        var spell = hand.getFirstSpellAbility();
        spell.setActivatingPlayer(owner);
        assertTrue(spell.isSpell() && spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(owner, spell, announce -> {}));
        var stackCard = game.getStack().peekAbility().getHostCard();
        long announcedAt = stackCard.getGameTimestamp();
        assertTrue(island.isTapped());
        assertEquals(game.getStack().peekAbility().getPayingMana().size(), 1);
        game.getStack().resolveStack();
        settle(game);
        var permanent = owner.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getId() == hand.getId()).findFirst().orElseThrow();
        int id = permanent.getId();
        long stamp = permanent.getGameTimestamp();
        assertNotEquals(stamp, announcedAt);
        var result = new JsonObject();
        result.add("cast", face(permanent, id, stamp));

        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.UPKEEP, () -> assertTrue(game.getStack().isEmpty())));
        assertSame(phase.getPlayerTurn(), opponent);
        settle(game);
        assertTrue(game.getStack().isEmpty());
        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.UPKEEP, () -> assertTrue(game.getStack().isEmpty())));
        assertSame(phase.getPlayerTurn(), owner);
        settle(game);
        assertEquals(game.getStack().size(), 1);
        var trigger = game.getStack().peekAbility();
        assertEquals(trigger.getHostCard().getId(), id);
        assertSame(trigger.getActivatingPlayer(), owner);
        assertTrue(trigger.isTrigger());
        assertEquals(trigger.getTargets().size(), 0);
        var upkeep = new JsonObject();
        upkeep.addProperty("trigger_controller", "owner");
        upkeep.addProperty("stack_count", game.getStack().size());
        result.add("upkeep", upkeep);

        if (input.has("response")) {
            phase.setPriority(opponent);
            var bolt = response.getFirstSpellAbility();
            bolt.setActivatingPlayer(opponent);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, bolt, choice -> {
                assertTrue(choice.getTargetRestrictions().getAllCandidates(choice).contains(permanent));
                choice.getTargets().add(permanent);
            }));
            assertTrue(mountain.isTapped());
            assertEquals(game.getStack().size(), 2);
            game.getStack().resolveStack();
            settle(game);
            assertEquals(game.getStack().size(), 1);
            assertTrue(owner.getCardsIn(ZoneType.Graveyard).stream()
                    .anyMatch(card -> card.getId() == id && card.getName().equals(FRONT)));
        }
        game.getStack().resolveStack();
        settle(game);
        assertEquals(phase.getPhase(), PhaseType.UPKEEP);
        assertEquals(libraryIds(owner), ids);
        assertTrue(owner.getCardsIn(ZoneType.Hand).isEmpty());
        assertEquals(look.has("card"), !ids.isEmpty());
        assertEquals(looked.size(), Math.min(1, ids.size()));
        result.add("look", ids.isEmpty() ? JsonNull.INSTANCE : look);
        var resolution = new JsonObject();
        var after = owner.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getId() == id).findFirst();
        resolution.add("permanent", after.isEmpty() ? JsonNull.INSTANCE : face(after.get(), id, stamp));
        resolution.add("revealed", JSON.toJsonTree(revealed));
        resolution.add("library", JSON.toJsonTree(owner.getCardsIn(ZoneType.Library).stream()
                .map(Card::getName).toList()));
        resolution.addProperty("stack_count", game.getStack().size());
        result.add("resolution", resolution);
        String file = input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.delver.output"), file), result.toString());
    }
}
