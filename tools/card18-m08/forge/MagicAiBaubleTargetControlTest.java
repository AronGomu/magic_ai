package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.event.GameEventCardTapped;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

/** Submits printed spells and the selected activation in the native priority loop. */
public class MagicAiBaubleTargetControlTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String BAUBLE = "Mishra's Bauble";
    private static final String INVOKE = "Invoke the Winds";
    private static final String ARMY = "Zombie Army Token";

    private Game game;
    private Player caster;
    private Player owner;
    private Card stolen;
    private Card spare;
    private Card control;
    private Card response;
    private boolean controlCast;
    private boolean activated;
    private boolean responded;
    private JsonObject points;
    private JsonArray looks;
    private JsonArray initialTargets;
    private JsonArray responseTargets;
    private final List<String> tapActors = new ArrayList<>();

    private String seat(Player player) {
        return game.getRegisteredPlayers().get(0) == player ? "One" : "Two";
    }

    private JsonObject bauble(Card original) {
        Card card = game.getCardState(original);
        JsonObject row = new JsonObject();
        row.addProperty("owner", seat(card.getOwner()));
        row.addProperty("zone", card.getZone().getZoneType().name());
        if (card.getZone().getZoneType() == ZoneType.Battlefield) {
            row.addProperty("controller", seat(card.getController()));
            row.addProperty("tapped", card.isTapped());
            assertEquals(card.getGameTimestamp(), original.getGameTimestamp());
        }
        return row;
    }

    private JsonObject stackEntry(SpellAbility ability) {
        JsonObject row = new JsonObject();
        row.addProperty("controller", seat(ability.getActivatingPlayer()));
        Card card = ability.getHostCard();
        switch (card.getName()) {
            case BAUBLE -> {
                assertEquals(card.getId(), stolen.getId());
                assertEquals(card.getGameTimestamp(), stolen.getGameTimestamp());
                row.addProperty("source", "stolen");
                if (ability.isTrigger()) {
                    assertEquals(ability.getApi(), ApiType.Draw);
                    assertFalse(ability.usesTargeting());
                    row.addProperty("kind", "draw");
                } else {
                    assertEquals(ability.getApi(), ApiType.PeekAndReveal);
                    row.addProperty("kind", "look");
                    row.addProperty("target", seat(ability.getTargets().getFirstTargetedPlayer()));
                }
            }
            case INVOKE -> {
                assertEquals(ability.getTargets().getFirstTargetedCard().getId(), stolen.getId());
                row.addProperty("kind", "control");
                row.addProperty("target", "stolen");
            }
            default -> {
                assertEquals(card.getName(), response.getName());
                row.addProperty("kind", "response");
                row.addProperty("card", card.getName());
            }
        }
        return row;
    }

    private void capture(String key) {
        if (points.has(key)) return;
        var phase = game.getPhaseHandler();
        JsonObject point = new JsonObject();
        point.addProperty("turn", phase.getTurn());
        point.addProperty("active", seat(phase.getPlayerTurn()));
        point.addProperty("step", phase.is(PhaseType.UPKEEP) ? "Upkeep" : "PrecombatMain");
        JsonObject baubles = new JsonObject();
        baubles.add("stolen", bauble(stolen));
        baubles.add("spare", bauble(spare));
        point.add("baubles", baubles);

        JsonObject players = new JsonObject();
        for (Player player : game.getRegisteredPlayers()) {
            JsonObject board = new JsonObject();
            board.addProperty("life", player.getLife());
            board.add("library", JSON.toJsonTree(player.getCardsIn(ZoneType.Library).stream()
                    .map(Card::getName).toList()));
            for (ZoneType zone : List.of(ZoneType.Hand, ZoneType.Graveyard)) {
                board.add(zone.name().toLowerCase(java.util.Locale.ROOT), JSON.toJsonTree(
                        player.getCardsIn(zone).stream().map(Card::getName).sorted().toList()));
            }
            board.add("battlefield", JSON.toJsonTree(player.getCardsIn(ZoneType.Battlefield).stream()
                    .map(c -> c.getName() + "|" + c.isTapped()).sorted().toList()));
            players.add(seat(player), board);
        }
        point.add("players", players);
        JsonArray stack = new JsonArray();
        game.getStack().reverseIterator().forEachRemaining(item -> stack.add(stackEntry(item.getSpellAbility())));
        point.add("stack", stack);
        points.add(key, point);
    }

    private SpellAbility baubleAbility(Card card) {
        return card.getSpellAbilities().stream().filter(a -> a.getApi() == ApiType.PeekAndReveal)
                .findFirst().orElseThrow();
    }

    private JsonArray targets(Card card) {
        SpellAbility ability = baubleAbility(card);
        ability.setActivatingPlayer(caster);
        return JSON.toJsonTree(game.getRegisteredPlayers().stream()
                .filter(ability::canTarget).map(this::seat).toList()).getAsJsonArray();
    }

    private final class Controller extends PlayerControllerAi {
        private final Player actor;

        Controller(Player actor) {
            super(actor.getGame(), actor, actor.getLobbyPlayer());
            this.actor = actor;
        }

        @Override
        public List<SpellAbility> chooseSpellAbilityToPlay() {
            var phase = game.getPhaseHandler();
            var stack = game.getStack();
            if (phase.getTurn() == 2) {
                assertTrue(phase.is(PhaseType.UPKEEP));
                assertSame(phase.getPlayerTurn(), owner);
                capture("upkeep");
                if (stack.isEmpty()) capture("upkeep_finished");
                return null;
            }
            if (!phase.is(PhaseType.MAIN1)) return null;
            if (!controlCast && actor == caster) {
                controlCast = true;
                return List.of(control.getFirstSpellAbility());
            }
            if (!activated) {
                if (!stack.isEmpty()) capture("control_cast");
                else if (actor == caster) {
                    capture("control_resolved");
                    Card source = game.getCardState(stolen);
                    assertSame(source.getController(), caster);
                    assertSame(source.getOwner(), owner);
                    initialTargets = targets(source);
                    activated = true;
                    return List.of(baubleAbility(source));
                }
                return null;
            }
            if (stack.isEmpty()) {
                capture("look_finished");
            } else if (!responded) {
                capture("activated");
                if (actor == owner && response != null) {
                    responded = true;
                    return List.of(response.getFirstSpellAbility());
                }
            } else if (stack.size() == 2) {
                capture("response_cast");
            } else if (!points.has("response_resolved")) {
                capture("response_resolved");
                responseTargets = targets(game.getCardState(spare));
                if (response.getName().equals("Lazotep Plating")) {
                    Card army = owner.getCardsIn(ZoneType.Battlefield).stream()
                            .filter(c -> c.getName().equals(ARMY)).findFirst().orElseThrow();
                    assertEquals(army.getNetPower(), 1);
                    assertEquals(army.getNetToughness(), 1);
                    assertTrue(army.hasKeyword(forge.game.keyword.Keyword.HEXPROOF));
                }
            }
            return null;
        }

        @Override
        public boolean playChosenSpellAbility(SpellAbility ability) {
            ability.setActivatingPlayer(actor);
            boolean played = ComputerUtil.handlePlayingSpellAbility(actor, ability, playing -> {
                if (!playing.usesTargeting()) return;
                playing.resetTargets();
                var chosen = playing.getHostCard().getName().equals(INVOKE) ? game.getCardState(stolen) : owner;
                assertTrue(playing.canTarget(chosen));
                playing.getTargets().add(chosen);
            });
            assertTrue(played, ability.toString());
            return played;
        }

        @Override
        public void reveal(CardCollectionView cards, ZoneType zone, Player libraryOwner, String prefix, boolean suffix) {
            assertSame(actor, caster);
            assertSame(libraryOwner, owner);
            assertEquals(zone, ZoneType.Library);
            assertEquals(cards.size(), 1);
            JsonObject look = new JsonObject();
            look.addProperty("actor", seat(actor));
            look.addProperty("player", seat(libraryOwner));
            look.add("cards", JSON.toJsonTree(cards.stream().map(Card::getName).toList()));
            looks.add(look);
        }
    }

    @Subscribe
    public void baubleTapped(GameEventCardTapped event) {
        if (event.tapped() && event.card().getId() == stolen.getId()) {
            tapActors.add(seat(game.getCardState(stolen).getController()));
        }
    }

    @DataProvider
    public Object[][] cases() {
        return new Object[][] {
            {0, "unprotected"}, {0, "hexproof"}, {0, "veil"},
            {1, "unprotected"}, {1, "hexproof"}, {1, "veil"}
        };
    }

    @Test(dataProvider = "cases")
    public void changingControllerAndTarget(int casterIndex, String scenario) throws Exception {
        JsonObject fixture = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.bauble.input")))).getAsJsonObject();
        JsonObject setup = fixture.getAsJsonObject("setup");
        assertEquals(setup.get("active").getAsString(), "One");
        game = initAndCreateGame();
        caster = game.getRegisteredPlayers().get(casterIndex);
        owner = game.getRegisteredPlayers().get(1 - casterIndex);
        for (Player player : game.getRegisteredPlayers()) {
            player.setLife(setup.getAsJsonArray("life").get(player == caster ? 0 : 1).getAsInt(), null);
            player.dangerouslySetController(new Controller(player));
        }
        JsonArray objects = setup.getAsJsonArray("objects").deepCopy();
        objects.addAll(fixture.getAsJsonObject("responses").getAsJsonArray(scenario));
        response = null;
        for (var object : objects) {
            JsonObject row = object.getAsJsonObject();
            Player player = row.get("owner").getAsString().equals("One") ? caster : owner;
            String name = row.get("card").getAsString();
            ZoneType zone = ZoneType.valueOf(row.get("zone").getAsString());
            Card card = addCardToZone(name, player, zone);
            if (name.equals(BAUBLE)) {
                if (player == owner) stolen = card;
                else spare = card;
            } else if (name.equals(INVOKE)) control = card;
            else if (zone == ZoneType.Hand) response = card;
        }
        points = new JsonObject();
        looks = new JsonArray();
        initialTargets = responseTargets = null;
        controlCast = activated = responded = false;
        tapActors.clear();
        game.subscribeToEvents(this);
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN1, caster);
        capture("initial");
        for (int i = 0; i < 60 && !points.has("upkeep_finished"); i++) phase.mainLoopStep();
        assertTrue(points.has("upkeep_finished"));
        assertEquals(tapActors, List.of(seat(caster)));

        JsonObject trace = new JsonObject();
        trace.addProperty("caster", seat(caster));
        trace.addProperty("scenario", scenario);
        trace.add("points", points);
        trace.add("activation_targets", initialTargets);
        if (responseTargets != null) trace.add("response_targets", responseTargets);
        trace.add("private_looks", looks);
        trace.add("tap_actors", JSON.toJsonTree(tapActors));
        Files.writeString(Path.of(System.getProperty("magicai.bauble.output"),
                scenario + "-" + seat(caster) + ".json"), trace + "\n");
    }
}
