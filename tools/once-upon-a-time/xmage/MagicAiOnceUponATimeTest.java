package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.choices.Choice;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.Spell;
import mage.players.Player;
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
import java.util.Collections;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiOnceUponATimeTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Once Upon a Time";
    private static final String PRIOR = "Tormod's Crypt";
    private final JsonObject input;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private final List<String> looked = new ArrayList<>();
    private final List<String> candidates = new ArrayList<>();
    private final List<String> revealed = new ArrayList<>();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID spellId;
    private String selected;
    private boolean optionalChoice;
    private boolean picked;

    public MagicAiOnceUponATimeTest(String name, JsonObject input, boolean mirrored) {
        this.input = input;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        byte[] fixture = Files.readAllBytes(Paths.get(System.getProperty("magicai.once.input")));
        JsonParser.parseString(new String(fixture, StandardCharsets.UTF_8)).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {row.get("name").getAsString(), row, mirrored});
            }
        });
        return rows;
    }

    private static List<String> names(Iterable<Card> cards) {
        List<String> names = new ArrayList<>();
        for (Card card : cards) names.add(card.getName());
        return names;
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

        private boolean fromOnce(Ability source) {
            return source != null && spellId != null && spellId.equals(source.getSourceId());
        }

        @Override public boolean choose(Outcome outcome, Choice choice, Game game) {
            if (!"You may choose an alternative cost".equals(choice.getMessage())) {
                return super.choose(outcome, choice, game);
            }
            assertEquals(caster.getId(), getId());
            assertTrue(result.get("alternative_available").getAsBoolean());
            String prefix = input.get("paid").getAsBoolean()
                    ? "Cast with no alternative cost: {1}{G}"
                    : "Cast without paying its mana cost";
            List<String> matches = choice.getKeyChoices().entrySet().stream()
                    .filter(entry -> entry.getValue().startsWith(prefix)).map(entry -> entry.getKey())
                    .collect(Collectors.toList());
            assertEquals(choice.getKeyChoices().toString(), 1, matches.size());
            choice.setChoiceByKey(matches.get(0));
            return true;
        }

        @Override public void lookAtCards(Ability source, String name, Cards cards, Game game) {
            if (fromOnce(source)) {
                assertEquals(caster.getId(), getId());
                assertTrue(looked.isEmpty());
                Set<Card> top = getLibrary().getTopCards(game, 5);
                assertEquals(top.size(), cards.size());
                for (Card card : top) {
                    assertTrue(cards.contains(card.getId()));
                    looked.add(card.getName());
                    if (card.getCardType(game).contains(CardType.CREATURE)
                            || card.getCardType(game).contains(CardType.LAND)) {
                        candidates.add(card.getName());
                    }
                }
            }
            super.lookAtCards(source, name, cards, game);
            if (fromOnce(source)) assertTrue(game.getState().getLookedAt(opponent.getId()).isEmpty());
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (!fromOnce(source)) return super.chooseUse(outcome, message, source, game);
            assertEquals(caster.getId(), getId());
            assertFalse(candidates.isEmpty());
            assertFalse(optionalChoice);
            optionalChoice = true;
            return selected != null;
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards,
                TargetCard target, Ability source, Game game) {
            if (!fromOnce(source)) return super.chooseTarget(outcome, cards, target, source, game);
            assertEquals(caster.getId(), getId());
            assertTrue(optionalChoice);
            assertFalse(picked);
            assertEquals(1, target.getMaxNumberOfTargets());
            List<Card> options = getLibrary().getTopCards(game, 5).stream()
                    .filter(card -> cards.contains(card.getId())
                            && target.getFilter().match(card, getId(), source, game))
                    .collect(Collectors.toList());
            assertEquals(candidates, names(options));
            Card keep = options.stream().filter(card -> card.getName().equals(selected))
                    .findFirst().orElseThrow(AssertionError::new);
            target.add(keep.getId(), game);
            picked = true;
            return true;
        }

        @Override public boolean choose(Outcome outcome, Cards cards,
                TargetCard target, Ability source, Game game) {
            assertFalse("unexpected manual bottom ordering", fromOnce(source));
            return super.choose(outcome, cards, target, source, game);
        }

        @Override public void revealCards(Ability source, Cards cards, Game game) {
            if (fromOnce(source)) {
                assertEquals(caster.getId(), getId());
                assertTrue(picked);
                revealed.addAll(names(cards.getCards(game)));
            }
            super.revealCards(source, cards, game);
            if (fromOnce(source)) {
                assertEquals(revealed, game.getState().getRevealed().values().stream()
                        .flatMap(entry -> entry.getCards(game).stream()).map(Card::getName)
                        .collect(Collectors.toList()));
            }
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != PhaseStep.POSTCOMBAT_MAIN) return;
        if (!result.has("alternative_available")) {
            Player player = game.getPlayer(caster.getId());
            Card hand = player.getHand().getCards(game).stream()
                    .filter(card -> CARD.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
            spellId = hand.getId();
            Ability alternate = hand.getSpellAbility().copy();
            alternate.setControllerId(player.getId());
            AlternativeCostSourceAbility cost = hand.getAbilities(game).stream()
                    .filter(AlternativeCostSourceAbility.class::isInstance)
                    .map(AlternativeCostSourceAbility.class::cast).findFirst().orElseThrow(AssertionError::new);
            result.addProperty("alternative_available", cost.isAvailable(alternate, game)
                    && cost.canActivateAlternativeCostsNow(alternate, game));
        }
        if (result.has("cast") || !(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell spell = (Spell) game.getStack().getFirstOrNull();
        if (!CARD.equals(spell.getName())) return;
        assertEquals(caster.getId(), spell.getControllerId());
        assertEquals(spellId, spell.getSourceId());
        JsonObject cast = new JsonObject();
        cast.addProperty("mana_value", spell.getManaValue());
        cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
        cast.addProperty("targets", spell.getSpellAbility().getTargets().size());
        result.add("cast", cast);
    }

    @Test public void onceUponATime() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        JsonArray library = input.getAsJsonArray("library");
        for (int i = library.size() - 1; i >= 0; i--) addCard(Zone.LIBRARY, caster, library.get(i).getAsString());
        addCard(Zone.LIBRARY, opponent, "Forest");
        addCard(Zone.HAND, caster, CARD);
        if (input.get("paid").getAsBoolean()) addCard(Zone.BATTLEFIELD, caster, "Forest", 2);
        if (input.get("prior_cast").getAsBoolean()) {
            addCard(Zone.HAND, caster, PRIOR);
            castSpell(1, PhaseStep.PRECOMBAT_MAIN, caster, PRIOR);
        }
        selected = input.get("keep").isJsonNull() ? null : library.get(input.get("keep").getAsInt()).getAsString();
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, caster, CARD);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTrue(result.has("cast"));
        assertEquals(!candidates.isEmpty(), optionalChoice);
        assertEquals(selected != null, picked);
        List<String> expectedReveal = selected == null ? Collections.emptyList() : Collections.singletonList(selected);
        assertEquals(expectedReveal, revealed);
        assertTrue(currentGame.getState().getLookedAt(opponent.getId()).isEmpty());
        assertEquals(Collections.singletonList("Forest"),
                names(currentGame.getPlayer(opponent.getId()).getLibrary().getCards(currentGame)));
        assertTappedCount("Forest", true, input.get("paid").getAsBoolean() ? 2 : 0);
        JsonObject look = new JsonObject();
        look.add("cards", JSON.toJsonTree(looked));
        look.add("candidates", JSON.toJsonTree(candidates));
        result.add("look", look);

        Player player = currentGame.getPlayer(caster.getId());
        List<String> remaining = names(player.getLibrary().getCards(currentGame));
        int untouched = Math.max(0, library.size() - 5);
        JsonObject finalState = new JsonObject();
        finalState.add("hand", JSON.toJsonTree(names(player.getHand().getCards(currentGame))));
        finalState.add("revealed", JSON.toJsonTree(revealed));
        finalState.add("graveyard", JSON.toJsonTree(names(player.getGraveyard().getCards(currentGame))));
        finalState.add("unchanged_top", JSON.toJsonTree(remaining.subList(0, untouched)));
        finalState.add("bottom_order", JSON.toJsonTree(remaining.subList(untouched, remaining.size())));
        finalState.addProperty("stack_size", currentGame.getStack().size());
        result.add("final", finalState);
        String name = input.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.once.output"), name),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }
}
