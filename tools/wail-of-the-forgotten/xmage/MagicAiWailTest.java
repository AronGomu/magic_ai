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
import mage.target.common.TargetDiscard;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.io.Serializable;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiWailTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String WAIL = "Wail of the Forgotten";

    private final JsonObject window;
    private final boolean mirrored;
    private final List<Integer> requested = new ArrayList<>();
    private final List<Map<String, ?>> choices = new ArrayList<>();
    private final List<String> revealed = new ArrayList<>();
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID wailId;

    public MagicAiWailTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
        window.getAsJsonArray("modes").forEach(mode -> requested.add(mode.getAsInt()));
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String fixture = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.wail.input"))),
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

    private List<String> strings(String key) {
        List<String> result = new ArrayList<>();
        window.getAsJsonArray(key).forEach(value -> result.add(value.getAsString()));
        return result;
    }

    private String label(Game game, UUID id) {
        if (id.equals(caster.getId())) return "Caster";
        if (id.equals(opponent.getId())) return "Opponent";
        return game.getObject(id).getName();
    }

    private boolean isWail(Ability ability) {
        return ability != null && wailId != null && wailId.equals(ability.getSourceId());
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
            assertTrue(isWail(source));
            assertEquals(caster.getId(), getId());
            int chosen = modes.getSelectedModes().size();
            if (chosen == requested.size()) return null;
            Mode mode = modes.get(modes.getModeId(requested.get(chosen) + 1));
            assertTrue(modes.getAvailableModes(source, game).contains(mode));
            return mode;
        }

        private boolean pickDiscard(Target target, Ability source, Game game) {
            assertEquals(opponent.getId(), getId());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            String name = window.get("discard").getAsString();
            Card card = getHand().getCards(game).stream().filter(c -> name.equals(c.getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            assertTrue(target.canTarget(card.getId(), source, game));
            target.addTarget(card.getId(), source, game);
            return true;
        }

        @Override public boolean choose(Outcome outcome, Target target, Ability source, Game game, Map<String, Serializable> options) {
            if (isWail(source) && target instanceof TargetDiscard) return pickDiscard(target, source, game);
            return super.choose(outcome, target, source, game, options);
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (!isWail(source)) return super.chooseTarget(outcome, target, source, game);
            if (target instanceof TargetDiscard) return pickDiscard(target, source, game);
            assertEquals(caster.getId(), getId());
            String name = source.getModes().getMode().getId().equals(source.getModes().getModeId(1))
                    ? window.get("permanent").getAsString() : "Opponent";
            UUID id = target.possibleTargets(getId(), source, game).stream()
                    .filter(candidate -> name.equals(label(game, candidate))).findFirst().orElseThrow(AssertionError::new);
            target.addTarget(id, source, game);
            return true;
        }

        @Override public Cards discard(int amount, boolean random, boolean payForCost, Ability source, Game game) {
            if (!isWail(source)) return super.discard(amount, random, payForCost, source, game);
            assertEquals(opponent.getId(), getId());
            assertEquals(1, amount);
            assertFalse(random);
            List<String> available = getHand().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
            Cards discarded = super.discard(amount, random, payForCost, source, game);
            if (!discarded.isEmpty()) {
                assertEquals(1, discarded.size());
                String chosen = discarded.getCards(game).iterator().next().getName();
                assertEquals(window.get("discard").getAsString(), chosen);
                choices.add(Map.of("discard", Map.of("available", available, "chosen", chosen)));
            }
            return discarded;
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (!isWail(source)) return super.chooseTarget(outcome, cards, target, source, game);
            assertEquals(caster.getId(), getId());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            List<Card> top = new ArrayList<>(getLibrary().getTopCards(game, 3));
            List<String> looked = top.stream().map(Card::getName).collect(Collectors.toList());
            assertEquals(top.size(), cards.size());
            for (Card card : top) assertTrue(cards.contains(card.getId()));
            String name = window.has("keep") ? window.get("keep").getAsString() : looked.get(0);
            Card chosen = top.stream().filter(card -> name.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
            target.add(chosen.getId(), game);
            choices.add(Map.of("look", Map.of("looked", looked, "kept", chosen.getName())));
            return true;
        }

        @Override public void revealCards(Ability source, Cards cards, Game game) {
            if (isWail(source)) cards.getCards(game).forEach(card -> revealed.add(card.getName()));
            super.revealCards(source, cards, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void captureInitial(Game game) {
        Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> WAIL.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
        wailId = hand.getId();
        Ability printed = hand.getSpellAbility().copy();
        printed.setControllerId(caster.getId());
        Modes modes = printed.getModes();
        List<Integer> available = new ArrayList<>();
        List<List<String>> candidates = new ArrayList<>();
        List<Mode> possible = modes.getAvailableModes(printed, game);
        for (int i = 0; i < 3; i++) {
            Mode option = modes.get(modes.getModeId(i + 1));
            if (possible.contains(option)) available.add(i);
            candidates.add(option.getTargets().isEmpty() ? List.of() : option.getTargets().get(0)
                    .possibleTargets(caster.getId(), printed, game).stream()
                    .map(id -> label(game, id)).sorted().collect(Collectors.toList()));
        }
        result.add("initial", JSON.toJsonTree(Map.of("mana_value", hand.getManaValue(),
                "available_modes", available, "candidates", candidates,
                "minimum", modes.getMinModes(), "maximum", Math.min(available.size(), modes.getMaxModes(game, printed)))));
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) captureInitial(game);
        if (result.has("cast") || !(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell spell = (Spell) game.getStack().getFirstOrNull();
        if (!WAIL.equals(spell.getName())) return;
        assertEquals(wailId, spell.getSourceId());
        assertEquals(caster.getId(), spell.getControllerId());
        Modes modes = spell.getSpellAbility().getModes();
        List<Integer> selected = new ArrayList<>();
        List<String> targets = new ArrayList<>();
        for (int i = 0; i < 3; i++) {
            UUID id = modes.getModeId(i + 1);
            if (modes.getSelectedModes().contains(id)) {
                selected.add(i);
                for (Target target : modes.get(id).getTargets()) {
                    target.getTargets().forEach(t -> targets.add(label(game, t)));
                }
            }
        }
        assertEquals(requested, selected);
        result.add("cast", JSON.toJsonTree(Map.of("modes", selected, "targets", targets,
                "mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count(),
                "stack_size", game.getStack().size())));
    }

    private JsonObject board(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> hands = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        List<Integer> libraries = new ArrayList<>();
        for (TestPlayer seat : List.of(caster, opponent)) {
            mage.players.Player player = game.getPlayer(seat.getId());
            List<Permanent> permanents = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(seat.getId())).collect(Collectors.toList());
            battlefield.add(permanents.stream().map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(player.getGraveyard().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList()));
            hands.add(player.getHand().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList()));
            life.add(player.getLife());
            libraries.add(player.getLibrary().size());
        }
        return JSON.toJsonTree(Map.of("battlefield", battlefield, "graveyard", graveyard, "hands", hands,
                "life", life, "library_sizes", libraries, "stack_size", game.getStack().size())).getAsJsonObject();
    }

    @Test public void wail() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        var library = strings("library");
        Collections.reverse(library);
        for (String card : library) addCard(Zone.LIBRARY, caster, card);
        addCard(Zone.LIBRARY, opponent, "Swamp");
        addCard(Zone.HAND, caster, WAIL);
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.GRAVEYARD, caster, "Lightning Bolt");
        addCard(Zone.GRAVEYARD, caster, "Island", window.get("permanent_cards").getAsInt());
        addCard(Zone.GRAVEYARD, opponent, "Swamp");
        for (String card : strings("hand")) addCard(Zone.HAND, opponent, card);
        TestPlayer owner = window.has("owns_permanent") ? caster : opponent;
        if (window.has("permanent")) addCard(Zone.BATTLEFIELD, owner, window.get("permanent").getAsString());
        castSpell(1, MAIN, caster, WAIL);
        if (window.has("remove_permanent")) {
            addCard(Zone.HAND, opponent, "Lightning Bolt");
            addCard(Zone.BATTLEFIELD, opponent, "Mountain");
            castSpell(1, MAIN, opponent, "Lightning Bolt", window.get("permanent").getAsString(), WAIL);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(result.has("initial"));
        assertTrue(result.has("cast"));
        assertEquals(Zone.GRAVEYARD, currentGame.getState().getZone(wailId));
        assertTrue(currentGame.getStack().isEmpty());
        result.add("choices", JSON.toJsonTree(choices));
        result.add("revealed_keep", JSON.toJsonTree(revealed));
        result.add("final", board(currentGame));
        String filename = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.wail.output"), filename),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
