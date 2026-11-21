package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.card.CounterEnumType;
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
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public final class MagicAiMurktideRegentTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String REGENT = "Murktide Regent";
    private static final String CRYPT = "Tormod's Crypt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.murktide.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(entry -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {entry.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static boolean flag(JsonObject row, String key) {
        return row.has(key) && row.get(key).getAsBoolean();
    }

    private static int number(JsonObject row, String key, int defaultValue) {
        return row.has(key) ? row.get(key).getAsInt() : defaultValue;
    }

    private static JsonObject zones(Game game, Player a, Player b) {
        var result = new JsonObject();
        for (var zone : List.of(ZoneType.Graveyard, ZoneType.Exile)) {
            var names = List.of(a, b).stream().map(p -> game.getCardsIn(zone).stream()
                    .filter(c -> c.getOwner() == p).map(Card::getName).sorted().toList()).toList();
            result.add(zone == ZoneType.Graveyard ? "graveyard" : "exile", JSON.toJsonTree(names));
        }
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

    private static int regentTriggers(Game game, Card source) {
        int triggers = 0;
        for (var ability : game.getStack()) {
            if (ability.getSpellAbility().isTrigger()) {
                assertNotNull(source);
                assertEquals(ability.getSourceCard().getId(), source.getId());
                triggers++;
            }
        }
        return triggers;
    }

    private static JsonObject entry(Card regent, Card old) {
        var result = new JsonObject();
        result.addProperty("counters", regent.getCounters(CounterEnumType.P1P1));
        result.add("old_counters", JSON.toJsonTree(old == null ? null : old.getCounters(CounterEnumType.P1P1)));
        result.addProperty("flying", regent.hasKeyword(Keyword.FLYING));
        result.add("size", JSON.toJsonTree(List.of(regent.getNetPower(), regent.getNetToughness())));
        return result;
    }

    @Test(dataProvider = "windows")
    public void murktide(JsonObject row, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        var hand = addCardToZone(REGENT, a, ZoneType.Hand);
        addCardToZone("Grizzly Bears", b, ZoneType.Hand);
        addCardToZone("Brainstorm", a, ZoneType.Exile);
        addCardToZone("Ponder", b, ZoneType.Graveyard);
        addCardToZone("Forest", b, ZoneType.Graveyard);
        addCardToZone("Island", a, ZoneType.Library);
        addCardToZone("Island", b, ZoneType.Library);
        row.getAsJsonArray("graveyard").forEach(card -> addCardToZone(card.getAsString(), a, ZoneType.Graveyard));
        var islands = addCards("Island", row.get("islands").getAsInt(), a);
        var old = flag(row, "watcher") ? addCard(REGENT, a) : null;
        var crypt = row.has("sweep") ? addCard(CRYPT, a) : null;
        if (row.has("cost_effect")) addCard(row.get("cost_effect").getAsString(), b);
        if (flag(row, "torpor_orb")) addCard("Torpor Orb", b);

        var checkedCap = new ArrayList<Integer>();
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override public CardCollectionView chooseCardsToDelve(int generic, CardCollection graveyard) {
                checkedCap.add(generic);
                assertEquals(generic, number(row, "generic", 5));
                assertEquals(graveyard.stream().map(Card::getName).sorted().toList(),
                        row.getAsJsonArray("graveyard").asList().stream().map(c -> c.getAsString()).sorted().toList());
                assertTrue(graveyard.stream().allMatch(card -> card.getOwner() == a));
                var chosen = new CardCollection();
                row.getAsJsonArray("delve").forEach(name -> chosen.add(graveyard.stream()
                        .filter(card -> card.getName().equals(name.getAsString())).findFirst().orElseThrow()));
                assertTrue(chosen.size() <= generic);
                return chosen;
            }
        });
        settle(game);
        var printed = hand.getFirstSpellAbility();
        printed.setActivatingPlayer(a);
        game.getPhaseHandler().setPriority(a);
        assertTrue(printed.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(a, printed, playing -> {}));
        settle(game);
        SpellAbility spell = null;
        for (var item : game.getStack()) {
            if (item.getSpellAbility().isSpell()) spell = item.getSpellAbility();
        }
        assertNotNull(spell);
        assertEquals(spell.getHostCard().getId(), hand.getId());
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(checkedCap.isEmpty());
        assertEquals(spell.getPayingMana().size(), islands.size());
        assertTrue(islands.stream().allMatch(Card::isTapped));

        var result = new JsonObject();
        var cast = new JsonObject();
        cast.add("zones", zones(game, a, b));
        cast.addProperty("mana_spent", spell.getPayingMana().size());
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        int triggers = regentTriggers(game, old);
        int expected = row.get("entry_counters").getAsInt();
        assertEquals(triggers, old == null ? 0 : expected);
        cast.addProperty("regent_triggers", triggers);
        result.add("cast", cast);
        for (int i = 0; i <= triggers; i++) resolve(game);
        var regent = game.getCardState(hand);
        assertTrue(regent.isInZone(ZoneType.Battlefield));
        assertEquals(regent.getCounters(CounterEnumType.P1P1), expected);
        assertEquals(game.getStack().size(), 0);
        result.add("entry", entry(regent, old == null ? null : game.getCardState(old)));

        if (crypt != null) {
            var target = row.get("sweep").getAsString().equals("caster") ? a : b;
            var ability = crypt.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.ChangeZoneAll)
                    .findFirst().orElseThrow();
            game.getPhaseHandler().setPriority(a);
            ability.setActivatingPlayer(a);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(a, ability, playing -> {
                assertTrue(playing.canTarget(target));
                playing.getTargets().add(target);
            }));
            settle(game);
            resolve(game);
            triggers = regentTriggers(game, regent);
            assertEquals(triggers, row.get("sweep_triggers").getAsInt());
            for (int i = 0; i < triggers; i++) resolve(game);
            var sweep = new JsonObject();
            sweep.addProperty("triggers", triggers);
            sweep.addProperty("counters", game.getCardState(hand).getCounters(CounterEnumType.P1P1));
            sweep.add("zones", zones(game, a, b));
            result.add("sweep", sweep);
        }
        var name = row.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.murktide.output"), name), JSON.toJson(result));
    }
}
