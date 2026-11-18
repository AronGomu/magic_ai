package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.ManaType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

public class MagicAiLandSubtypeSettingTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String URBORG = "Urborg, Tomb of Yawgmoth";
    private static final String MOON = "Blood Moon";
    private static final String CLAIM = "Nature's Claim";
    private static final String FALLS = "Thundering Falls";
    private static final String VOLCANIC = "Volcanic Island";
    private final JsonObject result = new JsonObject();
    private String scenario;
    private UUID libraryFalls;
    private int libraryFallsCounter;
    private int surveilCalls;
    private int shuffleCalls;

    private class TracePlayer extends TestPlayer {
        TracePlayer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        TracePlayer(TracePlayer other) { super(other); }
        @Override public TestPlayer copy() { return new TracePlayer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            return super.priority(game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                Ability source, Game game) {
            if (target.getOriginalTarget() instanceof TargetCardInLibrary && "consumers".equals(scenario)) {
                assertEquals(playerA.getId(), getId());
                assertTrue(result.has("during_global"));
                assertFalse(result.has("search_candidates"));
                result.add("search_candidates", JSON.toJsonTree(target.possibleTargets(getId(), source, game, cards)
                        .stream().map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList())));
                assertTrue(super.chooseTarget(outcome, cards, target, source, game));
                assertEquals(FALLS, game.getCard(target.getFirstTarget()).getName());
                libraryFalls = target.getFirstTarget();
                libraryFallsCounter = game.getCard(libraryFalls).getZoneChangeCounter(game);
                return true;
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }

        @Override public void shuffleLibrary(Ability source, Game game) {
            if ("consumers".equals(scenario)) {
                assertEquals(playerA.getId(), getId());
                shuffleCalls++;
            }
            super.shuffleLibrary(source, game);
        }

        @Override public mage.players.Player.SurveilResult doSurveil(int count, Ability source, Game game) {
            surveilCalls++;
            return super.doSurveil(count, source, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new TracePlayer(name, range);
    }

    private Permanent permanent(Game game, TestPlayer player, String name) {
        return game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .filter(card -> card.getName().equals(name)).findFirst().orElse(null);
    }

    private String land(Game game, Permanent card) {
        assertNotNull(card);
        if (!card.isLand(game)) return "not-land";
        String types = card.getSubtype(game).stream().filter(SubType.getLandTypes()::contains)
                .map(SubType::toString).sorted().collect(Collectors.joining(","));
        String mana = card.getAbilities(game).getActivatedManaAbilities(Zone.BATTLEFIELD).stream()
                .flatMap(ability -> ability.getProducableManaTypes(game).stream())
                .distinct().map(MagicAiLandSubtypeSettingTest::symbol).sorted().collect(Collectors.joining());
        String text = card.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD).stream()
                .map(ability -> ability.getRule()).filter(rule -> rule.contains("Destroy target nonbasic")
                        || rule.contains("Search your library for")).findFirst()
                .map(rule -> rule.contains("Destroy") ? "destroy" : "fetch").orElse("-");
        if (card.getSuperType(game).contains(SuperType.BASIC)) text = "basic";
        return empty(types, "-") + "|" + empty(mana, "none") + "|" + text;
    }

    private static String symbol(ManaType type) {
        switch (type) {
            case BLACK: return "B";
            case BLUE: return "U";
            case GREEN: return "G";
            case RED: return "R";
            case WHITE: return "W";
            case COLORLESS: return "C";
            default: throw new AssertionError(type);
        }
    }

    private static String empty(String value, String fallback) {
        return value.isEmpty() ? fallback : value;
    }

    private void row(String key, Object... values) {
        if (!result.has(key)) result.add(key, JSON.toJsonTree(Arrays.asList(values)));
    }

    private void lands(Game game, String key, String... names) {
        if (!result.has(key)) row(key, Arrays.stream(names).map(name -> land(game, permanent(game, playerA, name))).toArray());
    }

    private void daze(Game game, String key) {
        if (result.has(key)) return;
        Card card = game.getPlayer(playerA.getId()).getHand().getCards(game).stream()
                .filter(item -> item.getName().equals("Daze")).findFirst().orElseThrow(AssertionError::new);
        AlternativeCostSourceAbility alternate = card.getAbilities().stream()
                .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                .findFirst().orElseThrow(AssertionError::new);
        List<String> candidates = alternate.getCosts().get(0).getTargets().get(0)
                .possibleTargets(playerA.getId(), card.getSpellAbility(), game)
                .stream().map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList());
        row(key, candidates.toArray());
    }

    private void capture(Game game) {
        if (scenario == null || game.getTurnNum() < 1) return;
        boolean moon = permanent(game, playerA, MOON) != null;
        if (scenario.equals("consumers")) {
            int life = game.getPlayer(playerA.getId()).getLife();
            if (!moon && !result.has("fetch_paid") && life == 19 && game.getStack().size() == 1) {
                row("fetch_paid", life, game.getStack().size());
            }
            if (moon && result.has("fetch_paid") && !result.has("during_global") && game.getStack().size() == 1) {
                lands(game, "during_global", "Wasteland", "Scalding Tarn", VOLCANIC);
            }
            if (!game.getStack().isEmpty()) return;
            Permanent falls = permanent(game, playerA, FALLS);
            if (moon && falls != null && !result.has("entry")) {
                assertEquals(libraryFalls, falls.getId());
                assertTrue(falls.getZoneChangeCounter(game) > libraryFallsCounter);
                row("shuffle_calls", shuffleCalls);
                row("entry", falls.isTapped(), surveilCalls > 0);
            }
            int otherLife = game.getPlayer(playerB.getId()).getLife();
            if (moon && otherLife == 18) row("price_life", life, otherLife);
            if (!moon && falls != null && result.has("price_life") && !result.has("restored")) {
                lands(game, "restored", "Wasteland", "Scalding Tarn", VOLCANIC, FALLS);
                Permanent waste = permanent(game, playerA, "Wasteland");
                Ability destroy = waste.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD).stream()
                        .filter(ability -> ability.getRule().contains("Destroy target nonbasic")).findFirst()
                        .orElseThrow(AssertionError::new);
                row("wasteland_targets", destroy.getTargets().get(0).possibleTargets(playerA.getId(), destroy, game)
                        .stream().map(id -> game.getPermanent(id).getName()).sorted().toArray());
            }
            return;
        }
        if (!game.getStack().isEmpty()) return;
        if (scenario.equals("dependency")) {
            if (!moon && !result.has("source_suppressed")) lands(game, "older_source", URBORG, "Island", "Sol Ring");
            if (moon && !result.has("source_suppressed")) lands(game, "source_suppressed", URBORG, "Island", "Sol Ring");
            if (moon && permanent(game, playerA, "Song of the Dryads") != null) {
                lands(game, "new_land_in_set", URBORG, "Island", "Sol Ring");
            }
            if (!moon && result.has("new_land_in_set")) lands(game, "restored", URBORG, "Island", "Sol Ring");
            return;
        }
        boolean lush = permanent(game, playerA, "Lush Growth") != null;
        boolean seas = permanent(game, playerA, "Spreading Seas") != null;
        boolean omen = permanent(game, playerA, "Prismatic Omen") != null;
        String stage = null;
        if (!lush && !result.has("multi_set")) stage = "initial";
        if (lush && !moon && !result.has("later_global")) stage = "multi_set";
        if (moon && !seas && !result.has("later_targeted")) {
            stage = "later_global";
            daze(game, "daze_during_global");
        }
        if (seas && !omen && !result.has("later_add")) {
            stage = "later_targeted";
            daze(game, "daze_after_targeted");
        }
        if (omen) stage = "later_add";
        if (!omen && seas && result.has("later_add")) stage = "without_add";
        if (!seas && moon && result.has("without_add")) stage = "without_targeted";
        if (!moon && lush && result.has("without_targeted")) stage = "without_global";
        if (!lush && result.has("without_global")) {
            stage = "restored";
            daze(game, "daze_restored");
        }
        if (stage != null) lands(game, stage, "Wasteland", VOLCANIC, "Island", "Mountain");
    }

    private void setup(String name) {
        scenario = name;
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
    }

    private void add(Zone zone, String name, int count) {
        addCard(zone, playerA, name, count);
    }

    private void cast(String name, String target) {
        if (target == null) castSpell(1, MAIN, playerA, name);
        else castSpell(1, MAIN, playerA, name, target);
        waitStackResolved(1, MAIN, playerA);
    }

    private void executeTo(int turn) {
        setStrictChooseMode(true);
        setStopAt(turn, PhaseStep.BEGIN_COMBAT);
        execute();
    }

    private void save() throws Exception {
        Files.write(Paths.get(System.getProperty("magicai.output"), scenario + ".json"),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }

    @Test public void timestamps() throws Exception {
        setup("timestamps");
        for (String name : Arrays.asList("Wasteland", VOLCANIC, "Island", "Mountain")) add(Zone.BATTLEFIELD, name, 1);
        add(Zone.BATTLEFIELD, "Forest", 6);
        add(Zone.BATTLEFIELD, "Wastes", 4);
        add(Zone.LIBRARY, "Island", 1);
        for (String name : Arrays.asList("Lush Growth", MOON, "Spreading Seas", "Prismatic Omen", "Daze")) {
            add(Zone.HAND, name, 1);
        }
        add(Zone.HAND, CLAIM, 4);
        cast("Lush Growth", "Wasteland");
        cast(MOON, null);
        cast("Spreading Seas", "Wasteland");
        cast("Prismatic Omen", null);
        setChoice(playerA, "Green");
        for (String name : Arrays.asList("Prismatic Omen", "Spreading Seas", MOON, "Lush Growth")) cast(CLAIM, name);
        executeTo(1);
        save();
    }

    @Test public void dependency() throws Exception {
        setup("dependency");
        for (String name : Arrays.asList(URBORG, "Island", "Sol Ring")) add(Zone.BATTLEFIELD, name, 1);
        add(Zone.BATTLEFIELD, "Forest", 3);
        add(Zone.BATTLEFIELD, "Wastes", 5);
        add(Zone.BATTLEFIELD, "Mountain", 1);
        for (String name : Arrays.asList(MOON, "Song of the Dryads", CLAIM)) add(Zone.HAND, name, 1);
        cast(MOON, null);
        cast("Song of the Dryads", "Sol Ring");
        cast(CLAIM, MOON);
        executeTo(1);
        save();
    }

    @Test public void consumers() throws Exception {
        setup("consumers");
        JsonObject fixture = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.fixture"))), StandardCharsets.UTF_8)).getAsJsonObject();
        String[] library = JSON.fromJson(fixture.get("search_library"), String[].class);
        for (int i = library.length - 1; i >= 0; i--) add(Zone.LIBRARY, library[i], 1);
        addCard(Zone.LIBRARY, playerB, "Island", 3);
        add(Zone.BATTLEFIELD, "Scalding Tarn@paid", 1);
        add(Zone.BATTLEFIELD, "Scalding Tarn@spare", 1);
        for (String name : Arrays.asList("Wasteland", VOLCANIC, "Vedalken Orrery", "Forest")) add(Zone.BATTLEFIELD, name, 1);
        add(Zone.BATTLEFIELD, "Mountain", 4);
        addCard(Zone.BATTLEFIELD, playerB, VOLCANIC + "@opposing");
        for (String name : Arrays.asList(MOON, "Price of Progress", CLAIM)) add(Zone.HAND, name, 1);
        activateManaAbility(1, MAIN, playerA, "{T}: Add {R}", 3);
        activateAbility(1, MAIN, playerA, "@paid {T}, Pay 1 life");
        addTarget(playerA, fixture.get("search_choice").getAsString());
        cast(MOON, null);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "@spare {T}: Add {R}");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Price of Progress");
        castSpell(3, MAIN, playerA, CLAIM, MOON);
        waitStackResolved(3, MAIN, playerA);
        activateAbility(3, MAIN, playerA, "{T}, Sacrifice", "@opposing");
        executeTo(3);
        row("resolved", permanent(currentGame, playerA, "Wasteland") == null,
                permanent(currentGame, playerB, VOLCANIC) == null);
        save();
    }
}
