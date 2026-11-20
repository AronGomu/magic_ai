package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.abilities.costs.AlternativeCost;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.abilities.costs.Cost;
import mage.abilities.costs.mana.ManaCost;
import mage.cards.Card;
import mage.choices.Choice;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.ManaPool;
import mage.players.Player;
import mage.target.Target;
import mage.target.TargetSpell;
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
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static java.util.Arrays.asList;
import static java.util.Collections.singleton;
import static java.util.Collections.singletonList;
import static org.junit.Assert.*;

/** Scripted selections through the native spell, payment, and priority callbacks. */
@RunWith(Parameterized.class)
public class MagicAiNegationWindowsTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().serializeNulls().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String BOLT = "Lightning Bolt";
    private static final String NEGATION = "Force of Negation";
    private static final String VEIL = "Veil of Summer";
    private static final String PITCH = "Ponder";
    private static final String NORMAL_OPTION = "Cast with no alternative cost: ";
    private static final String PITCH_OPTION = "Cast with alternative cost: ";

    private final String name;
    private final String mode;
    private final boolean veil;
    private final JsonObject trace = new JsonObject();
    private final JsonObject choices = new JsonObject();
    private UUID boltId;
    private UUID pitchId;
    private int pitchZoneChange;
    private String selectedMode;
    private boolean checkedLockedMana;

    public MagicAiNegationWindowsTest(String name, String mode, boolean veil) {
        this.name = name;
        this.mode = mode;
        this.veil = veil;
    }

    @Parameterized.Parameters(name = "{0}")
    public static Collection<Object[]> windows() throws Exception {
        JsonElement specs = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.card11.input"))), StandardCharsets.UTF_8));
        List<Object[]> result = new ArrayList<>();
        for (JsonElement row : specs.getAsJsonArray()) {
            JsonObject spec = row.getAsJsonObject();
            result.add(new Object[]{spec.get("name").getAsString(), spec.get("payment").getAsString(),
                    spec.get("veil").getAsBoolean()});
        }
        return result;
    }

    private class Scripted extends TestPlayer {
        Scripted(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Scripted(Scripted other) {
            super(other);
        }

        @Override public TestPlayer copy() {
            return new Scripted(this);
        }

        @Override public boolean priority(Game game) {
            if (!trace.has("before_cast") && getId().equals(playerB.getId())
                    && stack(game).equals(singletonList(BOLT))) {
                assertEquals(playerA.getId(), game.getActivePlayerId());
                assertEquals(veil, cards(game.getPlayer(playerA.getId()), game, Zone.GRAVEYARD)
                        .stream().anyMatch(card -> VEIL.equals(card.getName())));
                assertEquals(1, game.getPlayer(playerA.getId()).getLibrary().size());
                boltId = stackSpell(game, BOLT).getId();
                Card ponder = cards(game.getPlayer(getId()), game, Zone.HAND).stream()
                        .filter(card -> PITCH.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
                pitchId = ponder.getId();
                pitchZoneChange = ponder.getZoneChangeCounter(game);
                trace.add("before_cast", checkpoint(game));
            }
            capture(game);
            boolean result = super.priority(game);
            capture(game);
            return result;
        }

        @Override public boolean choose(Outcome outcome, Choice choice, Game game) {
            if (!"You may choose an alternative cost".equals(choice.getMessage())) {
                return super.choose(outcome, choice, game);
            }
            assertEquals(playerB.getId(), getId());
            assertFalse(choices.has("modes"));
            Collection<String> options = choice.getKeyChoices().values();
            assertEquals(2, options.size());
            String normal = options.stream().filter(option -> option.startsWith(NORMAL_OPTION))
                    .findFirst().orElseThrow(AssertionError::new);
            assertTrue(options.stream().anyMatch(option -> option.startsWith(PITCH_OPTION)));
            choices.addProperty("printed_cost", normal.substring(NORMAL_OPTION.length()));
            choices.add("modes", JSON.toJsonTree(asList("mana", "pitch")));

            // The engine moved Negation to the stack before showing the cost menu.
            Spell spell = stackSpell(game, NEGATION);
            SpellAbility ability = spell.getSpellAbility();
            AlternativeCostSourceAbility alternative = spell.getCard().getAbilities(game).stream()
                    .filter(AlternativeCostSourceAbility.class::isInstance).map(AlternativeCostSourceAbility.class::cast)
                    .findFirst().orElseThrow(AssertionError::new);
            assertTrue(alternative.isAvailable(ability, game));
            assertTrue(alternative.canActivateAlternativeCostsNow(ability, game));
            Cost cost = ((AlternativeCost) alternative.getCosts().get(0)).getCost();
            Target pitchTarget = cost.getTargets().get(0);
            Set<UUID> candidates = pitchTarget.possibleTargets(getId(), ability, game);
            assertEquals(singleton(pitchId), candidates);
            choices.add("pitch_candidates", JSON.toJsonTree(candidates.stream()
                    .map(id -> game.getCard(id).getName()).sorted().collect(Collectors.toList())));

            boolean accepted = super.choose(outcome, choice, game);
            assertTrue(accepted);
            String selection = choice.getKeyChoices().get(choice.getChoiceKey());
            selectedMode = selection.startsWith(NORMAL_OPTION) ? "mana" : "pitch";
            assertEquals(mode, selectedMode);
            return true;
        }

        @Override public boolean addTargets(Ability source, Game game) {
            if (NEGATION.equals(game.getObject(source).getName())) {
                assertEquals(playerB.getId(), getId());
                assertFalse(choices.has("targets"));
                Target target = source.getTargets().get(0);
                assertTrue(target.getOriginalTarget() instanceof TargetSpell);
                Set<UUID> candidates = target.possibleTargets(getId(), source, game);
                assertEquals(singleton(boltId), candidates);
                choices.add("targets", JSON.toJsonTree(candidates.stream()
                        .map(id -> game.getStack().getSpell(id).getName()).sorted().collect(Collectors.toList())));
                GameEvent event = GameEvent.getEvent(GameEvent.EventType.COUNTER, boltId, source, playerA.getId());
                boolean protectedTarget = game.getContinuousEffects().preventedByRuleModification(event, null, game, true);
                assertEquals(veil, protectedTarget);
                choices.addProperty("protected", protectedTarget);
            }
            return super.addTargets(source, game);
        }

        @Override public boolean playMana(Ability ability, ManaCost unpaid, String prompt, Game game) {
            if (NEGATION.equals(game.getObject(ability).getName())) {
                assertEquals("mana", mode);
                if (!checkedLockedMana) {
                    assertEquals(choices.get("printed_cost").getAsString(), unpaid.getText());
                    checkedLockedMana = true;
                }
            }
            return super.playMana(ability, unpaid, prompt, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Scripted(name, range);
    }

    @Test
    public void run() throws Exception {
        assertTrue(asList("mana", "pitch").contains(mode));
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        addCard(Zone.HAND, playerA, BOLT);
        addCard(Zone.HAND, playerB, NEGATION);
        addCard(Zone.HAND, playerB, PITCH);
        addCard(Zone.HAND, playerB, "Mountain");
        addCard(Zone.HAND, playerA, "Brainstorm");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.HAND, playerA, VEIL);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");

        castSpell(1, MAIN, playerA, BOLT, playerB);
        if (veil) {
            castSpell(1, MAIN, playerA, VEIL, TestPlayer.NO_TARGET, BOLT);
        }
        castSpell(1, MAIN, playerB, NEGATION, BOLT, null, BOLT);
        setChoice(playerB, mode.equals("pitch") ? PITCH_OPTION : NORMAL_OPTION);
        if (mode.equals("pitch")) setChoice(playerB, PITCH);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(trace.has("after_negation"));
        assertTrue(trace.has("final"));
        assertEquals(mode.equals("mana"), checkedLockedMana);
        assertEquals(veil ? 17 : 20, currentGame.getPlayer(playerB.getId()).getLife());
        assertEquals(5, choices.size());
        trace.add("choices", choices);
        Files.write(Paths.get(System.getProperty("magicai.card11.output"), name + ".json"),
                JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getStep().getType() != MAIN || !trace.has("before_cast")) return;

        List<String> spells = stack(game);
        Player active = game.getPlayer(playerA.getId()), caster = game.getPlayer(playerB.getId());
        if (!trace.has("after_cast") && spells.equals(asList(BOLT, NEGATION))) {
            SpellAbility ability = stackSpell(game, NEGATION).getSpellAbility();
            assertEquals(boltId, ability.getFirstTarget());
            JsonObject payment = new JsonObject();
            payment.addProperty("mode", selectedMode);
            Mana spent = ability.getManaCostsToPay().getPayment();
            payment.add("mana_spent", JSON.toJsonTree(new int[]{spent.getWhite(), spent.getBlue(), spent.getBlack(),
                    spent.getRed(), spent.getGreen(), spent.getColorless()}));
            payment.addProperty("life_paid", trace.getAsJsonObject("before_cast").getAsJsonArray("life").get(1).getAsInt()
                    - caster.getLife());
            payment.addProperty("target", game.getStack().getSpell(ability.getFirstTarget()).getName());
            List<Card> exiled = cards(caster, game, Zone.EXILED);
            assertEquals(mode.equals("pitch") ? 1 : 0, exiled.size());
            if (mode.equals("pitch")) {
                Card paid = exiled.get(0);
                assertEquals(pitchId, paid.getId());
                assertEquals(caster.getId(), paid.getOwnerId());
                assertTrue(paid.getZoneChangeCounter(game) > pitchZoneChange);
                payment.addProperty("pitched_card", paid.getName());
            } else {
                assertTrue(caster.getHand().contains(pitchId));
                payment.addProperty("pitched_card", (String) null);
            }
            trace.add("payment", payment);
            trace.add("after_cast", checkpoint(game));
        }
        if (!trace.has("after_negation") && trace.has("after_cast")
                && names(caster, game, Zone.GRAVEYARD).contains(NEGATION)) {
            assertEquals(veil ? singletonList(BOLT) : Collections.emptyList(), spells);
            assertEquals(veil ? Collections.emptyList() : singletonList(BOLT), names(active, game, Zone.EXILED));
            if (veil) assertEquals(boltId, stackSpell(game, BOLT).getId());
            trace.add("after_negation", checkpoint(game));
        }
        if (!trace.has("final") && trace.has("after_negation") && spells.isEmpty()) {
            trace.add("final", checkpoint(game));
        }
    }

    private static List<String> stack(Game game) {
        List<String> spells = game.getStack().stream().map(StackObject::getName).collect(Collectors.toList());
        Collections.reverse(spells);
        return spells;
    }

    private static Spell stackSpell(Game game, String name) {
        return game.getStack().stream().filter(spell -> name.equals(spell.getName()))
                .map(Spell.class::cast).findFirst().orElseThrow(AssertionError::new);
    }

    private JsonObject checkpoint(Game game) {
        JsonArray life = new JsonArray();
        JsonArray mana = new JsonArray();
        JsonArray hand = new JsonArray();
        JsonArray graveyard = new JsonArray();
        JsonArray exile = new JsonArray();
        JsonArray battlefield = new JsonArray();
        JsonArray libraries = new JsonArray();
        for (UUID id : asList(playerA.getId(), playerB.getId())) {
            Player player = game.getPlayer(id);
            life.add(player.getLife());
            ManaPool pool = player.getManaPool();
            mana.add(JSON.toJsonTree(new int[]{pool.getWhite(), pool.getBlue(), pool.getBlack(),
                    pool.getRed(), pool.getGreen(), pool.getColorless()}));
            hand.add(JSON.toJsonTree(names(player, game, Zone.HAND)));
            graveyard.add(JSON.toJsonTree(names(player, game, Zone.GRAVEYARD)));
            exile.add(JSON.toJsonTree(names(player, game, Zone.EXILED)));
            battlefield.add(JSON.toJsonTree(game.getBattlefield().getAllActivePermanents(id).stream()
                    .map(card -> card.getName() + "|" + card.isTapped()).sorted().collect(Collectors.toList())));
            libraries.add(player.getLibrary().size());
        }
        JsonObject row = new JsonObject();
        row.add("stack", JSON.toJsonTree(stack(game)));
        row.add("life", life);
        row.add("mana", mana);
        row.add("hand", hand);
        row.add("graveyard", graveyard);
        row.add("exile", exile);
        row.add("battlefield", battlefield);
        row.add("library_sizes", libraries);
        return row;
    }

    private static List<String> names(Player player, Game game, Zone zone) {
        return cards(player, game, zone).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    private static List<Card> cards(Player player, Game game, Zone zone) {
        switch (zone) {
            case HAND: return new ArrayList<>(player.getHand().getCards(game));
            case GRAVEYARD: return new ArrayList<>(player.getGraveyard().getCards(game));
            case EXILED: return new ArrayList<>(game.getExile().getCardsOwned(game, player.getId()));
            default: throw new IllegalArgumentException(zone.toString());
        }
    }
}
