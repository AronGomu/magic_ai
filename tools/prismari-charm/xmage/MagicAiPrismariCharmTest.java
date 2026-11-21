package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.Mode;
import mage.abilities.Modes;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.target.Target;
import mage.target.TargetCard;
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
public class MagicAiPrismariCharmTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String CHARM = "Prismari Charm";

    private final JsonObject window;
    private final boolean mirrored;
    private final int mode;
    private final List<String> selectedNames;
    private final List<String> topNames;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID charmId;

    public MagicAiPrismariCharmTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
        this.mode = window.get("mode").getAsInt();
        this.selectedNames = strings(window, "targets");
        this.topNames = strings(window, "top");
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String fixture = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.prismari.input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(fixture).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {row.get("name").getAsString(), row, mirrored});
            }
        });
        return rows;
    }

    private static List<String> strings(JsonObject row, String key) {
        List<String> result = new ArrayList<>();
        if (row.has(key)) row.getAsJsonArray(key).forEach(value -> result.add(value.getAsString()));
        return result;
    }

    private String label(Game game, UUID id) {
        if (id.equals(caster.getId())) return "Caster";
        if (id.equals(opponent.getId())) return "Opponent";
        return game.getObject(id).getName();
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

        @Override public Mode chooseMode(Modes modes, Ability source, Game game) {
            assertEquals(CHARM, game.getCard(source.getSourceId()).getName());
            assertEquals(caster.getId(), source.getControllerId());
            Mode selected = modes.get(modes.getModeId(mode + 1));
            assertTrue(modes.getAvailableModes(source, game).contains(selected));
            assertTrue(selected.getTargets().canChoose(caster.getId(), source, game));
            return selected;
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (charmId == null || !charmId.equals(source.getSourceId())) return super.chooseTarget(outcome, target, source, game);
            int index = target.getTargets().size();
            if (index == selectedNames.size()) return false;
            String name = selectedNames.get(index);
            UUID id = target.possibleTargets(getId(), source, game).stream()
                    .filter(candidate -> name.equals(label(game, candidate))).findFirst().orElseThrow(AssertionError::new);
            target.addTarget(id, source, game);
            assertTrue(target.contains(id));
            return true;
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (charmId == null || !charmId.equals(source.getSourceId())) return super.chooseTarget(outcome, cards, target, source, game);
            assertEquals(0, mode);
            assertEquals(caster.getId(), getId());
            assertFalse(result.has("surveil"));
            assertEquals(2, target.getMaxNumberOfTargets());
            assertTrue(getHand().isEmpty());
            List<Card> looked = new ArrayList<>(getLibrary().getTopCards(game, 2));
            assertEquals(Arrays.asList("Ponder", "Mountain"), looked.stream().map(Card::getName).collect(Collectors.toList()));
            List<String> graveyard = new ArrayList<>();
            for (Card card : looked) {
                assertTrue(cards.contains(card.getId()));
                if (!topNames.contains(card.getName())) {
                    target.add(card.getId(), game);
                    graveyard.add(card.getName());
                }
            }
            JsonObject surveil = new JsonObject();
            surveil.add("looked", JSON.toJsonTree(looked.stream().map(Card::getName).collect(Collectors.toList())));
            surveil.add("top", JSON.toJsonTree(topNames));
            surveil.add("graveyard", JSON.toJsonTree(graveyard));
            result.add("surveil", surveil);
            return true;
        }

        @Override public boolean choose(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (charmId == null || !charmId.equals(source.getSourceId())) return super.choose(outcome, cards, target, source, game);
            assertEquals(0, mode);
            assertTrue(result.has("surveil"));
            // The native library chooser moves the first selected card first, leaving the last selection on top.
            for (int i = topNames.size() - 1; i >= 0; --i) {
                String name = topNames.get(i);
                for (Card card : cards.getCards(game)) {
                    if (name.equals(card.getName())) {
                        target.add(card.getId(), game);
                        return true;
                    }
                }
            }
            throw new AssertionError("No scripted top placement");
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void captureInitial(Game game) {
        Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> CHARM.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
        charmId = hand.getId();
        Ability printed = hand.getSpellAbility().copy();
        printed.setControllerId(caster.getId());
        List<Integer> modes = new ArrayList<>();
        List<List<String>> candidates = new ArrayList<>();
        List<List<Integer>> counts = new ArrayList<>();
        for (int i = 0; i < 3; i++) {
            Mode option = printed.getModes().get(printed.getModes().getModeId(i + 1));
            if (option.getTargets().canChoose(caster.getId(), printed, game)) modes.add(i);
            if (option.getTargets().isEmpty()) {
                candidates.add(Arrays.asList());
                counts.add(Arrays.asList(0, 0));
            } else {
                Target target = option.getTargets().get(0);
                candidates.add(target.possibleTargets(caster.getId(), printed, game).stream()
                        .map(id -> label(game, id)).sorted().collect(Collectors.toList()));
                counts.add(Arrays.asList(target.getMinNumberOfTargets(), target.getMaxNumberOfTargets()));
            }
        }
        assertTrue(modes.contains(mode));
        JsonObject initial = new JsonObject();
        initial.addProperty("mana_value", hand.getManaValue());
        initial.add("modes", JSON.toJsonTree(modes));
        initial.add("candidates", JSON.toJsonTree(candidates));
        initial.add("target_counts", JSON.toJsonTree(counts));
        result.add("initial", initial);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) captureInitial(game);
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell charm = (Spell) game.getStack().getFirstOrNull();
        if (!CHARM.equals(charm.getName())) return;
        assertEquals(charmId, charm.getSourceId());
        assertEquals(caster.getId(), charm.getControllerId());
        Ability ability = charm.getSpellAbility();
        Modes modes = ability.getModes();
        assertEquals(1, modes.getSelectedModes().size());
        assertEquals(modes.getModeId(mode + 1), modes.getSelectedModes().get(0));
        Target target = modes.getMode().getTargets().isEmpty() ? null : modes.getMode().getTargets().get(0);
        List<UUID> ids = target == null ? Arrays.asList() : target.getTargets();
        if (!result.has("cast")) {
            List<String> selected = ids.stream().map(id -> label(game, id)).sorted().collect(Collectors.toList());
            assertEquals(selectedNames.stream().sorted().collect(Collectors.toList()), selected);
            JsonObject cast = new JsonObject();
            cast.addProperty("mode", mode);
            cast.add("targets", JSON.toJsonTree(selected));
            cast.addProperty("mana_paid", charm.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.addProperty("stack_size", game.getStack().size());
            result.add("cast", cast);
        }
        boolean boltResolved = !window.has("bolt") || game.getPlayer(opponent.getId()).getGraveyard().getCards(game)
                .stream().anyMatch(card -> "Lightning Bolt".equals(card.getName()));
        if (!result.has("before_resolution") && boltResolved) {
            List<String> remaining = new ArrayList<>();
            for (UUID id : ids) {
                if (!target.hasChangedZones(id, game) && target.stillLegalTarget(caster.getId(), id, ability, game)) {
                    remaining.add(label(game, id));
                }
            }
            remaining.sort(String::compareTo);
            JsonObject before = new JsonObject();
            before.add("remaining_targets", JSON.toJsonTree(remaining));
            before.addProperty("stack_size", game.getStack().size());
            result.add("before_resolution", before);
        }
    }

    private JsonObject board(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> hands = new ArrayList<>();
        List<List<List<Object>>> damage = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        List<Integer> libraries = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            mage.players.Player player = game.getPlayer(seat.getId());
            List<Permanent> permanents = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(seat.getId())).collect(Collectors.toList());
            battlefield.add(permanents.stream().map(Card::getName).sorted().collect(Collectors.toList()));
            damage.add(permanents.stream().filter(card -> card.getDamage() > 0)
                    .map(card -> Arrays.<Object>asList(card.getName(), card.getDamage())).collect(Collectors.toList()));
            graveyard.add(player.getGraveyard().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList()));
            hands.add(player.getHand().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList()));
            life.add(player.getLife());
            libraries.add(player.getLibrary().size());
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("hands", JSON.toJsonTree(hands));
        state.add("library_sizes", JSON.toJsonTree(libraries));
        state.add("life", JSON.toJsonTree(life));
        state.add("damage", JSON.toJsonTree(damage));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test public void prismari() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        for (String card : Arrays.asList("Forest", "Mountain", "Ponder")) addCard(Zone.LIBRARY, caster, card);
        for (String card : Arrays.asList("Forest", "Plains", "Swamp")) addCard(Zone.LIBRARY, opponent, card);
        addCard(Zone.HAND, caster, CHARM);
        addCard(Zone.HAND, opponent, "Brainstorm");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, caster, "Mountain");
        TestPlayer owner = window.has("own_permanents") ? caster : opponent;
        for (String permanent : strings(window, "permanents")) addCard(Zone.BATTLEFIELD, owner, permanent);
        castSpell(1, MAIN, caster, CHARM);
        if (window.has("bolt")) {
            addCard(Zone.HAND, opponent, "Lightning Bolt");
            addCard(Zone.BATTLEFIELD, opponent, "Mountain");
            castSpell(1, MAIN, opponent, "Lightning Bolt", window.get("bolt").getAsString(), CHARM);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(result.has("initial"));
        assertTrue(result.has("cast"));
        assertTrue(result.has("before_resolution"));
        assertEquals(mode == 0, result.has("surveil"));
        assertEquals(Zone.GRAVEYARD, currentGame.getState().getZone(charmId));
        assertTrue(currentGame.getStack().isEmpty());
        result.add("final", board(currentGame));
        String filename = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.prismari.output"), filename),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
