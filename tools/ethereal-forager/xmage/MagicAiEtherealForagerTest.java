package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.FlyingAbility;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.target.TargetCard;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public final class MagicAiEtherealForagerTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String FORAGER = "Ethereal Forager";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final PhaseStep ATTACK = PhaseStep.DECLARE_ATTACKERS;
    private final JsonObject row;
    private final boolean mirrored;
    private final JsonObject trace = new JsonObject();
    private final HashMap<String, UUID> graveyardIds = new HashMap<>();
    private TestPlayer actor;
    private TestPlayer other;
    private UUID forager;

    public MagicAiEtherealForagerTest(String name, JsonObject row, boolean mirrored) {
        this.row = row;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<Object[]>();
        Path path = Paths.get(System.getProperty("magicai.forager.input"));
        JsonParser.parseString(new String(Files.readAllBytes(path), StandardCharsets.UTF_8)).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {row.get("name").getAsString(), row, mirrored});
            }
        });
        return rows;
    }

    private JsonObject zones(Game game) {
        List<List<String>> graveyard = new ArrayList<List<String>>();
        List<List<String>> exile = new ArrayList<List<String>>();
        for (TestPlayer player : Arrays.asList(actor, other)) {
            graveyard.add(game.getPlayer(player.getId()).getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream()
                    .filter(card -> card.getOwnerId().equals(player.getId())).map(Card::getName)
                    .sorted().collect(Collectors.toList()));
        }
        JsonObject state = new JsonObject();
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("exile", JSON.toJsonTree(exile));
        return state;
    }

    private void capture(Game game) {
        if (game.getTurnNum() == 1 && game.getTurnStepType() == MAIN) {
            if (forager == null) {
                Player player = game.getPlayer(actor.getId());
                forager = player.getHand().getCards(game).stream()
                        .filter(card -> card.getName().equals(FORAGER)).findFirst().orElseThrow(AssertionError::new).getId();
                player.getGraveyard().getCards(game).forEach(card -> graveyardIds.put(card.getName(), card.getId()));
            }
            if (!trace.has("cast")) {
                for (StackObject item : game.getStack()) {
                    if (!(item instanceof Spell) || !item.getSourceId().equals(forager)) continue;
                    JsonObject cast = new JsonObject();
                    cast.add("zones", zones(game));
                    cast.addProperty("mana_spent", game.getBattlefield().getAllActivePermanents(actor.getId())
                            .stream().filter(card -> card.getName().equals("Island") && card.isTapped()).count());
                    cast.addProperty("mana_value", ((Spell) item).getManaValue());
                    trace.add("cast", cast);
                }
            }
            Permanent creature = game.getPermanent(forager);
            if (creature != null && !trace.has("entry")) {
                JsonObject entry = new JsonObject();
                entry.addProperty("flying", creature.hasAbility(FlyingAbility.getInstance(), game));
                entry.add("size", JSON.toJsonTree(Arrays.asList(creature.getPower().getValue(),
                        creature.getToughness().getValue())));
                trace.add("entry", entry);
            }
        }
        if (game.getTurnNum() == 3 && game.getTurnStepType() == ATTACK && !trace.has("attack_triggers")) {
            List<StackObject> triggers = game.getStack().stream().filter(item -> item instanceof StackAbility
                    && item.getSourceId().equals(forager)).collect(Collectors.toList());
            if (!triggers.isEmpty()) {
                assertTrue(triggers.stream().allMatch(item -> item.getStackAbility().getTargets().isEmpty()));
                trace.addProperty("attack_triggers", triggers.size());
            }
        }
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            return super.priority(game);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (game.getTurnStepType() == ATTACK && source.getSourceId().equals(forager)) {
                assertEquals(actor.getId(), getId());
                return true;
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override public boolean choose(Outcome outcome, Cards cards, TargetCard choice, Ability source, Game game) {
            if (game.getTurnStepType() != ATTACK || !source.getSourceId().equals(forager)) {
                return super.choose(outcome, cards, choice, source, game);
            }
            assertEquals(actor.getId(), getId());
            assertEquals(0, choice.getMinNumberOfTargets());
            assertEquals(1, choice.getMaxNumberOfTargets());
            List<Card> legal = cards.getCards(game).stream()
                    .filter(card -> choice.canTarget(getId(), card.getId(), source, cards, game))
                    .collect(Collectors.toList());
            trace.add("offered", JSON.toJsonTree(legal.stream().map(Card::getName).sorted().collect(Collectors.toList())));
            if (!row.has("return")) return false;
            UUID wanted = graveyardIds.get(row.get("return").getAsString());
            Card selected = legal.stream().filter(card -> card.getId().equals(wanted))
                    .findFirst().orElse(null);
            if (selected == null) return false;
            choice.add(selected.getId(), game);
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test public void forager() throws Exception {
        actor = mirrored ? playerB : playerA;
        other = mirrored ? playerA : playerB;
        activePlayer = actor;
        skipInitShuffling();
        removeAllCardsFromLibrary(actor);
        removeAllCardsFromLibrary(other);
        addCard(Zone.LIBRARY, actor, "Swamp", 8);
        addCard(Zone.LIBRARY, other, "Swamp", 8);
        addCard(Zone.HAND, actor, FORAGER);
        addCard(Zone.HAND, other, "Grizzly Bears");
        addCard(Zone.EXILED, actor, "Ponder");
        addCard(Zone.EXILED, other, "Brainstorm");
        addCard(Zone.GRAVEYARD, other, "Ponder");
        row.getAsJsonArray("graveyard").forEach(card -> addCard(Zone.GRAVEYARD, actor, card.getAsString()));
        if (row.has("torpor_orb")) addCard(Zone.BATTLEFIELD, other, "Torpor Orb");
        List<String> delved = new ArrayList<String>();
        row.getAsJsonArray("delve").forEach(card -> delved.add(card.getAsString()));
        int islands = 6 - delved.size();
        addCard(Zone.BATTLEFIELD, actor, "Island", islands);
        disableManaAutoPayment(actor);
        activateManaAbility(1, MAIN, actor, "{T}: Add {U}", islands);
        castSpell(1, MAIN, actor, FORAGER);
        setChoice(actor, "Blue", islands);
        if (!delved.isEmpty()) {
            setChoice(actor, "Exile up to");
            delved.forEach(card -> setChoice(actor, card));
        }
        attack(3, actor, FORAGER);
        if (row.has("remove_source")) {
            addCard(Zone.HAND, other, "Lightning Bolt");
            addCard(Zone.BATTLEFIELD, other, "Mountain");
            castSpell(3, ATTACK, other, "Lightning Bolt", FORAGER);
        }
        trace.add("offered", JSON.toJsonTree(Collections.emptyList()));
        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_COMBAT);
        execute();

        Game game = currentGame;
        assertTrue(trace.has("cast"));
        assertTrue(trace.has("entry"));
        assertTrue(trace.has("attack_triggers"));
        assertTrue(game.getStack().isEmpty());
        JsonObject end = new JsonObject();
        end.add("zones", zones(game));
        end.addProperty("forager_zone", game.getState().getZone(forager) == Zone.BATTLEFIELD
                ? "Battlefield" : game.getState().getZone(forager) == Zone.GRAVEYARD ? "Graveyard"
                : game.getState().getZone(forager).name());
        end.add("returned", JSON.toJsonTree(game.getPlayer(actor.getId()).getHand().getCards(game).stream()
                .map(Card::getName).filter(delved::contains).sorted().collect(Collectors.toList())));
        trace.add("final", end);
        Files.write(Paths.get(System.getProperty("magicai.forager.output"),
                row.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }
}
