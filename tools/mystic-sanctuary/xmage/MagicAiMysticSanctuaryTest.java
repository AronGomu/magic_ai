package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.MageObject;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.StackAbility;
import mage.players.Player;
import mage.target.Target;
import mage.target.common.TargetCardInYourGraveyard;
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
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiMysticSanctuaryTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String PREFIX = "magicai.mystic-sanctuary.";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String LAND = "Mystic Sanctuary";
    private static final String FETCH = "Flooded Strand";
    private static final String CRYPT = "Tormod's Crypt";
    private static final List<String> ISLANDS = Arrays.asList("Island", "Snow-Covered Island", "Volcanic Island", "Island");

    private final JsonObject input;
    private final String role;
    private final String targetName;
    private final JsonObject trace = new JsonObject();
    private UUID owner;
    private boolean cryptOnStack;

    public MagicAiMysticSanctuaryTest(String name, JsonObject input, boolean mirrored) {
        this.input = input;
        role = mirrored ? "Two" : "One";
        targetName = input.has("target") ? input.get("target").getAsString() : null;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> cases = new ArrayList<>();
        String json = new String(Files.readAllBytes(Paths.get(System.getProperty(PREFIX + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(json)
                .getAsJsonArray().forEach(row -> {
                    JsonObject input = row.getAsJsonObject();
                    for (boolean seat : new boolean[]{false, true}) {
                        cases.add(new Object[]{input.get("name").getAsString(), input, seat});
                    }
                });
        return cases;
    }

    private boolean flag(String field) {
        return input.has(field) && input.get(field).getAsBoolean();
    }

    private static boolean isSanctuary(Ability ability, Game game) {
        MageObject source = ability.getSourceObject(game);
        return source != null && LAND.equals(source.getName());
    }

    private static List<String> names(Stream<Card> cards) {
        return cards.map(Card::getName).sorted().collect(Collectors.toList());
    }

    private void capture(Game game) {
        if (owner == null || game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        Permanent land = game.getBattlefield().getAllActivePermanents(owner).stream()
                .filter(card -> LAND.equals(card.getName())).findFirst().orElse(null);
        if (land == null) return;
        if (!trace.has("entry")) {
            assertEquals(owner, land.getControllerId());
            assertEquals(owner, land.getOwnerId());
            assertTrue(land.getCardType(game).contains(CardType.LAND));
            JsonObject entry = new JsonObject();
            entry.addProperty("tapped", land.isTapped());
            entry.addProperty("island", land.getSubtype(game).contains(SubType.ISLAND));
            entry.addProperty("controller", role);
            entry.addProperty("lands_played", game.getPlayer(owner).getLandsPlayed());
            trace.add("entry", entry);
        }
        StackAbility trigger = game.getStack().stream().filter(StackAbility.class::isInstance)
                .map(StackAbility.class::cast).filter(ability -> land.getId().equals(ability.getSourceId()))
                .findFirst().orElse(null);
        if (trigger != null && trace.get("announced_target").isJsonNull()) {
            assertEquals(owner, trigger.getControllerId());
            assertEquals(1, trigger.getTargets().get(0).getMinNumberOfTargets());
            trace.addProperty("announced_target", game.getCard(trigger.getFirstTarget()).getName());
        }
        if (trigger != null && game.getStack().stream().anyMatch(ability -> {
            Card source = game.getCard(ability.getSourceId());
            return source != null && CRYPT.equals(source.getName());
        })) {
            assertEquals(2, game.getStack().size());
            cryptOnStack = true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private final class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            capture(game);
            boolean passed = super.priority(game);
            capture(game);
            return passed;
        }

        @Override public int chooseReplacementEffect(Map<String, String> effects, Map<String, MageObject> objects, Game game) {
            if (effects.size() > 1) {
                assertFalse("An inapplicable entry replacement must not be offered",
                        Boolean.getBoolean("magicai.mystic-sanctuary.corrected"));
                assertTrue(flag("force_tap"));
                assertEquals(owner, getId());
                List<String> sources = objects.values().stream().map(MageObject::getName)
                        .sorted().collect(Collectors.toList());
                System.out.println("MagicAI replacement order " + input.get("name").getAsString()
                        + "-" + role + " " + JSON.toJson(sources));
            }
            return super.chooseReplacementEffect(effects, objects, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInYourGraveyard) || !isSanctuary(source, game)) {
                return super.chooseTarget(outcome, target, source, game);
            }
            assertEquals(owner, getId());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            List<Card> candidates = target.possibleTargets(owner, source, game).stream().map(game::getCard)
                    .collect(Collectors.toList());
            trace.add("target_candidates", JSON.toJsonTree(names(candidates.stream())));
            Card chosen = candidates.stream().filter(card -> card.getName().equals(targetName)).findFirst()
                    .orElseThrow(() -> new AssertionError("Missing legal target " + targetName));
            target.addTarget(chosen.getId(), source, game);
            return true;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (!isSanctuary(source, game)) return super.chooseUse(outcome, message, source, game);
            assertEquals(owner, getId());
            assertEquals(targetName, game.getCard(source.getFirstTarget()).getName());
            assertTrue(trace.get("put_card").isJsonNull());
            boolean put = input.get("put_card").getAsBoolean();
            trace.addProperty("put_card", put);
            return put;
        }
    }

    @Test
    public void sanctuary() throws Exception {
        TestPlayer a = role.equals("One") ? playerA : playerB;
        TestPlayer b = role.equals("One") ? playerB : playerA;
        owner = a.getId();
        boolean fetch = flag("fetch");
        activePlayer = fetch ? b : a;
        trace.add("target_candidates", JSON.toJsonTree(new ArrayList<>()));
        trace.add("announced_target", JsonNull.INSTANCE);
        trace.add("put_card", JsonNull.INSTANCE);
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Mountain");
        addCard(Zone.LIBRARY, b, "Forest");
        addCard(fetch ? Zone.LIBRARY : Zone.HAND, a, LAND);
        ISLANDS.subList(0, input.get("islands").getAsInt()).forEach(card -> addCard(Zone.BATTLEFIELD, a, card));
        addCard(Zone.BATTLEFIELD, b, "Island");
        addCard(Zone.BATTLEFIELD, a, "Wasteland");
        addCard(Zone.GRAVEYARD, a, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, b, "Lightning Bolt");
        if (!flag("no_spells")) {
            addCard(Zone.GRAVEYARD, a, "Brainstorm");
            addCard(Zone.GRAVEYARD, a, "Ponder");
        }
        if (flag("force_tap")) {
            addCard(Zone.BATTLEFIELD, b, "Root Maze");
            if (!Boolean.getBoolean("magicai.mystic-sanctuary.corrected")) setChoice(a, "Root Maze");
        }
        if (fetch) {
            addCard(Zone.BATTLEFIELD, a, FETCH);
            activateAbility(1, MAIN, a, "{T}, Pay 1 life");
            addTarget(a, LAND);
        } else {
            playLand(1, MAIN, a, LAND);
        }
        if (flag("exile")) {
            addCard(Zone.BATTLEFIELD, b, CRYPT);
            activateAbility(1, MAIN, b, "{T}, Sacrifice", a);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(trace.has("entry"));
        assertEquals(flag("exile"), cryptOnStack);
        assertEquals(targetName == null, trace.get("announced_target").isJsonNull());
        Game game = currentGame;
        Player ownerEnd = game.getPlayer(owner);
        Player opponentEnd = game.getPlayer(b.getId());
        JsonObject end = new JsonObject();
        end.addProperty("stack_size", game.getStack().size());
        end.addProperty("library_top", ownerEnd.getLibrary().getFromTop(game).getName());
        end.addProperty("controller_life", ownerEnd.getLife());
        end.add("controller_graveyard", JSON.toJsonTree(names(ownerEnd.getGraveyard().getCards(game).stream())));
        end.add("opponent_graveyard", JSON.toJsonTree(names(opponentEnd.getGraveyard().getCards(game).stream())));
        end.add("controller_exile", JSON.toJsonTree(names(game.getExile().getCardsOwned(game, owner).stream())));
        trace.add("final", end);
        Files.write(Paths.get(System.getProperty(PREFIX + "output"),
                input.get("name").getAsString() + "-" + role + ".json"), JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }
}
