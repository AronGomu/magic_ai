package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.TriggeredAbility;
import mage.abilities.keyword.FlyingAbility;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public final class MagicAiMurktideRegentTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String REGENT = "Murktide Regent";
    private static final String CRYPT = "Tormod's Crypt";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final JsonObject row;
    private final String name;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private UUID entrant;
    private UUID watcher;
    private int castTriggers;
    private int sweepTriggers;

    public MagicAiMurktideRegentTest(String name, JsonObject row, boolean mirrored) {
        this.name = name;
        this.row = row;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String fixture = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.murktide.input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(fixture).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {row.get("name").getAsString(), row, mirrored});
            }
        });
        return rows;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }

        @Override public TriggeredAbility chooseTriggeredAbility(List<TriggeredAbility> abilities, Game game) {
            if (abilities.stream().allMatch(ability -> REGENT.equals(ability.getSourceObject(game).getName()))) {
                return abilities.get(0);
            }
            return super.chooseTriggeredAbility(abilities, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private boolean flag(String key) {
        return row.has(key) && row.get(key).getAsBoolean();
    }

    private JsonObject zones(Game game) {
        List<List<String>> graveyards = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        for (TestPlayer player : Arrays.asList(a, b)) {
            graveyards.add(game.getPlayer(player.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(player.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
        }
        JsonObject result = new JsonObject();
        result.add("graveyard", JSON.toJsonTree(graveyards));
        result.add("exile", JSON.toJsonTree(exile));
        return result;
    }

    private int counters(Game game, UUID object) {
        return game.getPermanent(object).getCounters(game).getCount(CounterType.P1P1);
    }

    private int regentTriggers(Game game, UUID source) {
        int count = 0;
        for (StackObject item : game.getStack()) {
            Card card = game.getCard(item.getSourceId());
            if (item instanceof StackAbility
                    && ((StackAbility) item).getStackAbility() instanceof TriggeredAbility
                    && card != null && REGENT.equals(card.getName())) {
                assertEquals(source, item.getSourceId());
                count++;
            }
        }
        return count;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (entrant == null) {
            entrant = game.getPlayer(a.getId()).getHand().getCards(game).stream()
                    .filter(card -> REGENT.equals(card.getName())).findFirst().orElseThrow(AssertionError::new).getId();
            if (flag("watcher")) {
                watcher = game.getBattlefield().getAllActivePermanents(a.getId()).stream()
                        .filter(permanent -> REGENT.equals(permanent.getName())).findFirst()
                        .orElseThrow(AssertionError::new).getId();
            }
        }
        if (requiresSixDelves()) {
            captureTaxAvailability(game);
            return;
        }
        for (StackObject item : game.getStack()) {
            if (!(item instanceof Spell) || !entrant.equals(item.getSourceId())) continue;
            Spell spell = (Spell) item;
            castTriggers = Math.max(castTriggers, regentTriggers(game, watcher));
            JsonObject cast = new JsonObject();
            cast.add("zones", zones(game));
            long manaSpent = game.getBattlefield().getAllActivePermanents(a.getId()).stream()
                    .filter(p -> p.getName().equals("Island") && p.isTapped()).count();
            assertEquals(row.get("islands").getAsInt(), manaSpent);
            cast.addProperty("mana_spent", manaSpent);
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("regent_triggers", castTriggers);
            result.add("cast", cast);
            return;
        }
        Permanent regent = game.getPermanent(entrant);
        if (regent == null) return;
        if (!result.has("entry")) {
            assertTrue(result.has("cast"));
            JsonObject entry = new JsonObject();
            entry.addProperty("counters", counters(game, entrant));
            entry.add("old_counters", JSON.toJsonTree(watcher == null ? null : counters(game, watcher)));
            entry.addProperty("flying", regent.hasAbility(FlyingAbility.getInstance(), game));
            entry.add("size", JSON.toJsonTree(Arrays.asList(regent.getPower().getValue(), regent.getToughness().getValue())));
            result.add("entry", entry);
        }
        if (row.has("sweep")) sweepTriggers = Math.max(sweepTriggers, regentTriggers(game, entrant));
    }

    private boolean requiresSixDelves() {
        return row.getAsJsonArray("delve").size() == 6;
    }

    private void captureTaxAvailability(Game game) {
        int blue = game.getPlayer(a.getId()).getManaPool().getBlue();
        if (blue != row.get("islands").getAsInt() || result.has("cast_unavailable")) return;
        boolean offered = a.getPlayable(game, true).stream()
                .anyMatch(ability -> entrant.equals(ability.getSourceId()));
        assertFalse("the pinned playable list checks delve before the generic increase", offered);
        assertEquals(Zone.HAND, game.getState().getZone(entrant));
        assertTrue(game.getStack().isEmpty());
        JsonObject refused = new JsonObject();
        refused.addProperty("available_blue", blue);
        refused.addProperty("mana_value", game.getCard(entrant).getManaValue());
        refused.add("zones", zones(game));
        result.add("cast_unavailable", refused);
    }

    @Test public void murktide() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Island");
        addCard(Zone.LIBRARY, b, "Island");
        addCard(Zone.HAND, a, REGENT);
        addCard(Zone.HAND, b, "Grizzly Bears");
        addCard(Zone.EXILED, a, "Brainstorm");
        addCard(Zone.GRAVEYARD, b, "Ponder");
        addCard(Zone.GRAVEYARD, b, "Forest");
        row.getAsJsonArray("graveyard").forEach(card -> addCard(Zone.GRAVEYARD, a, card.getAsString()));
        int islands = row.get("islands").getAsInt();
        addCard(Zone.BATTLEFIELD, a, "Island", islands);
        if (flag("watcher")) addCard(Zone.BATTLEFIELD, a, REGENT);
        if (row.has("sweep")) addCard(Zone.BATTLEFIELD, a, CRYPT);
        if (row.has("cost_effect")) addCard(Zone.BATTLEFIELD, b, row.get("cost_effect").getAsString());
        if (flag("torpor_orb")) addCard(Zone.BATTLEFIELD, b, "Torpor Orb");

        disableManaAutoPayment(a);
        activateManaAbility(1, MAIN, a, "{T}: Add {U}", islands);
        if (!requiresSixDelves()) {
            castSpell(1, MAIN, a, REGENT);
            setChoice(a, "Blue", islands);
            if (row.getAsJsonArray("delve").size() > 0) {
                setChoice(a, "Exile up to");
                row.getAsJsonArray("delve").forEach(card -> setChoice(a, card.getAsString()));
            }
        }
        if (row.has("sweep")) {
            waitStackResolved(1, MAIN, a);
            TestPlayer target = row.get("sweep").getAsString().equals("caster") ? a : b;
            activateAbility(1, MAIN, a, "{T}, Sacrifice", target);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        if (requiresSixDelves()) {
            assertTrue(result.has("cast_unavailable"));
            assertEquals(Zone.HAND, game.getState().getZone(entrant));
            writeProjection();
            return;
        }
        int entryCounters = row.get("entry_counters").getAsInt();
        assertEquals(watcher == null ? 0 : entryCounters, castTriggers);
        assertEquals(entryCounters, result.getAsJsonObject("entry").get("counters").getAsInt());
        assertTrue(result.getAsJsonObject("entry").get("flying").getAsBoolean());
        if (row.has("sweep")) {
            assertEquals(row.get("sweep_triggers").getAsInt(), sweepTriggers);
            assertEquals(entryCounters + sweepTriggers, counters(game, entrant));
            JsonObject sweep = new JsonObject();
            sweep.addProperty("triggers", sweepTriggers);
            sweep.addProperty("counters", counters(game, entrant));
            sweep.add("zones", zones(game));
            result.add("sweep", sweep);
        }
        assertTrue(game.getStack().isEmpty());
        writeProjection();
    }

    private void writeProjection() throws Exception {
        Files.write(Paths.get(System.getProperty("magicai.murktide.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
