package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.MageObject;
import mage.abilities.Ability;
import mage.abilities.Mode;
import mage.abilities.Modes;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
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
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiRedElementalBlastTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final boolean BLUE_BLAST = "blue".equals(System.getProperty("magicai.blast.element"));
    private static final String BLAST = BLUE_BLAST ? "Blue Elemental Blast" : "Red Elemental Blast";
    private static final String LAND = BLUE_BLAST ? "Island" : "Mountain";
    private static final String TARGET_COLOR = BLUE_BLAST ? "Red" : "Blue";
    private static final String TARGET_COLOR_FIELD = "target_" + (BLUE_BLAST ? "red" : "blue");
    private static final String PAINTER = "Painter's Servant";
    private static final String TALENT = "Stormchaser's Talent";
    private static final String CHANNELER = "Dragon's Rage Channeler";

    private final JsonObject window;
    private final boolean mirrored;
    private final String blast;
    private final String targetName;
    private final int mode;
    private final boolean counter;
    private final int blastTurn;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private TestPlayer owner;
    private UUID blastId;
    private UUID targetId;
    private UUID targetCardId;
    private int targetStamp;
    private int handStamp;
    private int stackStamp;
    private int chosenMode = -1;

    public MagicAiRedElementalBlastTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
        this.blast = window.has("card") ? window.get("card").getAsString() : BLAST;
        this.targetName = window.get("target").getAsString();
        this.mode = window.get("mode").getAsInt();
        this.counter = mode == 0;
        // The nonactive player's script runs as soon as it gets priority.
        // Give Painter its own turn so a destroy mode cannot run while it is still a spell.
        this.blastTurn = flag("painter") ? 3 : 1;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String fixture = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.blast.input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(fixture).getAsJsonArray().forEach(entry -> {
            JsonObject row = entry.getAsJsonObject();
            for (boolean mirrored : new boolean[] {false, true}) {
                rows.add(new Object[] {row.get("name").getAsString(), row, mirrored});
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

        @Override public Mode chooseMode(Modes modes, Ability source, Game game) {
            assertEquals(blast, game.getCard(source.getSourceId()).getName());
            assertEquals(caster.getId(), source.getControllerId());
            assertEquals(-1, chosenMode);
            Mode selected = modes.get(modes.getModeId(mode + 1));
            assertTrue(modes.getAvailableModes(source, game).contains(selected));
            assertTrue(selected.getTargets().canChoose(caster.getId(), source, game));
            chosenMode = mode;
            return selected;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private boolean flag(String key) {
        return window.has(key) && window.get(key).getAsBoolean();
    }

    private Permanent permanent(Game game, String name, TestPlayer player) {
        return game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .filter(p -> name.equals(p.getName())).findFirst().orElse(null);
    }

    private MageObject currentTarget(Game game, int mode, UUID id) {
        return mode == 0 ? game.getStack().getSpell(id) : game.getPermanent(id);
    }

    private void captureInitial(Game game) {
        if (flag("painter") && permanent(game, PAINTER, opponent) == null) return;
        if (counter) {
            if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
            Spell target = (Spell) game.getStack().getFirstOrNull();
            if (!targetName.equals(target.getName())) return;
            targetId = target.getId();
            targetCardId = target.getSourceId();
        } else {
            Permanent target = permanent(game, targetName, owner);
            assertNotNull(target);
            targetId = target.getId();
            targetCardId = targetId;
        }
        targetStamp = game.getState().getZoneChangeCounter(targetCardId);
        Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> blast.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
        blastId = hand.getId();
        handStamp = game.getState().getZoneChangeCounter(blastId);
        Ability printed = hand.getSpellAbility().copy();
        printed.setControllerId(caster.getId());
        List<Integer> modes = new ArrayList<>();
        List<List<String>> candidates = new ArrayList<>();
        for (int i = 0; i < 2; i++) {
            int index = i;
            Mode option = printed.getModes().get(printed.getModes().getModeId(i + 1));
            if (option.getTargets().canChoose(caster.getId(), printed, game)) modes.add(i);
            candidates.add(option.getTargets().get(0).possibleTargets(caster.getId(), printed, game)
                    .stream().map(id -> currentTarget(game, index, id).getName())
                    .sorted().collect(Collectors.toList()));
        }
        assertEquals(!flag("blocked"), modes.contains(mode));
        assertEquals(!flag("blocked"), candidates.get(mode).contains(targetName));
        assertEquals(!modes.isEmpty(), printed.canChooseTarget(game, caster.getId()));
        JsonObject initial = new JsonObject();
        initial.addProperty("mana_value", hand.getManaValue());
        initial.add("modes", JSON.toJsonTree(modes));
        initial.add("targets", JSON.toJsonTree(candidates));
        result.add("initial", initial);
    }

    private boolean responseResolved(Game game) {
        if (flag("counterspell")) return currentTarget(game, mode, targetId) == null;
        if (!window.has("exile")) return true;
        String name = window.get("exile").getAsString();
        return game.getExile().getCardsOwned(game, opponent.getId()).stream().anyMatch(
                card -> card.getName().equals(name) && game.getState().getZone(card.getId()) == Zone.EXILED);
    }

    private void capture(Game game) {
        if (game.getTurnNum() != blastTurn || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) captureInitial(game);
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        if (!blast.equals(top.getName())) return;

        assertTrue(result.has("initial"));
        assertEquals(caster.getId(), top.getControllerId());
        assertEquals(blastId, top.getSourceId());
        Ability ability = top.getSpellAbility();
        Modes modes = ability.getModes();
        assertEquals(1, modes.getSelectedModes().size());
        Mode selected = modes.get(modes.getSelectedModes().get(0));
        assertEquals(modes.getModeId(mode + 1), selected.getId());
        mage.target.Target target = selected.getTargets().get(0);
        assertEquals(targetId, target.getFirstTarget());
        MageObject current = currentTarget(game, mode, targetId);
        boolean present = current != null && game.getState().getZoneChangeCounter(targetCardId) == targetStamp;
        boolean targetHasColor = present && (BLUE_BLAST ? current.getColor(game).isRed() : current.getColor(game).isBlue());
        if (!result.has("cast")) {
            assertEquals(mode, chosenMode);
            assertTrue(present);
            stackStamp = game.getState().getZoneChangeCounter(blastId);
            assertNotEquals(handStamp, stackStamp);
            JsonObject cast = new JsonObject();
            cast.addProperty("mode", chosenMode);
            cast.addProperty("target", current.getName());
            cast.addProperty(TARGET_COLOR_FIELD, targetHasColor);
            cast.addProperty("mana_paid", top.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.addProperty("stack_size", game.getStack().size());
            result.add("cast", cast);
        }
        if (!result.has("before_resolution") && responseResolved(game)) {
            assertEquals(present && (!BLAST.equals(blast) || targetHasColor),
                    !target.hasChangedZones(targetId, game)
                            && target.stillLegalTarget(caster.getId(), targetId, ability, game));
            JsonObject before = new JsonObject();
            before.addProperty("target_present", present);
            before.addProperty(TARGET_COLOR_FIELD, targetHasColor);
            before.addProperty("stack_size", game.getStack().size());
            result.add("before_resolution", before);
        }
    }

    private JsonObject board(Game game) {
        List<List<String>> battlefield = new ArrayList<>();
        List<List<String>> graveyard = new ArrayList<>();
        List<List<String>> exile = new ArrayList<>();
        List<Integer> life = new ArrayList<>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            mage.players.Player player = game.getPlayer(seat.getId());
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(seat.getId()))
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getCardsOwned(game, seat.getId()).stream()
                    .filter(card -> game.getState().getZone(card.getId()) == Zone.EXILED)
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            life.add(player.getLife());
        }
        JsonObject state = new JsonObject();
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        state.add("exile", JSON.toJsonTree(exile));
        state.add("life", JSON.toJsonTree(life));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test public void blast() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        owner = flag("own_target") ? caster : opponent;
        activePlayer = owner;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Plains", blastTurn);
        addCard(Zone.LIBRARY, opponent, "Plains", blastTurn);
        addCard(Zone.HAND, caster, blast);
        addCard(Zone.HAND, opponent, "Swamp");
        addCard(Zone.BATTLEFIELD, caster, LAND);
        addCard(counter ? Zone.HAND : Zone.BATTLEFIELD, owner, targetName);
        if (counter && TALENT.equals(targetName)) addCard(Zone.BATTLEFIELD, owner, "Island");
        if (counter && CHANNELER.equals(targetName)) addCard(Zone.BATTLEFIELD, owner, "Mountain");
        if (window.has("alternate_target")) addCard(Zone.BATTLEFIELD, owner, window.get("alternate_target").getAsString());
        if (flag("painter")) {
            addCard(Zone.HAND, opponent, PAINTER);
            addCard(Zone.BATTLEFIELD, opponent, "Plains", 2);
            castSpell(1, MAIN, opponent, PAINTER);
            setChoice(opponent, TARGET_COLOR);
        }
        if (counter) castSpell(blastTurn, MAIN, owner, targetName);
        if (!flag("blocked")) {
            if (counter) castSpell(blastTurn, MAIN, caster, blast, targetName, targetName);
            else castSpell(blastTurn, MAIN, caster, blast, targetName);
        }
        if (window.has("exile")) {
            addCard(Zone.HAND, opponent, "Swords to Plowshares");
            addCard(Zone.BATTLEFIELD, opponent, "Plains");
            castSpell(blastTurn, MAIN, opponent, "Swords to Plowshares", window.get("exile").getAsString(), blast);
        }
        if (flag("counterspell")) {
            addCard(Zone.HAND, opponent, "Counterspell");
            addCard(Zone.BATTLEFIELD, opponent, "Island", 2);
            castSpell(blastTurn, MAIN, opponent, "Counterspell", targetName, blast);
        }
        setStrictChooseMode(true);
        setStopAt(blastTurn, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        boolean cast = !flag("blocked");
        assertTrue(result.has("initial"));
        assertEquals(cast, result.has("cast"));
        assertEquals(cast, result.has("before_resolution"));
        assertTrue(game.getStack().isEmpty());
        assertEquals(cast ? Zone.GRAVEYARD : Zone.HAND, game.getState().getZone(blastId));
        if (cast) assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(blastId));
        Zone zone = Zone.valueOf(window.get("final_zone").getAsString().toUpperCase(java.util.Locale.ROOT)
                .replace("EXILE", "EXILED"));
        assertEquals(zone, game.getState().getZone(targetCardId));
        assertEquals(!counter && zone == Zone.BATTLEFIELD,
                targetStamp == game.getState().getZoneChangeCounter(targetCardId));
        assertEquals(cast, permanent(game, LAND, caster).isTapped());
        result.add("final", board(game));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.blast.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
