package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.StormAbility;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.Spell;
import mage.game.stack.StackObject;
import mage.players.Player;
import mage.target.Target;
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
import java.util.Collections;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiFlusterstormTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final String STORM = "Flusterstorm";
    private static final String BOLT = "Lightning Bolt";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject input;
    private final boolean mirrored;
    private final JsonArray taxes = new JsonArray();
    private UUID caster;
    private Spell original;
    private JsonObject announced;
    private boolean originalOnStack;
    private List<String> copies;
    private int copyChoices;
    private String replacement;

    public MagicAiFlusterstormTest(String name, JsonObject input, boolean mirrored) {
        this.input = input;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String json = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.flusterstorm.input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement element : JsonParser.parseString(json).getAsJsonArray()) {
            JsonObject row = element.getAsJsonObject();
            for (boolean seat : new boolean[]{false, true}) {
                rows.add(new Object[]{row.get("name").getAsString(), row, seat});
            }
        }
        return rows;
    }

    private void capture(Game game) {
        if (caster == null || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        List<StackObject> triggers = game.getStack().stream()
                .filter(item -> item.getStackAbility() instanceof StormAbility).collect(Collectors.toList());
        Spell liveOriginal = game.getStack().stream().filter(Spell.class::isInstance).map(Spell.class::cast)
                .filter(spell -> !spell.isCopy() && STORM.equals(spell.getName())).findFirst().orElse(null);
        if (announced == null && liveOriginal != null && !triggers.isEmpty()) {
            original = liveOriginal;
            assertEquals(caster, original.getControllerId());
            for (StackObject trigger : triggers) {
                assertEquals(caster, trigger.getControllerId());
                assertTrue(trigger.getStackAbility().getTargets().isEmpty());
            }
            announced = new JsonObject();
            announced.addProperty("target", target(game, original).getName());
            announced.addProperty("mana_paid", original.getSpellAbility().getManaCostsToPay().getPayment().count());
            announced.addProperty("mana_value", original.getManaValue());
            announced.addProperty("trigger_count", triggers.size());
        } else if (announced != null && copies == null && triggers.isEmpty()) {
            originalOnStack = liveOriginal != null;
            copies = new ArrayList<>();
            for (StackObject item : game.getStack()) {
                if (!(item instanceof Spell) || !item.isCopy()) continue;
                assertEquals(STORM, item.getName());
                assertEquals(caster, item.getControllerId());
                assertNotEquals(original.getId(), item.getId());
                copies.add(target(game, (Spell) item).getName());
            }
            Collections.reverse(copies);
        }
    }

    private static Spell target(Game game, Spell spell) {
        return game.getStack().getSpell(spell.getSpellAbility().getFirstTarget());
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
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }

        @Override public boolean chooseUse(Outcome outcome, String message, String second,
                                           String yes, String no, Ability ability, Game game) {
            if (ability != null && game.getObject(ability) != null && STORM.equals(game.getObject(ability).getName())) {
                if (message.startsWith("Change this ")) {
                    assertEquals(caster, getId());
                    assertEquals(BOLT, game.getStack().getSpell(ability.getFirstTarget()).getName());
                    JsonElement answer = input.getAsJsonArray("copy_targets").get(copyChoices++);
                    replacement = answer.isJsonNull() ? null : answer.getAsString();
                    return replacement != null;
                }
                if (message.equals("Pay {1}?")) {
                    Spell resolving = game.getStack().getSpell(ability.getId());
                    assertNotNull(resolving);
                    assertEquals(caster, resolving.getControllerId());
                    Spell taxed = target(game, resolving);
                    assertEquals(getId(), taxed.getControllerId());
                    boolean pay = input.getAsJsonArray("taxes").get(taxes.size()).getAsBoolean();
                    JsonObject row = new JsonObject();
                    row.addProperty("payer", getId().equals(caster) ? "caster" : "opponent");
                    row.addProperty("target", taxed.getName());
                    row.addProperty("generic", 1);
                    row.addProperty("copy", resolving.isCopy());
                    row.addProperty("paid", pay);
                    taxes.add(row);
                    return pay;
                }
            }
            return super.chooseUse(outcome, message, second, yes, no, ability, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability ability, Game game) {
            String name = game.getObject(ability).getName();
            if (STORM.equals(name) && replacement != null) {
                UUID chosen = target.possibleTargets(getId(), ability, game).stream()
                        .filter(id -> replacement.equals(game.getStack().getStackObject(id).getName()))
                        .findFirst().orElseThrow(AssertionError::new);
                replacement = null;
                target.addTarget(chosen, ability, game);
                return true;
            }
            if ("Stifle".equals(name)) {
                UUID chosen = target.possibleTargets(getId(), ability, game).stream()
                        .filter(id -> game.getStack().getStackObject(id).getStackAbility() instanceof StormAbility)
                        .findFirst().orElseThrow(AssertionError::new);
                target.addTarget(chosen, ability, game);
                return true;
            }
            return super.chooseTarget(outcome, target, ability, game);
        }
    }

    private static List<String> graveyard(Player player, Game game) {
        return player.getGraveyard().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    @Test public void flusterstorm() throws Exception {
        TestPlayer a = mirrored ? playerB : playerA;
        TestPlayer b = mirrored ? playerA : playerB;
        activePlayer = b;
        caster = a.getId();
        skipInitShuffling();
        for (TestPlayer player : Arrays.asList(a, b)) {
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, "Ponder");
            addCard(Zone.BATTLEFIELD, player, "Island", 4);
        }
        addCard(Zone.BATTLEFIELD, b, "Mountain");
        addCard(Zone.HAND, b, BOLT);
        addCard(Zone.HAND, a, STORM);
        castSpell(1, MAIN, b, BOLT, a);
        if (input.has("daze")) {
            addCard(Zone.HAND, a, "Daze");
            castSpell(1, MAIN, a, "Daze", BOLT, BOLT);
            setChoice(a, "Cast with no alternative cost:");
        }
        castSpell(1, MAIN, a, STORM, BOLT, input.has("daze") ? "Daze" : BOLT);
        if (input.has("response")) {
            String response = input.get("response").getAsString();
            addCard(Zone.HAND, b, response);
            castSpell(1, MAIN, b, response, response.equals("Stifle") ? TestPlayer.NO_TARGET : STORM, STORM);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertNotNull(announced);
        assertNotNull(copies);
        assertEquals(copies.size(), copyChoices);
        assertTrue(game.getStack().isEmpty());
        assertGraveyardCount(a, STORM, 1);
        assertTrue(game.getPlayer(caster).getGraveyard().contains(original.getCard().getMainCard().getId()));
        Player casterEnd = game.getPlayer(caster);
        Player opponentEnd = game.getPlayer(b.getId());
        JsonObject settled = new JsonObject();
        settled.add("life", JSON.toJsonTree(Arrays.asList(casterEnd.getLife(), opponentEnd.getLife())));
        settled.add("graveyard", JSON.toJsonTree(Arrays.asList(graveyard(casterEnd, game), graveyard(opponentEnd, game))));
        settled.addProperty("stack_size", game.getStack().size());
        JsonObject result = new JsonObject();
        result.add("cast", announced);
        result.addProperty("original_on_stack", originalOnStack);
        result.add("copies", JSON.toJsonTree(copies));
        result.add("taxes", taxes);
        result.add("final", settled);
        Files.write(Paths.get(System.getProperty("magicai.flusterstorm.output"),
                input.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                result.toString().getBytes(StandardCharsets.UTF_8));
    }
}
