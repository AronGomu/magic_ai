package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.HexproofAbility;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.command.Emblem;
import mage.game.permanent.Permanent;
import mage.game.stack.SpellStack;
import mage.game.stack.StackAbility;
import mage.players.Player;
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
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

/** Uses native priority, combat and stack with prescribed activations and surveil. */
@RunWith(Parameterized.class)
public class MagicAiKaitoTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.kaito.";
    private static final String KAITO = "Kaito, Bane of Nightmares";
    private static final String BEARS = "Grizzly Bears";
    private static final String WALKER = "Chandra, Chill of Compliance";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final String name;
    private final boolean mirrored;
    private final JsonObject trace = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;

    public MagicAiKaitoTest(String name, boolean mirrored) {
        this.name = name;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={1}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{window.getAsJsonObject().get("name").getAsString(), mirrored});
            }
        });
        return rows;
    }

    private boolean combatWindow() {
        return name.startsWith("ninjutsu");
    }

    private PhaseStep windowStep() {
        if (!combatWindow()) return MAIN;
        return name.equals("ninjutsu-late") ? PhaseStep.COMBAT_DAMAGE : PhaseStep.DECLARE_BLOCKERS;
    }

    private static List<String> names(Iterable<Card> cards) {
        List<String> names = new ArrayList<>();
        cards.forEach(card -> names.add(card.getName()));
        names.sort(null);
        return names;
    }

    private Permanent permanent(Game game, String name) {
        return game.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.getName().equals(name)).findFirst().orElse(null);
    }

    private JsonObject state(Game game) {
        Player actor = game.getPlayer(a.getId());
        Player opponent = game.getPlayer(b.getId());
        Permanent kaito = permanent(game, KAITO);
        JsonObject row = new JsonObject();
        row.add("life", JSON.toJsonTree(Arrays.asList(actor.getLife(), opponent.getLife())));
        row.add("library", JSON.toJsonTree(Arrays.asList(actor.getLibrary().size(), opponent.getLibrary().size())));
        row.add("hand", JSON.toJsonTree(Arrays.asList(names(actor.getHand().getCards(game)),
                names(opponent.getHand().getCards(game)))));
        row.add("graveyard", JSON.toJsonTree(names(actor.getGraveyard().getCards(game))));
        row.addProperty("emblems", game.getState().getCommand().stream()
                .filter(e -> e instanceof Emblem && e.getControllerId().equals(actor.getId())).count());
        row.addProperty("stack", game.getStack().size());
        JsonObject kaitoState = null;
        if (kaito != null) {
            kaitoState = new JsonObject();
            kaitoState.add("stats", JSON.toJsonTree(kaito.isCreature(game)
                    ? Arrays.asList(kaito.getPower().getValue(), kaito.getToughness().getValue()) : null));
            kaitoState.addProperty("creature", kaito.isCreature(game));
            kaitoState.addProperty("walker", kaito.isPlaneswalker(game));
            kaitoState.addProperty("ninja", kaito.hasSubtype(SubType.NINJA, game));
            kaitoState.addProperty("hexproof", kaito.getAbilities(game).contains(HexproofAbility.getInstance()));
            kaitoState.addProperty("loyalty", kaito.getCounters(game).getCount(CounterType.LOYALTY));
            kaitoState.addProperty("tapped", kaito.isTapped());
            kaitoState.addProperty("attacking", game.getCombat().getAttackers().contains(kaito.getId()));
        }
        row.add("kaito", kaitoState);
        String targetName = name.equals("stun") ? BEARS : name.equals("ninjutsu-planeswalker") ? WALKER : null;
        Permanent target = targetName == null ? null : permanent(game, targetName);
        JsonObject targetState = null;
        if (target != null) {
            targetState = new JsonObject();
            targetState.addProperty("loyalty", target.getCounters(game).getCount(CounterType.LOYALTY));
            targetState.addProperty("stun", target.getCounters(game).getCount(CounterType.STUN));
            targetState.addProperty("tapped", target.isTapped());
        }
        row.add("target", targetState);
        return row;
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != windowStep()) return;
        SpellStack stack = game.getStack();
        if (!trace.has("before") && stack.isEmpty()
                && (!name.equals("surveil-loss") || game.getPlayer(b.getId()).getLife() == 17)) {
            trace.add("before", state(game));
        }
        if (!trace.has("announced") && stack.getFirstOrNull() instanceof StackAbility) {
            StackAbility ability = (StackAbility) stack.getFirstOrNull();
            Card source = game.getCard(ability.getSourceId());
            if (source != null && source.getName().equals(KAITO)) {
                assertEquals(a.getId(), ability.getControllerId());
                trace.add("announced", state(game));
            }
        }
        if (trace.has("announced") && !trace.has("after") && stack.isEmpty()) {
            if (combatWindow()) {
                Permanent kaito = permanent(game, KAITO);
                UUID destination = name.equals("ninjutsu-planeswalker")
                        ? permanent(game, WALKER).getId() : b.getId();
                assertEquals(destination, game.getCombat().getDefenderId(kaito.getId()));
            }
            trace.add("after", state(game));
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

        @Override public Player.SurveilResult doSurveil(int value, Ability source, Game game) {
            assertEquals(a.getId(), getId());
            assertEquals(2, value);
            List<Card> top = getLibrary().getCards(game);
            assertEquals(Arrays.asList("Swamp", "Island"), top.subList(0, 2).stream().map(Card::getName).collect(Collectors.toList()));
            return super.doSurveil(value, source, game);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test public void kaito() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        for (String card : Arrays.asList("Island", "Island", "Forest", "Island", "Swamp")) {
            addCard(Zone.LIBRARY, a, card);
            addCard(Zone.LIBRARY, b, "Island");
        }
        if (combatWindow()) {
            addCard(Zone.HAND, a, KAITO);
            addCard(Zone.HAND, a, "Ponder");
            addCard(Zone.BATTLEFIELD, a, BEARS);
            for (String land : Arrays.asList("Island", "Swamp", "Mountain")) addCard(Zone.BATTLEFIELD, a, land);
            if (name.equals("ninjutsu-planeswalker")) {
                addCard(Zone.BATTLEFIELD, b, WALKER);
                attack(1, a, BEARS, WALKER);
            } else {
                attack(1, a, BEARS, b);
            }
            activateAbility(1, windowStep(), a, "Ninjutsu {1}{U}{B}");
            setChoice(a, BEARS);
            setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        } else {
            addCard(Zone.BATTLEFIELD, a, KAITO);
            addCard(Zone.BATTLEFIELD, b, "Lotus Petal");
            switch (name) {
                case "emblem":
                    activateAbility(1, MAIN, a, "+1: You get an emblem");
                    break;
                case "surveil-loss":
                case "surveil-no-loss":
                    if (name.equals("surveil-loss")) {
                        addCard(Zone.HAND, a, "Lightning Bolt");
                        addCard(Zone.BATTLEFIELD, a, "Mountain");
                        castSpell(1, MAIN, a, "Lightning Bolt", b);
                        waitStackResolved(1, MAIN, a);
                    }
                    activateAbility(1, MAIN, a, "0: Surveil 2");
                    addTarget(a, "Swamp");
                    break;
                case "stun":
                    addCard(Zone.BATTLEFIELD, b, BEARS);
                    activateAbility(1, MAIN, a, "-2: Tap target creature", BEARS);
                    break;
                default: fail("unknown window " + name);
            }
            setStopAt(2, PhaseStep.UPKEEP);
        }
        setStrictChooseMode(true);
        execute();
        assertEquals(trace.toString(), 3, trace.size());
        trace.add("later", state(currentGame));
        Files.write(Paths.get(System.getProperty(IO + "output"),
                name + (mirrored ? "-Two.json" : "-One.json")), JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }
}
