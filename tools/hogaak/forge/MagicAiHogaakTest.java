package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.CardType.Supertype;
import forge.card.MagicColor;
import forge.card.mana.ManaCost;
import forge.card.mana.ManaCostShard;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

import static org.testng.Assert.*;

public class MagicAiHogaakTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.hogaak.";
    private static final String HOGAAK = "Hogaak, Arisen Necropolis";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static List<String> names(JsonObject row, String key) {
        var names = new ArrayList<String>();
        row.getAsJsonArray(key).forEach(card -> names.add(card.getAsString()));
        return names;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void floatMana(Player actor, Card land) {
        var ability = land.getManaAbilities().get(0).copy(actor);
        assertTrue(ComputerUtil.playNoStack(actor, ability, actor.getGame(), false));
        assertTrue(land.isTapped());
    }

    private static JsonObject checkpoint(Player actor, Player other) {
        var state = new JsonObject();
        state.add("floating_black_green", JSON.toJsonTree(List.of(
                actor.getManaPool().getAmountOfColor(MagicColor.BLACK),
                actor.getManaPool().getAmountOfColor(MagicColor.GREEN))));
        state.add("tapped", JSON.toJsonTree(List.of(actor, other).stream()
                .map(player -> player.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isCreature)
                        .filter(Card::isTapped).map(Card::getName).sorted().toList()).toList()));
        state.add("graveyard", JSON.toJsonTree(List.of(actor, other).stream()
                .map(player -> player.getCardsIn(ZoneType.Graveyard).stream().map(Card::getName).sorted().toList())
                .toList()));
        state.add("exile", JSON.toJsonTree(List.of(actor, other).stream()
                .map(player -> actor.getGame().getCardsIn(ZoneType.Exile).stream()
                        .filter(card -> card.getOwner() == player).map(Card::getName).sorted().toList()).toList()));
        return state;
    }

    @Test(dataProvider = "windows")
    public void hogaak(JsonObject row, int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var other = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor, 1);
        var origin = row.get("origin").getAsString().equals("Hand") ? ZoneType.Hand : ZoneType.Graveyard;
        var supported = names(row, "convoke");
        var graveyard = names(row, "graveyard");
        var delved = names(row, "delve");
        boolean taxed = row.get("taxed").getAsBoolean();

        var source = addCardToZone(HOGAAK, actor, origin);
        var convokers = supported.stream().map(name -> addCard(name, actor)).toList();
        addCard("Grizzly Bears", other);
        addCardToZone("Ponder", other, ZoneType.Graveyard);
        addCardToZone("Brainstorm", other, ZoneType.Hand);
        graveyard.forEach(name -> addCardToZone(name, actor, ZoneType.Graveyard));
        var swamp = addCard("Swamp", actor);
        var forest = addCard("Forest", actor);
        if (taxed) {
            addCard("Damping Sphere", other);
            var primer = addCardToZone("Tormod's Crypt", actor, ZoneType.Hand);
            game.getPhaseHandler().setPriority(actor);
            var firstSpell = primer.getFirstSpellAbility();
            firstSpell.setActivatingPlayer(actor);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, firstSpell, playing -> {}));
            game.getStack().resolveStack();
        }
        settle(game);
        game.getPhaseHandler().setPriority(actor);
        floatMana(actor, swamp);
        floatMana(actor, forest);

        actor.dangerouslySetController(new PlayerControllerAi(game, actor, actor.getLobbyPlayer()) {
            @Override
            public CardCollectionView chooseCardsToDelve(int generic, CardCollection candidates) {
                assertEquals(generic, taxed ? 6 : 5);
                assertEquals(candidates.stream().filter(card -> card.getId() != source.getId())
                        .map(Card::getName).sorted().toList(), graveyard.stream().sorted().toList());
                var choices = new CardCollection();
                for (String name : delved) {
                    choices.add(candidates.stream().filter(card -> card.getName().equals(name))
                            .findFirst().orElseThrow());
                }
                return choices;
            }

            @Override
            public Map<Card, ManaCostShard> chooseCardsForConvokeOrImprovise(SpellAbility spell,
                    ManaCost cost, CardCollectionView candidates, boolean artifacts, boolean creatures,
                    Integer maxReduction) {
                assertTrue(creatures && !artifacts);
                assertEquals(cost.getGenericCost(), convokers.size() - 2);
                var choices = new LinkedHashMap<Card, ManaCostShard>();
                for (int index = 0; index < convokers.size(); index++) {
                    var convoker = convokers.get(index);
                    var current = candidates.stream().filter(card -> card.getId() == convoker.getId())
                            .findFirst().orElseThrow();
                    if (index < 2) assertTrue(current.getColor().hasBlack() || current.getColor().hasGreen());
                    choices.put(current, index < 2 ? ManaCostShard.BG : ManaCostShard.GENERIC);
                }
                return choices;
            }
        });
        var printed = source.getFirstSpellAbility();
        printed.setActivatingPlayer(actor);
        var announced = origin == ZoneType.Hand ? printed :
                GameActionUtil.getAlternativeCosts(printed, actor, false).stream()
                        .filter(SpellAbility::canPlay).findFirst().orElseThrow();
        assertTrue(announced.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, announced, playing -> {}));
        settle(game);

        var result = new JsonObject();
        result.addProperty("origin", row.get("origin").getAsString());
        assertEquals(game.getStack().size(), 1);
        var stacked = game.getStack().peekAbility();
        assertSame(stacked.getActivatingPlayer(), actor);
        assertEquals(stacked.getHostCard().getId(), source.getId());
        assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(actor.getCardsIn(origin).stream().anyMatch(card -> card.getId() == source.getId()));
        assertTrue(stacked.getTargets().isEmpty());
        assertTrue(stacked.getPayingMana().isEmpty());
        var cast = checkpoint(actor, other);
        cast.addProperty("mana_value", stacked.getHostCard().getCMC());
        result.add("stack", cast);

        long stackTimestamp = stacked.getHostCard().getGameTimestamp();
        game.getStack().resolveStack();
        settle(game);
        assertTrue(game.getStack().isEmpty());
        var permanent = game.getCardState(source);
        assertTrue(permanent.isInZone(ZoneType.Battlefield));
        assertNotEquals(permanent.getGameTimestamp(), stackTimestamp);
        assertSame(permanent.getController(), actor);
        assertFalse(permanent.isTapped());
        var entry = checkpoint(actor, other);
        entry.addProperty("power", permanent.getNetPower());
        entry.addProperty("toughness", permanent.getNetToughness());
        entry.addProperty("trample", permanent.hasKeyword(Keyword.TRAMPLE));
        entry.addProperty("legendary", permanent.getType().hasSupertype(Supertype.Legendary));
        entry.addProperty("avatar", permanent.getType().hasSubtype("Avatar"));
        entry.addProperty("black_green", permanent.getColor().hasBlack() && permanent.getColor().hasGreen());
        result.add("resolved", entry);
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                row.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
