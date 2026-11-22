package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.SpellAbility;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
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
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiSilentGravestoneTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String CARD = "Silent Gravestone";
    private static final String SWEEP = "{4}, {T}: Exile";

    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private final JsonObject rawCandidates = new JsonObject();
    private final Map<UUID, Integer> swept = new LinkedHashMap<>();
    private TestPlayer a;
    private TestPlayer b;
    private UUID sourceId;
    private int handStamp;
    private int stackStamp;
    private int battlefieldStamp;
    private String response;
    private boolean responseOnStack;

    public MagicAiSilentGravestoneTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.gravestone.input"))), StandardCharsets.UTF_8))
                .getAsJsonArray().forEach(entry -> {
                    JsonObject row = entry.getAsJsonObject();
                    for (boolean seat : new boolean[]{false, true}) {
                        rows.add(new Object[]{row.get("name").getAsString(), row, seat});
                    }
                });
        return rows;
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
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private List<Player> seats(Game game) {
        return Arrays.asList(game.getPlayer(a.getId()), game.getPlayer(b.getId()));
    }

    private JsonObject board(Game game) {
        List<Player> seats = seats(game);
        JsonObject state = new JsonObject();
        state.add("graveyards", JSON.toJsonTree(seats.stream().map(p -> p.getGraveyard().getCards(game).stream()
                .map(Card::getName).sorted().collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("exile", JSON.toJsonTree(seats.stream().map(p -> game.getExile().getAllCards(game).stream()
                .filter(c -> c.getOwnerId().equals(p.getId())).map(Card::getName).sorted()
                .collect(Collectors.toList())).collect(Collectors.toList())));
        state.add("hands", JSON.toJsonTree(seats.stream().map(p -> p.getHand().size()).collect(Collectors.toList())));
        state.add("libraries", JSON.toJsonTree(seats.stream().map(p -> p.getLibrary().size()).collect(Collectors.toList())));
        state.add("life", JSON.toJsonTree(seats.stream().map(Player::getLife).collect(Collectors.toList())));
        state.addProperty("stack", game.getStack().size());
        Permanent source = game.getPermanent(sourceId);
        state.add("source", JSON.toJsonTree(source == null ? null : source.isTapped()));
        return state;
    }

    // XMage checks this rule when a target is submitted for a stack object.
    // Use a fresh game copy for each native announcement probe.
    private static boolean accepts(Game game, Ability original, UUID actor, UUID target) {
        Game probe = game.copy();
        Ability choice = original.copy();
        choice.newId();
        choice.setControllerId(actor);
        StackObject item = choice instanceof SpellAbility
                ? new Spell(probe.getCard(choice.getSourceId()), (SpellAbility) choice, actor, Zone.HAND, probe)
                : new StackAbility(choice, actor);
        probe.getStack().push(probe, item);
        Target targets = item.getStackAbility().getTargets().get(0);
        targets.addTarget(target, item.getStackAbility(), probe);
        return targets.getTargets().contains(target);
    }

    private void targets(Game game, UUID actor, String field) {
        Player player = game.getPlayer(actor);
        Card surgical = player.getHand().getCards(game).stream()
                .filter(c -> c.getName().equals("Surgical Extraction")).findFirst().orElseThrow(AssertionError::new);
        Permanent vacuum = game.getBattlefield().getAllActivePermanents(actor).stream()
                .filter(c -> c.getName().equals("Ghost Vacuum")).findFirst().orElseThrow(AssertionError::new);
        ActivatedAbility ability = vacuum.getAbilities(game).getActivatedAbilities(Zone.BATTLEFIELD).stream()
                .filter(candidate -> !candidate.getTargets().isEmpty()).findFirst().orElseThrow(AssertionError::new);
        JsonObject choices = new JsonObject();
        JsonObject raw = new JsonObject();
        for (Ability option : Arrays.asList(surgical.getSpellAbility(), ability)) {
            Set<UUID> candidates = option.getTargets().get(0).possibleTargets(actor, option, game);
            String key = option instanceof SpellAbility ? "spell" : "ability";
            raw.add(key, JSON.toJsonTree(candidates.stream().map(game::getCard).map(Card::getName)
                    .sorted().collect(Collectors.toList())));
            choices.add(key, JSON.toJsonTree(candidates.stream().filter(id -> accepts(game, option, actor, id))
                    .map(game::getCard).map(Card::getName).sorted().collect(Collectors.toList())));
        }
        rawCandidates.add(field, raw);
        result.add(field, choices);
    }

    private void capture(Game game) {
        if (sourceId == null || game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        StackObject top = game.getStack().getFirstOrNull();
        boolean fromSource = top instanceof StackAbility && sourceId.equals(top.getSourceId());
        if (fromSource && !result.has("activation")) {
            assertEquals(1, game.getStack().size());
            assertTrue(top.getStackAbility() instanceof ActivatedAbility);
            assertEquals(a.getId(), top.getControllerId());
            assertNotEquals(sourceId, top.getId());
            Permanent source = game.getPermanent(sourceId);
            assertNotNull(source);
            assertTrue(source.isTapped());
            assertEquals(battlefieldStamp, source.getZoneChangeCounter(game));
            JsonObject activation = new JsonObject();
            activation.addProperty("targets", top.getStackAbility().getTargets().size());
            activation.addProperty("mana_paid", top.getStackAbility().getManaCostsToPay().getPayment().count());
            activation.add("state", board(game));
            result.add("activation", activation);
            targets(game, b.getId(), "opponent_targets");
            if (response.isEmpty()) rememberExile(game);
        }
        if (result.has("activation") && top instanceof Spell && top.getName().equals(response)) {
            assertEquals(2, game.getStack().size());
            responseOnStack = true;
        }
        if (fromSource && responseOnStack && !result.has("after_reply")) {
            result.add("after_reply", board(game));
            rememberExile(game);
        }
    }

    private void rememberExile(Game game) {
        Permanent source = game.getPermanent(sourceId);
        if (source != null) swept.put(sourceId, source.getZoneChangeCounter(game));
        for (Player seat : seats(game)) {
            for (Card card : seat.getGraveyard().getCards(game)) {
                swept.put(card.getId(), card.getZoneChangeCounter(game));
            }
        }
    }

    @Test public void gravestone() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Swamp");
        addCard(Zone.LIBRARY, b, "Forest");
        addCard(Zone.HAND, a, CARD);
        for (TestPlayer seat : Arrays.asList(a, b)) {
            addCard(Zone.HAND, seat, "Surgical Extraction");
            addCard(Zone.BATTLEFIELD, seat, "Ghost Vacuum");
        }
        addCard(Zone.BATTLEFIELD, a, "Island", 5);
        addCard(Zone.BATTLEFIELD, b, "Island", 3);
        addCard(Zone.BATTLEFIELD, b, "Mountain");
        addCard(Zone.BATTLEFIELD, b, "Plains");
        window.getAsJsonArray("own").forEach(c -> addCard(Zone.GRAVEYARD, a, c.getAsString()));
        window.getAsJsonArray("opponent").forEach(c -> addCard(Zone.GRAVEYARD, b, c.getAsString()));
        if (window.has("notion_thief")) addCard(Zone.BATTLEFIELD, b, "Notion Thief");
        response = window.has("response") ? window.get("response").getAsString() : "";
        if (!response.isEmpty()) {
            addCard(Zone.HAND, b, response);
            String target;
            switch (response) {
                case "Stifle": target = "stack ability (" + SWEEP; break;
                case "Lightning Bolt": target = "targetPlayer=" + a.getName(); break;
                default: target = CARD;
            }
            castSpell(1, MAIN, b, response, target, SWEEP);
        }

        runCode("before cast", 1, MAIN, a, (info, player, game) -> {
            Card card = player.getHand().getCards(game).stream().filter(c -> c.getName().equals(CARD))
                    .findFirst().orElseThrow(AssertionError::new);
            sourceId = card.getId();
            handStamp = card.getZoneChangeCounter(game);
            targets(game, a.getId(), "before_targets");
        });
        activateManaAbility(1, MAIN, a, "{T}: Add {U}");
        castSpell(1, MAIN, a, CARD);
        runCode("cast state", 1, MAIN, a, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            assertEquals(sourceId, spell.getSourceId());
            assertEquals(a.getId(), spell.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(sourceId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject cast = new JsonObject();
            cast.addProperty("mana_value", spell.getManaValue());
            cast.addProperty("mana_paid", spell.getSpellAbility().getManaCostsToPay().getPayment().count());
            cast.add("state", board(game));
            result.add("cast", cast);
        });
        waitStackResolved(1, MAIN, a);
        runCode("entered", 1, MAIN, a, (info, player, game) -> {
            Permanent source = game.getPermanent(sourceId);
            assertNotNull(source);
            assertFalse(source.isTapped());
            assertEquals(a.getId(), source.getControllerId());
            battlefieldStamp = source.getZoneChangeCounter(game);
            assertNotEquals(stackStamp, battlefieldStamp);
            targets(game, a.getId(), "entered_targets");
        });
        for (int i = 0; i < 4; i++) activateManaAbility(1, MAIN, a, "{T}: Add {U}");
        activateAbility(1, MAIN, a, SWEEP);
        waitStackResolved(1, MAIN, a);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(currentGame.getStack().isEmpty());
        assertTrue(result.has("activation"));
        assertEquals(!response.isEmpty(), responseOnStack);
        if (!result.has("after_reply")) {
            assertTrue(response.isEmpty() || response.equals("Stifle"));
            result.add("after_reply", response.isEmpty() ? null : board(currentGame));
        }
        swept.forEach((id, stamp) -> {
            assertEquals(Zone.EXILED, currentGame.getState().getZone(id));
            assertNotEquals((int) stamp, currentGame.getState().getZoneChangeCounter(id));
        });
        result.add("final", board(currentGame));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.gravestone.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
        Files.write(Paths.get(System.getProperty("magicai.gravestone.diagnostics"), name),
                JSON.toJson(rawCandidates).getBytes(StandardCharsets.UTF_8));
    }
}
