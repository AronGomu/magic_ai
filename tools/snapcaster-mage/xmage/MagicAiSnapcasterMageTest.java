package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.keyword.FlashbackAbility;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SpellAbilityCastMode;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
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
import java.util.Collections;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiSnapcasterMageTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.snapcaster.";
    private static final String MAGE = "Snapcaster Mage";
    private static final String CRYPT = "Tormod's Crypt";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private final JsonObject input;
    private final int seat;
    private final JsonObject trace = new JsonObject();
    private final JsonObject targetProbe = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private UUID mage;
    private UUID grave;
    private int handVersion;
    private int graveVersion;
    private Integer stackVersion;
    private boolean sawMageOnStack;
    private boolean sawCryptResponse;

    public MagicAiSnapcasterMageTest(String name, JsonObject input, int seat) {
        this.input = input;
        this.seat = seat;
    }

    @Parameterized.Parameters(name = "{0}, seat={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> cases = new ArrayList<>();
        String text = new String(Files.readAllBytes(Paths.get(System.getProperty(IO + "input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(text).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (int seat = 0; seat < 2; seat++) cases.add(new Object[]{row.get("name").getAsString(), row, seat});
        });
        return cases;
    }

    private String field(String key) {
        return input.has(key) && !input.get(key).isJsonNull() ? input.get(key).getAsString() : "";
    }

    private boolean flag(String key) {
        return input.has(key) && input.get(key).getAsBoolean();
    }

    private static List<String> names(Stream<Card> cards) {
        return cards.map(Card::getName).sorted().collect(Collectors.toList());
    }

    private boolean offer(Player player, Game game) {
        return grave != null && player.getPlayable(game, true).stream()
                .anyMatch(ability -> ability instanceof FlashbackAbility && grave.equals(ability.getSourceId()));
    }

    // XMage applies Silent Gravestone's restriction when a target is
    // submitted for a stack object. Preserve its preliminary list too.
    private static boolean accepts(Game game, Ability original, UUID controller, UUID target) {
        Game probe = game.copy();
        Ability copy = original.copy();
        copy.newId();
        copy.setControllerId(controller);
        StackAbility ability = new StackAbility(copy, controller);
        probe.getStack().push(probe, ability);
        Target targets = ability.getStackAbility().getTargets().get(0);
        targets.addTarget(target, ability.getStackAbility(), probe);
        return targets.getTargets().contains(target);
    }

    private void capture(Game game) {
        if (mage == null || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        for (StackObject item : game.getStack()) {
            if (item instanceof Spell && mage.equals(item.getSourceId()) && !sawMageOnStack) {
                assertEquals(a.getId(), item.getControllerId());
                assertEquals(2, item.getStackAbility().getManaCostsToPay().getPayment().count());
                assertNotEquals(handVersion, game.getState().getZoneChangeCounter(mage));
                sawMageOnStack = true;
            } else if (item instanceof StackAbility && mage.equals(item.getSourceId())) {
                assertEquals(a.getId(), item.getControllerId());
                assertEquals(grave, item.getStackAbility().getFirstTarget());
                trace.addProperty("chosen", game.getCard(grave).getName());
                if (game.getStack().size() == 2) {
                    Card response = game.getCard(game.getStack().getFirstOrNull().getSourceId());
                    sawCryptResponse = response != null && CRYPT.equals(response.getName());
                }
            } else if (item instanceof Spell && grave != null && grave.equals(item.getSourceId()) && stackVersion == null) {
                Spell spell = (Spell) item;
                assertEquals(a.getId(), spell.getControllerId());
                assertEquals(b.getId(), spell.getSpellAbility().getFirstTarget());
                assertEquals(SpellAbilityCastMode.FLASHBACK, spell.getSpellAbility().getSpellAbilityCastMode());
                stackVersion = game.getState().getZoneChangeCounter(grave);
                assertNotEquals(graveVersion, stackVersion.intValue());
                JsonObject cast = new JsonObject();
                cast.addProperty("mana_paid", spell.getSpellAbility().getManaCostsToPay().getPayment().count());
                cast.addProperty("mana_value", spell.getManaValue());
                trace.add("flashback_cast", cast);
            }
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
            boolean acted = super.priority(game);
            capture(game);
            return acted;
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetCardInYourGraveyard) || !source.getSourceId().equals(mage)) {
                return super.chooseTarget(outcome, target, source, game);
            }
            assertEquals(a.getId(), getId());
            assertEquals(1, target.getMinNumberOfTargets());
            assertEquals(1, target.getMaxNumberOfTargets());
            List<UUID> preliminary = new ArrayList<>(target.possibleTargets(getId(), source, game));
            projectNames(preliminary, game, targetProbe, "enumerated");
            List<UUID> candidates = preliminary.stream().filter(id -> accepts(game, source, getId(), id))
                    .collect(Collectors.toList());
            projectNames(candidates, game, targetProbe, "accepted");
            projectNames(candidates, game, trace, "target_candidates");
            if (candidates.isEmpty()) return false;
            assertTrue(candidates.contains(grave));
            target.addTarget(grave, source, game);
            return true;
        }
    }

    @Test public void flashback() throws Exception {
        a = seat == 0 ? playerA : playerB;
        b = seat == 0 ? playerB : playerA;
        activePlayer = flag("opponent_turn") ? b : a;
        trace.add("target_candidates", JSON.toJsonTree(Collections.emptyList()));
        trace.add("chosen", JsonNull.INSTANCE);
        trace.add("flashback_cast", JsonNull.INSTANCE);

        skipInitShuffling();
        for (TestPlayer player : Arrays.asList(a, b)) {
            removeAllCardsFromLibrary(player);
            addCard(Zone.LIBRARY, player, "Island", 3);
            addCard(Zone.HAND, player, "Forest");
        }
        addCard(Zone.HAND, a, MAGE);
        addCard(Zone.BATTLEFIELD, a, "Island", 3);
        addCard(Zone.BATTLEFIELD, a, "Mountain", 2);
        addCard(Zone.GRAVEYARD, a, "Island");
        addCard(Zone.GRAVEYARD, a, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, b, "Spell Pierce");
        String card = field("card");
        if (!card.isEmpty()) {
            addCard(Zone.GRAVEYARD, a, card);
            addCard(Zone.GRAVEYARD, a, "Ponder");
        }
        if (!field("permanent").isEmpty()) addCard(Zone.BATTLEFIELD, b, field("permanent"));
        String response = field("response");
        boolean crypt = response.equals(CRYPT);
        boolean answer = !response.isEmpty() && !crypt;
        if (crypt) addCard(Zone.BATTLEFIELD, b, CRYPT);
        if (answer) {
            addCard(Zone.HAND, b, response);
            addCard(Zone.BATTLEFIELD, b, "Island", response.equals("Sink into Stupor") ? 3 : 2);
        }

        runCode("capture hand and graveyard identities", 1, MAIN, a, (info, player, game) -> {
            Card hand = player.getHand().getCards(game).stream().filter(c -> c.getName().equals(MAGE))
                    .findFirst().orElseThrow(AssertionError::new);
            mage = hand.getId();
            handVersion = hand.getZoneChangeCounter(game);
            if (!card.isEmpty()) {
                Card target = player.getGraveyard().getCards(game).stream().filter(c -> c.getName().equals(card))
                        .findFirst().orElseThrow(AssertionError::new);
                grave = target.getId();
                graveVersion = target.getZoneChangeCounter(game);
            }
            assertFalse(offer(player, game));
        });
        castSpell(1, MAIN, a, MAGE);
        if (crypt) activateAbility(1, MAIN, b, "{T}, Sacrifice", "targetPlayer=" + a.getName(),
                "gains flashback until end of turn");
        waitStackResolved(1, MAIN, a);
        runCode("record the offered cast", 1, MAIN, a, (info, player, game) -> {
            assertTrue(sawMageOnStack);
            assertEquals(crypt, sawCryptResponse);
            Permanent entered = game.getPermanent(mage);
            assertNotNull(entered);
            assertEquals(a.getId(), entered.getControllerId());
            assertEquals(2, entered.getPower().getValue());
            assertEquals(1, entered.getToughness().getValue());
            trace.addProperty("offer", offer(player, game));
        });
        if (input.has("payment")) {
            activateAbility(1, MAIN, a, "Flashback", b);
            if (answer) castSpell(1, MAIN, b, response, card, card);
        }
        waitStackResolved(1, MAIN, a);
        runCode("record the finished spell", 1, MAIN, a, (info, player, game) -> {
            assertTrue(game.getStack().isEmpty());
            assertEquals(input.has("payment"), stackVersion != null);
            if (stackVersion != null) {
                assertEquals(Zone.EXILED, game.getState().getZone(grave));
                assertNotEquals(stackVersion.intValue(), game.getState().getZoneChangeCounter(grave));
            }
            List<Player> players = Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
            trace.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).collect(Collectors.toList())));
            trace.add("graveyards", JSON.toJsonTree(players.stream().map(p -> names(
                    p.getGraveyard().getCards(game).stream())).collect(Collectors.toList())));
            trace.add("exile", JSON.toJsonTree(players.stream().map(p -> names(
                    game.getExile().getCardsOwned(game, p.getId()).stream())).collect(Collectors.toList())));
        });
        if (flag("cleanup")) runCode("verify the expired grant", 2, PhaseStep.UPKEEP, a, (info, player, game) -> {
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(grave));
            assertEquals(graveVersion, game.getState().getZoneChangeCounter(grave));
            trace.addProperty("after_cleanup_offer", offer(player, game));
        });
        setStrictChooseMode(true);
        if (flag("cleanup")) setStopAt(2, PhaseStep.DRAW);
        else setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(trace.has("life"));
        if (flag("cleanup")) assertTrue(trace.has("after_cleanup_offer"));
        String file = field("name") + (seat == 0 ? "-One.json" : "-Two.json");
        Files.write(Paths.get(System.getProperty(IO + "output"), file), JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
        Files.write(Paths.get(System.getProperty(IO + "output"), "..", "candidate-probes", file),
                JSON.toJson(targetProbe).getBytes(StandardCharsets.UTF_8));
    }

    private static void projectNames(List<UUID> ids, Game game, JsonObject projection, String key) {
        projection.add(key, JSON.toJsonTree(names(ids.stream().map(game::getCard))));
    }
}
