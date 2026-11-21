package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.Mana;
import mage.abilities.Ability;
import mage.abilities.mana.ManaAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.players.Player;
import mage.target.Target;
import mage.target.common.TargetSpellOrPermanent;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.file.Files;
import java.nio.charset.StandardCharsets;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiSinkIntoStuporTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String FRONT = "Sink into Stupor";
    private static final String BACK = "Soporific Springs";
    private static final String BEARS = "Grizzly Bears";
    private static final String BOLT = "Lightning Bolt";
    private static final String TWINCAST = "Twincast";
    private static final String WINDS = "Invoke the Winds";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject input;
    private final String name;
    private final boolean mirrored;
    private UUID actor;
    private UUID opponent;
    private UUID aimedAt;
    private UUID physical;
    private int zoneChangeCounter;
    private JsonObject announced;
    private JsonObject resolved;
    private JsonElement choice = JsonNull.INSTANCE;
    private JsonObject entered;

    public MagicAiSinkIntoStuporTest(String name, JsonObject input, boolean mirrored) {
        this.name = name;
        this.input = input;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        JsonArray windows = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.stupor.input"))), StandardCharsets.UTF_8)).getAsJsonArray();
        List<Object[]> cases = new ArrayList<>();
        for (JsonElement element : windows) {
            JsonObject row = element.getAsJsonObject();
            String name = row.get("name").getAsString();
            cases.add(new Object[]{name, row, false});
            cases.add(new Object[]{name, row, true});
        }
        return cases;
    }

    @Test
    public void stupor() throws Exception {
        TestPlayer a = mirrored ? playerB : playerA;
        TestPlayer b = mirrored ? playerA : playerB;
        actor = a.getId();
        opponent = b.getId();
        activePlayer = name.equals("return-owned") ? b : a;
        skipInitShuffling();
        prepare(a, input.getAsJsonArray("actor"));
        prepare(b, input.getAsJsonArray("opponent"));
        if (input.has("life")) {
            setLife(a, input.get("life").getAsInt());
        }

        switch (name) {
            case "return-spell":
                castSpell(1, MAIN, b, FRONT, TestPlayer.NO_TARGET);
                castSpell(1, MAIN, a, FRONT, TestPlayer.NO_TARGET, FRONT);
                break;
            case "return-copy":
                castSpell(1, MAIN, b, BOLT, a);
                castSpell(1, MAIN, b, TWINCAST, BOLT, BOLT);
                castSpell(1, MAIN, a, FRONT, TestPlayer.NO_TARGET, BOLT, StackClause.WHILE_COPY_ON_STACK);
                break;
            case "return-owned":
                castSpell(1, MAIN, b, WINDS, BEARS);
                castSpell(1, MAIN, a, FRONT, TestPlayer.NO_TARGET, WINDS, StackClause.WHILE_NOT_ON_STACK);
                break;
            case "target-departs":
                castSpell(1, MAIN, a, FRONT, TestPlayer.NO_TARGET);
                castSpell(1, MAIN, b, BOLT, BEARS, FRONT);
                break;
            default:
                assertTrue(name.startsWith("land-"));
                checkPlayableAbility("MDFC back is a legal land play", 1, MAIN, a, "Play " + BACK, true);
                playLand(1, MAIN, a, BACK);
                checkPlayableAbility("Only one land per turn", 1, MAIN, a, "Play Island", false);
                break;
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        JsonObject result = new JsonObject();
        if (name.startsWith("land-")) {
            assertNotNull(entered);
            assertTrue(gamePlayer(currentGame, actor).getHand().getCards(currentGame).stream()
                    .noneMatch(c -> c.getName().equals(FRONT)));
            result.add("choice", choice);
            result.add("entered", entered);
        } else {
            assertNotNull(announced);
            assertNotNull(resolved);
            assertTrue(currentGame.getStack().isEmpty());
            result.add("announced", announced);
            result.add("resolved", resolved);
            result.add("settled", snapshot(currentGame));
        }
        Files.write(Paths.get(System.getProperty("magicai.stupor.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), result.toString().getBytes(StandardCharsets.UTF_8));
    }

    private void prepare(TestPlayer player, JsonArray objects) {
        removeAllCardsFromLibrary(player);
        for (JsonElement element : objects) {
            JsonObject row = element.getAsJsonObject();
            int count = row.has("count") ? row.get("count").getAsInt() : 1;
            Zone zone = Zone.valueOf(row.get("zone").getAsString().toUpperCase(Locale.ROOT));
            addCard(zone, player, row.get("card").getAsString(), count);
        }
    }

    private String targetName() {
        if (name.equals("return-spell")) return FRONT;
        if (name.equals("return-copy")) return BOLT;
        return BEARS;
    }

    private static Player gamePlayer(Game game, UUID id) {
        Player player = game.getPlayer(id);
        assertNotNull(player);
        return player;
    }

    private JsonObject snapshot(Game game) {
        JsonObject row = new JsonObject();
        Player a = gamePlayer(game, actor);
        Player b = gamePlayer(game, opponent);
        JsonArray life = new JsonArray();
        life.add(a.getLife());
        life.add(b.getLife());
        row.add("life", life);
        row.addProperty("stack_size", game.getStack().size());
        for (Player player : new Player[]{a, b}) {
            String prefix = player == a ? "actor_" : "opponent_";
            row.add(prefix + "hand", JSON.toJsonTree(player.getHand().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList())));
            row.add(prefix + "graveyard", JSON.toJsonTree(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList())));
        }
        row.addProperty("target_on_battlefield", game.getBattlefield().getAllActivePermanents().stream()
                .anyMatch(card -> card.getName().equals(targetName())));
        return row;
    }

    private void capture(Game game) {
        if (actor == null) return;
        if (name.startsWith("land-")) {
            captureLand(game);
            return;
        }
        Spell spell = game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(s -> FRONT.equals(s.getName()) && actor.equals(s.getControllerId()))
                .findFirst().orElse(null);
        if (announced == null && spell != null) {
            assertTrue(spell.getCard().getCardType(game).contains(CardType.INSTANT));
            assertTrue(spell.getCard().getColor(game).isBlue());
            assertEquals(aimedAt, spell.getSpellAbility().getFirstTarget());
            Spell targetSpell = game.getStack().getSpell(aimedAt);
            Permanent permanent = game.getPermanent(aimedAt);
            assertTrue(targetSpell != null || permanent != null);
            assertEquals(opponent, targetSpell != null ? targetSpell.getControllerId() : permanent.getControllerId());
            boolean copy = targetSpell != null && targetSpell.isCopy();
            assertEquals(name.equals("return-copy"), copy);
            if (copy) {
                mage.game.stack.StackObject original = game.getStack().stream().filter(s -> BOLT.equals(s.getName()) && !s.isCopy())
                        .findFirst().orElseThrow(AssertionError::new);
                assertNotEquals(original.getId(), aimedAt);
            }
            Card card = targetSpell != null ? targetSpell.getCard().getMainCard() : permanent;
            physical = card.getId();
            zoneChangeCounter = game.getState().getZoneChangeCounter(physical);
            announced = new JsonObject();
            announced.addProperty("target", targetSpell != null ? targetSpell.getName() : permanent.getName());
            announced.addProperty("target_copy", copy);
            announced.addProperty("stack_size", game.getStack().size());
            announced.addProperty("mana_value", spell.getManaValue());
            announced.addProperty("tapped_islands", game.getBattlefield().getAllActivePermanents(actor).stream()
                    .filter(cardOnField -> cardOnField.getName().equals("Island") && cardOnField.isTapped()).count());
        } else if (announced != null && spell == null && resolved == null) {
            assertNull(game.getStack().getSpell(aimedAt));
            assertNull(game.getPermanent(aimedAt));
            if (name.equals("return-owned") || name.equals("return-spell")) {
                UUID owner = name.equals("return-owned") ? actor : opponent;
                Card returned = gamePlayer(game, owner).getHand().getCards(game).stream()
                        .filter(c -> c.getName().equals(targetName())).findFirst().orElseThrow(AssertionError::new);
                assertEquals(owner, returned.getOwnerId());
                assertEquals(physical, returned.getId());
                assertNotEquals(zoneChangeCounter, game.getState().getZoneChangeCounter(physical));
            }
            if (name.equals("return-copy")) {
                assertEquals(1, game.getStack().size());
                assertFalse(game.getStack().peek().isCopy());
                assertEquals(BOLT, game.getStack().peek().getName());
                assertTrue(gamePlayer(game, opponent).getHand().isEmpty());
            }
            resolved = snapshot(game);
        }
    }

    private void captureLand(Game game) {
        if (entered != null) return;
        Player a = gamePlayer(game, actor);
        Permanent land = game.getBattlefield().getAllActivePermanents(actor).stream()
                .filter(p -> BACK.equals(p.getName())).findFirst().orElse(null);
        if (land == null || a.getLandsPlayed() != 1) return;
        assertTrue(land.getCardType(game).contains(CardType.LAND));
        assertTrue(land.getColor(game).isColorless());
        assertEquals(0, land.getManaValue());
        assertTrue(game.getStack().isEmpty());
        entered = new JsonObject();
        entered.addProperty("name", land.getName());
        entered.addProperty("mana_value", land.getManaValue());
        entered.addProperty("life", a.getLife());
        entered.addProperty("tapped", land.isTapped());
        entered.addProperty("land_plays", a.getLandsPlayed());
        entered.addProperty("stack_size", game.getStack().size());
        if (land.isTapped()) {
            entered.add("mana", JsonNull.INSTANCE);
        } else {
            ManaAbility mana = land.getAbilities().stream().filter(ManaAbility.class::isInstance)
                    .map(ManaAbility.class::cast).findFirst().orElseThrow(AssertionError::new);
            Mana production = mana.getNetMana(game).get(0);
            if (production.getRed() != 1) assertEquals(1, production.getBlue());
            entered.addProperty("mana", production.getRed() == 1 ? "Red" : "Blue");
        }
    }

    @Override protected TestPlayer createNewPlayer(String playerName, RangeOfInfluence range) {
        return new ScriptedPlayer(playerName, range, this);
    }

    private static final class ScriptedPlayer extends TestPlayer {
        private final MagicAiSinkIntoStuporTest trace;

        ScriptedPlayer(String name, RangeOfInfluence range, MagicAiSinkIntoStuporTest trace) {
            super(new TestComputerPlayer(name, range));
            this.trace = trace;
        }

        private ScriptedPlayer(ScriptedPlayer other) {
            super(other);
            this.trace = other.trace;
        }

        @Override public TestPlayer copy() {
            return new ScriptedPlayer(this);
        }

        @Override public boolean priority(Game game) {
            trace.capture(game);
            boolean passed = super.priority(game);
            trace.capture(game);
            return passed;
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (target.getOriginalTarget() instanceof TargetSpellOrPermanent
                    && source.getSourceObject(game) != null && FRONT.equals(source.getSourceObject(game).getName())) {
                boolean response = getId().equals(trace.actor);
                String wanted = response ? trace.targetName() : BEARS;
                UUID chosen = target.possibleTargets(getId(), source, game).stream()
                        .filter(id -> {
                            Spell spell = game.getStack().getSpell(id);
                            Permanent permanent = game.getPermanent(id);
                            return spell != null
                                    ? wanted.equals(spell.getName()) && spell.isCopy() == trace.name.equals("return-copy")
                                    : permanent != null && wanted.equals(permanent.getName());
                        }).findFirst().orElseThrow(() -> new AssertionError("Missing legal target " + wanted));
                target.addTarget(chosen, source, game);
                if (response) trace.aimedAt = chosen;
                return true;
            }
            return super.chooseTarget(outcome, target, source, game);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (message != null && message.contains("otherwise " + BACK + " becomes tapped")) {
                assertEquals(trace.actor, getId());
                assertTrue(message, message.startsWith("pay 3 life?"));
                JsonObject row = new JsonObject();
                row.addProperty("amount", 3);
                row.addProperty("life_before", getLife());
                row.addProperty("stack_size", game.getStack().size());
                assertTrue(trace.choice.isJsonNull());
                trace.choice = row;
                return trace.name.equals("land-pay");
            }
            if (message != null && message.startsWith("Change this ") && trace.name.equals("return-copy")) {
                return false;
            }
            return super.chooseUse(outcome, message, source, game);
        }
    }
}
