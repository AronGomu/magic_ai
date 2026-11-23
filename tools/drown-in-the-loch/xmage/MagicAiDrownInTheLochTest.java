package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.Mode;
import mage.abilities.Modes;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.StackObject;
import mage.game.stack.Spell;
import mage.target.Target;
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

@RunWith(Parameterized.class)
public final class MagicAiDrownInTheLochTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String DROWN = "Drown in the Loch";
    private static final String CRYPT = "Tormod's Crypt";

    private final JsonObject row;
    private final boolean mirrored;
    private final int mode;
    private final int x;
    private final String lead;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID drownId;

    public MagicAiDrownInTheLochTest(String name, JsonObject row, boolean mirrored) {
        this.row = row;
        this.mirrored = mirrored;
        mode = row.has("mode") ? row.get("mode").getAsInt() : -1;
        x = row.has("x") ? row.get("x").getAsInt() : 0;
        lead = row.has("lead") ? row.get("lead").getAsString() : null;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        byte[] input = Files.readAllBytes(Paths.get(System.getProperty("magicai.drown.input")));
        List<Object[]> rows = new ArrayList<Object[]>();
        JsonParser.parseString(new String(input, StandardCharsets.UTF_8)).getAsJsonArray().forEach(entry -> {
            for (boolean mirrored : new boolean[]{false, true}) {
                rows.add(new Object[]{entry.getAsJsonObject().get("name").getAsString(), entry.getAsJsonObject(), mirrored});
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
            assertEquals(DROWN, game.getCard(source.getSourceId()).getName());
            assertEquals(caster.getId(), source.getControllerId());
            Mode chosen = modes.get(modes.getModeId(mode + 1));
            assertTrue(modes.getAvailableModes(source, game).contains(chosen));
            return chosen;
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            Card sourceCard = game.getCard(source.getSourceId());
            if (sourceCard != null && CRYPT.equals(sourceCard.getName())) {
                assertEquals(opponent.getId(), getId());
                assertTrue(target.canTarget(getId(), source, game));
                target.addTarget(getId(), source, game);
                return target.contains(getId());
            }
            if (drownId == null || !drownId.equals(source.getSourceId())) {
                return super.chooseTarget(outcome, target, source, game);
            }
            String name = row.get("target").getAsString();
            UUID chosen = target.possibleTargets(getId(), source, game).stream()
                    .filter(id -> name.equals(game.getObject(id).getName()))
                    .findFirst().orElseThrow(AssertionError::new);
            target.addTarget(chosen, source, game);
            assertTrue(target.contains(chosen));
            return true;
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private void captureInitial(Game game, Spell leadSpell) {
        Card hand = game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> DROWN.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
        drownId = hand.getId();
        Ability printed = hand.getSpellAbility().copy();
        printed.setControllerId(caster.getId());
        List<Integer> modes = new ArrayList<Integer>();
        List<List<String>> candidates = new ArrayList<List<String>>();
        for (int i = 0; i < 2; i++) {
            Mode option = printed.getModes().get(printed.getModes().getModeId(i + 1));
            Target target = option.getTargets().get(0);
            if (target.canChoose(caster.getId(), printed, game)) modes.add(i);
            candidates.add(target.possibleTargets(caster.getId(), printed, game).stream()
                    .map(id -> game.getObject(id).getName()).sorted().collect(Collectors.toList()));
        }
        JsonObject initial = new JsonObject();
        initial.add("modes", JSON.toJsonTree(modes));
        initial.add("candidates", JSON.toJsonTree(candidates));
        initial.addProperty("mana_value", hand.getManaValue());
        if (leadSpell != null) initial.addProperty("lead_value", leadSpell.getManaValue());
        result.add("initial", initial);
    }

    private List<Integer> graveyardSizes(Game game) {
        return Arrays.asList(game.getPlayer(caster.getId()).getGraveyard().size(),
                game.getPlayer(opponent.getId()).getGraveyard().size());
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        StackObject top = game.getStack().getFirstOrNull();
        if (!result.has("initial")) {
            if (lead == null) captureInitial(game, null);
            else if (top instanceof Spell && lead.equals(top.getName())) captureInitial(game, (Spell) top);
        }
        if (!(top instanceof Spell) || !DROWN.equals(top.getName())) return;
        Spell spell = (Spell) top;
        assertEquals(drownId, spell.getSourceId());
        assertEquals(caster.getId(), spell.getControllerId());
        Modes modes = spell.getSpellAbility().getModes();
        assertEquals(1, modes.getSelectedModes().size());
        assertEquals(modes.getModeId(mode + 1), modes.getSelectedModes().get(0));
        if (!result.has("cast")) {
            List<String> targets = modes.getMode().getTargets().get(0).getTargets().stream()
                    .map(id -> game.getObject(id).getName()).collect(Collectors.toList());
            assertEquals(Arrays.asList(row.get("target").getAsString()), targets);
            JsonObject cast = new JsonObject();
            cast.addProperty("mode", mode);
            cast.add("targets", JSON.toJsonTree(targets));
            cast.addProperty("mana_paid", spell.getStackAbility().getManaCostsToPay().getPayment().count());
            cast.addProperty("stack_size", game.getStack().size());
            result.add("cast", cast);
        }
        if (!result.has("before_resolution") && (!row.has("crypt_response") ||
                game.getPlayer(opponent.getId()).getGraveyard().size() == 0)) {
            JsonObject before = new JsonObject();
            before.add("graveyard_sizes", JSON.toJsonTree(graveyardSizes(game)));
            before.addProperty("stack_size", game.getStack().size());
            result.add("before_resolution", before);
        }
    }

    private JsonObject finalState(Game game) {
        List<List<String>> battlefield = new ArrayList<List<String>>();
        List<List<String>> graveyard = new ArrayList<List<String>>();
        List<List<String>> exile = new ArrayList<List<String>>();
        List<Integer> life = new ArrayList<Integer>();
        for (TestPlayer seat : Arrays.asList(caster, opponent)) {
            UUID id = seat.getId();
            mage.players.Player player = game.getPlayer(id);
            battlefield.add(game.getBattlefield().getAllActivePermanents().stream()
                    .filter(card -> card.getOwnerId().equals(id)).map(Card::getName).sorted().collect(Collectors.toList()));
            graveyard.add(player.getGraveyard().getCards(game).stream()
                    .map(Card::getName).sorted().collect(Collectors.toList()));
            exile.add(game.getExile().getAllCards(game).stream().filter(card -> card.getOwnerId().equals(id))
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

    @Test public void drown() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = opponent;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Island");
        addCard(Zone.LIBRARY, opponent, "Swamp");
        addCard(Zone.HAND, caster, DROWN);
        addCard(Zone.HAND, opponent, "Brainstorm");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        List<TestPlayer> players = Arrays.asList(caster, opponent);
        List<String> keys = Arrays.asList("caster_permanents", "opponent_permanents");
        for (int i = 0; i < players.size(); i++) {
            TestPlayer player = players.get(i);
            String permanents = keys.get(i);
            if (row.has(permanents)) row.getAsJsonArray(permanents).forEach(card ->
                    addCard(Zone.BATTLEFIELD, player, card.getAsString()));
            int cards = row.getAsJsonArray("graveyards").get(i).getAsInt();
            for (int j = 0; j < cards; j++) addCard(Zone.GRAVEYARD, player, j % 2 == 0 ? "Forest" : "Ponder");
        }
        if (row.has("opponent_permanents")) {
            row.getAsJsonArray("opponent_permanents").forEach(card -> {
                if ("Delver of Secrets".equals(card.getAsString())) setChoice(opponent, "No");
            });
        }
        if (lead != null) {
            addCard(Zone.HAND, opponent, lead);
            addCard(Zone.BATTLEFIELD, opponent, "Mountain", Math.max(x, 1));
            if (x > 0) {
                setChoice(opponent, "X=" + x);
                castSpell(1, MAIN, opponent, lead);
            } else {
                castSpell(1, MAIN, opponent, lead, caster);
            }
        }
        if (mode >= 0) {
            if (lead == null) castSpell(1, MAIN, caster, DROWN);
            else castSpell(1, MAIN, caster, DROWN, TestPlayer.NO_TARGET, lead);
        }
        if (row.has("crypt_response")) {
            activateAbility(1, MAIN, opponent, "{T}, Sacrifice", TestPlayer.NO_TARGET, DROWN);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(result.has("initial"));
        assertEquals(mode >= 0, result.has("cast"));
        assertEquals(mode >= 0, result.has("before_resolution"));
        assertEquals(mode >= 0 ? Zone.GRAVEYARD : Zone.HAND, currentGame.getState().getZone(drownId));
        assertTrue(currentGame.getStack().isEmpty());
        result.add("final", finalState(currentGame));
        String filename = row.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.drown.output"), filename),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
