package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;
import mage.abilities.Ability;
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

import static org.junit.Assert.*;

/** Authored decision scripts and projections around the pinned implementations. */
@RunWith(Parameterized.class)
public class MagicAiBounceAndFlowTest extends CardTestPlayerBase {
    private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final JsonObject input;
    private final JsonObject trace = new JsonObject();
    private UUID bouncedId;
    private UUID returnedId;
    private int generation;

    @Parameterized.Parameters(name = "{0}")
    public static List<Object[]> inputs() throws Exception {
        byte[] bytes = Files.readAllBytes(Paths.get(System.getProperty("magicai.zone.input")));
        JsonArray rows = new JsonParser().parse(new String(bytes, StandardCharsets.UTF_8)).getAsJsonArray();
        List<Object[]> cases = new ArrayList<>();
        for (JsonElement row : rows) {
            JsonObject value = row.getAsJsonObject();
            cases.add(new Object[]{value.get("id").getAsString(), value});
        }
        return cases;
    }

    public MagicAiBounceAndFlowTest(String id, JsonObject input) {
        this.input = input;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Observer(Observer other) {
            super(other);
        }

        @Override public TestPlayer copy() {
            return new Observer(this);
        }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }

        @Override public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                                              Ability source, Game game) {
            if (!game.isSimulation() && "Flow State".equals(source.getSourceObject(game).getName())) {
                assertEquals(playerA.getId(), getId());
                assertFalse(trace.has("keep"));
                List<String> candidates = names(cards, game);
                List<String> ordered = new ArrayList<>(library(this, game));
                ordered = new ArrayList<>(ordered.subList(0, Math.min(3, ordered.size())));
                List<String> sorted = new ArrayList<>(ordered);
                Collections.sort(sorted);
                assertEquals(sorted, candidates);
                JsonObject prompt = new JsonObject();
                prompt.addProperty("actor", seat(getId()));
                prompt.add("cards", GSON.toJsonTree(ordered));
                prompt.addProperty("count", target.getMaxNumberOfTargets());
                trace.add("keep", prompt);
                trace.addProperty("native_keep_minimum", target.getMinNumberOfTargets());
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private String seat(UUID id) {
        if (id.equals(playerA.getId())) return "One";
        assertEquals(playerB.getId(), id);
        return "Two";
    }

    private List<String> names(Cards cards, Game game) {
        return cards.getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    private List<String> library(mage.players.Player player, Game game) {
        return player.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }

    private JsonObject state(Game game) {
        JsonObject point = new JsonObject();
        JsonArray seats = new JsonArray();
        for (UUID id : new UUID[]{playerA.getId(), playerB.getId()}) {
            mage.players.Player player = game.getPlayer(id);
            JsonObject row = new JsonObject();
            row.add("hand", GSON.toJsonTree(names(player.getHand(), game)));
            row.add("graveyard", GSON.toJsonTree(names(player.getGraveyard(), game)));
            row.add("library", GSON.toJsonTree(library(player, game)));
            row.addProperty("life", player.getLife());
            row.add("battlefield", GSON.toJsonTree(game.getBattlefield().getAllActivePermanents(id).stream()
                    .map(p -> p.getName() + "|" + p.isTapped()).sorted().collect(Collectors.toList())));
            seats.add(row);
        }
        point.add("seats", seats);
        point.addProperty("stack_size", game.getStack().size());
        return point;
    }

    private void capture(Game game) {
        if (game.isSimulation() || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (input.has("keep") && !trace.has("after_flow") && game.getStack().isEmpty()
                && names(game.getPlayer(playerA.getId()).getGraveyard(), game).contains("Flow State")) {
            trace.add("after_flow", state(game));
        }
        if (input.has("class_reentry") && bouncedId != null && game.getStack().isEmpty()
                && !trace.has("after_bounce")
                && game.getPlayer(playerA.getId()).getHand().contains(bouncedId)) {
            trace.add("after_bounce", state(game));
            trace.addProperty("fresh_return", generation != game.getCard(bouncedId).getZoneChangeCounter(game));
        }
        if (game.getStack().size() != 1) return;
        if (!(game.getStack().peek() instanceof Spell)) return;
        Spell spell = (Spell) game.getStack().peek();
        if ("Flow State".equals(spell.getName()) && !trace.has("flow_on_stack")) {
            trace.add("flow_on_stack", state(game));
        }
        if (!"Boomerang Basics".equals(spell.getName()) || trace.has("bounce_on_stack")) return;

        Ability ability = spell.getSpellAbility();
        Target target = ability.getTargets().get(0);
        bouncedId = target.getFirstTarget();
        Permanent bounced = game.getPermanent(bouncedId);
        assertEquals(input.get("bounce").getAsString(), bounced.getName());
        Card mainCard = bounced.getMainCard();
        returnedId = mainCard.getId();
        generation = mainCard.getZoneChangeCounter(game);
        List<String> candidates = game.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> target.canTarget(playerA.getId(), p.getId(), ability, game))
                .map(Permanent::getName).sorted().collect(Collectors.toList());
        JsonObject announcement = new JsonObject();
        announcement.add("candidates", GSON.toJsonTree(candidates));
        announcement.addProperty("selected", bounced.getName());
        announcement.addProperty("controller", seat(bounced.getControllerId()));
        announcement.addProperty("owner", seat(bounced.getOwnerId()));
        trace.add("target", announcement);
        trace.add("bounce_on_stack", state(game));
        if (input.has("class_reentry")) {
            trace.addProperty("old_class_level", bounced.getClassLevel());
        }
    }

    @Test public void resolve() throws Exception {
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        skipInitShuffling();
        JsonArray objects = input.getAsJsonObject("setup").getAsJsonArray("objects");
        for (int i = objects.size() - 1; i >= 0; i--) {
            JsonObject object = objects.get(i).getAsJsonObject();
            TestPlayer owner = "One".equals(object.get("owner").getAsString()) ? playerA : playerB;
            Zone zone = Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT));
            String card = object.get("card").getAsString();
            if (input.has("bounce_owner") && zone == Zone.BATTLEFIELD
                    && input.get("bounce").getAsString().equals(card)
                    && input.get("bounce_owner").getAsString().equals(seat(owner.getId()))) {
                card += "@bounce";
            }
            addCard(zone, owner, card);
        }
        if (input.has("exchange")) {
            castSpell(1, MAIN, playerA, "Gilded Drake");
            addTarget(playerA, input.get("exchange").getAsString());
            waitStackResolved(1, MAIN);
        }
        if (input.has("keep")) {
            castSpell(1, MAIN, playerA, "Flow State");
            List<String> keep = new ArrayList<>();
            input.getAsJsonArray("keep").forEach(card -> keep.add(card.getAsString()));
            if (!keep.isEmpty()) addTarget(playerA, String.join("^", keep));
            JsonArray bottom = input.getAsJsonArray("bottom");
            for (int i = 0; i < bottom.size() - 1; i++) setChoice(playerA, bottom.get(i).getAsString());
            waitStackResolved(1, MAIN);
        }
        if (input.has("class_reentry")) {
            activateAbility(1, MAIN, playerA, "{3}{U}: Level 2");
            addTarget(playerA, "Ponder");
            waitStackResolved(1, MAIN);
        }
        if (input.has("bounce")) {
            castSpell(1, MAIN, playerA, "Boomerang Basics",
                    input.has("bounce_owner") ? "@bounce" : input.get("bounce").getAsString());
        }
        if (input.has("class_reentry")) {
            waitStackResolved(1, MAIN);
            castSpell(1, MAIN, playerA, input.get("class_reentry").getAsString());
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertFalse(currentGame.hasEnded());
        if (input.has("keep")) {
            assertTrue(trace.has("flow_on_stack"));
            if (!trace.has("after_flow")) {
                assertFalse(input.has("bounce"));
                trace.add("after_flow", state(currentGame));
            }
            assertEquals(input.getAsJsonArray("keep").size() > 0, trace.has("keep"));
        }
        if (input.has("bounce")) {
            assertTrue(trace.has("bounce_on_stack"));
            if (input.has("class_reentry")) {
                assertTrue(trace.has("after_bounce"));
                Permanent reentered = currentGame.getPermanent(bouncedId);
                assertNotNull(reentered);
                JsonObject point = new JsonObject();
                point.addProperty("level", reentered.getClassLevel());
                point.addProperty("otters", currentGame.getBattlefield()
                        .getAllActivePermanents(playerA.getId()).stream()
                        .filter(p -> p.isToken() && "Otter Token".equals(p.getName())).count());
                trace.add("class_reentered", point);
            } else {
                // A double-faced permanent targets its active face. The hand
                // holds the corresponding physical card under the main ID.
                Card returned = currentGame.getCard(returnedId);
                assertTrue(currentGame.getPlayer(returned.getOwnerId()).getHand().contains(returnedId));
                trace.addProperty("fresh_return", generation != returned.getZoneChangeCounter(currentGame));
            }
        }
        trace.add("final", state(currentGame));
        Files.write(Paths.get(System.getProperty("magicai.zone.output"), input.get("id").getAsString() + ".json"),
                (GSON.toJson(trace) + "\n").getBytes(StandardCharsets.UTF_8));
    }
}
