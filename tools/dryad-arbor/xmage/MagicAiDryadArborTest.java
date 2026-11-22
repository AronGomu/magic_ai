package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.ObjectColor;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.players.Player;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiDryadArborTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.arbor.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject input;
    private final int seat;
    private final JsonObject row = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;

    public MagicAiDryadArborTest(JsonObject input, int seat) {
        this.input = input;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "seat={1}")
    public static List<Object[]> seats() throws Exception {
        byte[] bytes = Files.readAllBytes(Paths.get(System.getProperty(IO + "input")));
        JsonObject input = JsonParser.parseString(new String(bytes, StandardCharsets.UTF_8)).getAsJsonObject();
        return Arrays.asList(new Object[] {input, 0}, new Object[] {input, 1});
    }

    private class SearchPlayer extends TestPlayer {
        SearchPlayer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        SearchPlayer(SearchPlayer player) {
            super(player);
        }

        @Override public TestPlayer copy() {
            return new SearchPlayer(this);
        }

        @Override
        public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInLibrary)) {
                return super.chooseTarget(outcome, cards, target, source, game);
            }
            assertEquals(a.getId(), getId());
            assertTrue(row.has("activation_stack"));
            assertFalse(row.has("candidates"));
            row.add("candidates", JSON.toJsonTree(target.possibleTargets(getId(), source, game, cards)
                    .stream().map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList())));
            assertTrue(super.chooseTarget(outcome, cards, target, source, game));
            row.addProperty("selected", game.getCard(target.getFirstTarget()).getName());
            return true;
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new SearchPlayer(name, range);
    }

    private void start() {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, b, "Island");
    }

    private String text(String key) {
        return input.get(key).getAsString();
    }

    private static Card card(Iterable<Card> cards, String name) {
        for (Card card : cards) {
            if (card.getName().equals(name)) return card;
        }
        throw new AssertionError("Missing " + name);
    }

    private static Permanent permanent(Player owner, String name, Game game) {
        return game.getBattlefield().getAllActivePermanents(owner.getId()).stream()
                .filter(card -> card.getName().equals(name)).findFirst().orElseThrow(AssertionError::new);
    }

    private static List<Integer> stats(Card card) {
        return Arrays.asList(card.getPower().getValue(), card.getToughness().getValue());
    }

    private static JsonObject state(Card card, Game game) {
        JsonObject row = new JsonObject();
        row.add("types", JSON.toJsonTree(card.getCardType(game).stream().map(Object::toString)
                .sorted().collect(Collectors.toList())));
        row.add("subtypes", JSON.toJsonTree(card.getSubtype(game).stream().map(SubType::getDescription)
                .sorted().collect(Collectors.toList())));
        ObjectColor color = card.getColor(game);
        row.addProperty("green", color.isGreen() && color.getColorCount() == 1);
        row.addProperty("basic", card.getSuperType(game).contains(SuperType.BASIC));
        row.add("stats", JSON.toJsonTree(stats(card)));
        row.addProperty("mana_value", card.getManaValue());
        return row;
    }

    private static String manaName(Mana mana) {
        assertEquals(1, mana.count());
        if (mana.getGreen() == 1) return "Green";
        if (mana.getRed() == 1) return "Red";
        assertEquals(1, mana.getBlue());
        return "Blue";
    }

    private static List<String> mana(Permanent land, Game game) {
        return land.getAbilities(game).getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, land.getControllerId(), game)
                .stream().flatMap(ability -> ability.getNetMana(game).stream())
                .map(MagicAiDryadArborTest::manaName).distinct().sorted().collect(Collectors.toList());
    }

    private void finish(int turn, PhaseStep step, String window) throws Exception {
        setStrictChooseMode(true);
        setStopAt(turn, step);
        execute();
        Files.write(Paths.get(System.getProperty(IO + "output"),
                window + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(row).getBytes(StandardCharsets.UTF_8));
    }

    @Test
    public void play() throws Exception {
        start();
        String name = text("land");
        String second = text("second_land");
        addCard(Zone.HAND, a, name);
        addCard(Zone.HAND, a, second);
        addCard(Zone.HAND, b, second);
        addCard(Zone.LIBRARY, a, "Island");
        UUID[] id = new UUID[1];
        int[] stamp = new int[1];
        runCode("Arbor in hand", 1, MAIN, a, (info, player, game) -> {
            Card hand = card(player.getHand().getCards(game), name);
            id[0] = hand.getId();
            stamp[0] = hand.getZoneChangeCounter(game);
            row.add("hand", state(hand, game));
            row.addProperty("cast_offered", player.getPlayable(game, true).stream()
                    .anyMatch(ability -> ability.getSourceId().equals(id[0]) && ability instanceof SpellAbility));
            Player other = game.getPlayer(b.getId());
            assertFalse(other.playLand(card(other.getHand().getCards(game), second), game, false));
        });
        playLand(1, MAIN, a, name);
        runCode("land play and fresh mana", 1, MAIN, a, (info, player, game) -> {
            Permanent arbor = permanent(player, name, game);
            assertEquals(id[0], arbor.getId());
            assertNotEquals(stamp[0], arbor.getZoneChangeCounter(game));
            assertFalse(player.playLand(card(player.getHand().getCards(game), second), game, false));
            row.add("entry", state(arbor, game));
            row.addProperty("lands_played", player.getLandsPlayed());
            row.addProperty("entry_tapped", arbor.isTapped());
            row.addProperty("entry_stack", game.getStack().size());
            row.add("fresh_mana", JSON.toJsonTree(mana(arbor, game)));
        });
        runCode("fresh attack", 1, PhaseStep.BEGIN_COMBAT, a, (info, player, game) ->
                row.addProperty("fresh_attack", permanent(player, name, game).canAttack(b.getId(), game)));
        runCode("ready attack", 3, PhaseStep.BEGIN_COMBAT, a, (info, player, game) ->
                row.addProperty("ready_attack", permanent(player, name, game).canAttack(b.getId(), game)));
        runCode("ready mana", 3, PhaseStep.POSTCOMBAT_MAIN, a, (info, player, game) ->
                row.add("ready_mana", JSON.toJsonTree(mana(permanent(player, name, game), game))));
        activateManaAbility(3, PhaseStep.POSTCOMBAT_MAIN, a, "{T}: Add {G}");
        runCode("immediate green mana", 3, PhaseStep.POSTCOMBAT_MAIN, a, (info, player, game) -> {
            row.addProperty("paid_green", player.getManaPool().getGreen());
            row.addProperty("tapped", permanent(player, name, game).isTapped());
            row.addProperty("mana_stack", game.getStack().size());
        });
        finish(3, PhaseStep.END_TURN, "play");
    }

    @Test
    public void fetch() throws Exception {
        start();
        String name = text("land");
        String source = text("fetch");
        String attackerName = text("attacker");
        addCard(Zone.BATTLEFIELD, a, source);
        addCard(Zone.HAND, a, text("second_land"));
        addCard(Zone.BATTLEFIELD, a, "Nethergoyf");
        addCard(Zone.BATTLEFIELD, b, attackerName);
        JsonArray library = input.getAsJsonArray("library");
        for (int i = library.size() - 1; i >= 0; i--) {
            addCard(Zone.LIBRARY, a, library.get(i).getAsString());
        }
        UUID[] id = new UUID[1];
        int[] stamps = new int[2];
        runCode("Arbor in library", 1, MAIN, a, (info, player, game) -> {
            Card inLibrary = card(player.getLibrary().getCards(game), name);
            id[0] = inLibrary.getId();
            stamps[0] = inLibrary.getZoneChangeCounter(game);
        });
        activateAbility(1, MAIN, a, "{T}, Pay 1 life");
        runCode("fetch activation cost and stack", 1, MAIN, a, (info, player, game) -> {
            assertFalse(row.has("selected"));
            assertNotNull(card(player.getGraveyard().getCards(game), source));
            row.addProperty("activation_life", player.getLife());
            row.addProperty("activation_stack", game.getStack().size());
        });
        addTarget(a, name);
        addTarget(a, TestPlayer.TARGET_SKIP);
        waitStackResolved(1, MAIN, a);
        runCode("Arbor entered through native search", 1, MAIN, a, (info, player, game) -> {
            Permanent arbor = permanent(player, name, game);
            assertEquals(id[0], arbor.getId());
            stamps[1] = arbor.getZoneChangeCounter(game);
            assertNotEquals(stamps[0], stamps[1]);
            row.add("entry", state(arbor, game));
            row.addProperty("entry_tapped", arbor.isTapped());
            row.addProperty("entry_stack", game.getStack().size());
            row.addProperty("lands_played", player.getLandsPlayed());
            row.add("fresh_mana", JSON.toJsonTree(mana(arbor, game)));
        });
        playLand(1, MAIN, a, text("second_land"));
        attack(2, b, attackerName, a);
        runCode("block with a summoning-sick Arbor", 2, PhaseStep.DECLARE_ATTACKERS, b,
                (info, player, game) -> {
                    Permanent arbor = permanent(a, name, game);
                    assertTrue(arbor.hasSummoningSickness());
                    row.addProperty("block_legal", arbor.canBlock(permanent(b, attackerName, game).getId(), game));
                });
        block(2, a, name, attackerName);
        runCode("combat deaths", 2, PhaseStep.POSTCOMBAT_MAIN, b, (info, player, game) -> {
            Player owner = game.getPlayer(a.getId());
            Card grave = card(owner.getGraveyard().getCards(game), name);
            assertEquals(id[0], grave.getId());
            assertNotEquals(stamps[1], grave.getZoneChangeCounter(game));
            row.addProperty("combat_life", owner.getLife());
            row.add("graveyard", state(grave, game));
            row.addProperty("attacker_died", player.getGraveyard().getCards(game).stream()
                    .anyMatch(card -> card.getName().equals(attackerName)));
            row.add("goyf_stats", JSON.toJsonTree(stats(permanent(a, "Nethergoyf", game))));
        });
        finish(2, PhaseStep.END_TURN, "fetch");
    }

    private void layer(String key, int[] stamp) {
        runCode(key, 1, MAIN, a, (info, player, game) -> {
            Permanent arbor = permanent(player, text("land"), game);
            int now = arbor.getZoneChangeCounter(game);
            if (key.equals("before")) stamp[0] = now;
            assertEquals(stamp[0], now);
            JsonObject layer = new JsonObject();
            layer.add("arbor", state(arbor, game));
            layer.add("mana", JSON.toJsonTree(mana(arbor, game)));
            row.add(key, layer);
        });
    }

    @Test
    public void layers() throws Exception {
        start();
        addCard(Zone.BATTLEFIELD, a, text("land"));
        JsonArray setters = input.getAsJsonArray("setters");
        JsonArray removal = input.getAsJsonArray("removal");
        String moon = setters.get(0).getAsString();
        String harbinger = setters.get(1).getAsString();
        String bolt = removal.get(0).getAsString();
        String disenchant = removal.get(1).getAsString();
        for (String spell : Arrays.asList(moon, harbinger, bolt, disenchant)) addCard(Zone.HAND, a, spell);
        for (String basic : Arrays.asList("Mountain@red1", "Mountain@red2", "Forest@green1",
                "Forest@green2", "Forest@green3", "Plains", "Island@blue1", "Island@blue2", "Island@blue3")) {
            addCard(Zone.BATTLEFIELD, a, basic);
        }
        int[] stamp = new int[1];
        layer("before", stamp);
        activateManaAbility(1, MAIN, a, "@red1 {T}: Add {R}");
        activateManaAbility(1, MAIN, a, "@green1 {T}: Add {G}");
        activateManaAbility(1, MAIN, a, "@green2 {T}: Add {G}");
        castSpell(1, MAIN, a, moon);
        waitStackResolved(1, MAIN, a);
        layer("mountain", stamp);
        activateManaAbility(1, MAIN, a, "@blue1 {T}: Add {U}");
        activateManaAbility(1, MAIN, a, "@blue2 {T}: Add {U}");
        activateManaAbility(1, MAIN, a, "@blue3 {T}: Add {U}");
        castSpell(1, MAIN, a, harbinger);
        waitStackResolved(1, MAIN, a);
        layer("island", stamp);
        activateManaAbility(1, MAIN, a, "@red2 {T}: Add {R}");
        castSpell(1, MAIN, a, bolt, harbinger);
        waitStackResolved(1, MAIN, a);
        layer("after_bolt", stamp);
        activateManaAbility(1, MAIN, a, "{T}: Add {W}");
        activateManaAbility(1, MAIN, a, "@green3 {T}: Add {G}");
        castSpell(1, MAIN, a, disenchant, moon);
        waitStackResolved(1, MAIN, a);
        layer("restored", stamp);
        finish(1, PhaseStep.BEGIN_COMBAT, "layers");
    }
}
