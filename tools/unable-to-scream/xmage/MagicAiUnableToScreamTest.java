package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.ObjectColor;
import mage.abilities.SpellAbility;
import mage.abilities.keyword.FlyingAbility;
import mage.abilities.keyword.LifelinkAbility;
import mage.cards.Card;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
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
public class MagicAiUnableToScreamTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String AURA = "Unable to Scream";
    private static final String BEARS = "Grizzly Bears";
    private static final String VAMPIRE = "Child of Night";
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject result = new JsonObject();
    private TestPlayer caster;
    private TestPlayer opponent;
    private UUID auraId;
    private UUID targetId;
    private int handStamp;
    private int stackStamp;
    private int targetStamp;

    public MagicAiUnableToScreamTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
                System.getProperty("magicai.unable-to-scream.input"))), StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        JsonParser.parseString(input).getAsJsonArray().forEach(entry -> {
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
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    private boolean variant(String name) {
        return window.get("case").getAsString().equals(name);
    }

    private String targetName() {
        return window.get("target").getAsString();
    }

    private List<String> graveyard(Game game, TestPlayer seat) {
        return game.getPlayer(seat.getId()).getGraveyard().getCards(game).stream()
                .map(Card::getName).sorted().collect(Collectors.toList());
    }

    private JsonObject board(Game game) {
        JsonObject state = new JsonObject();
        Permanent subject = game.getPermanent(targetId);
        if (subject == null) {
            assertNotEquals(targetStamp, game.getState().getZoneChangeCounter(targetId));
            state.add("subject", JsonNull.INSTANCE);
        } else {
            assertEquals(targetStamp, subject.getZoneChangeCounter(game));
            JsonObject value = new JsonObject();
            value.addProperty("artifact", subject.getCardType(game).contains(CardType.ARTIFACT));
            value.addProperty("creature", subject.getCardType(game).contains(CardType.CREATURE));
            value.addProperty("legendary", subject.isLegendary(game));
            List<String> colors = new ArrayList<>();
            ObjectColor color = subject.getColor(game);
            if (color.isWhite()) colors.add("White");
            if (color.isBlue()) colors.add("Blue");
            if (color.isBlack()) colors.add("Black");
            if (color.isRed()) colors.add("Red");
            if (color.isGreen()) colors.add("Green");
            value.add("colors", JSON.toJsonTree(colors));
            value.add("subtypes", JSON.toJsonTree(subject.getSubtype(game).stream().map(SubType::toString)
                    .sorted().collect(Collectors.toList())));
            value.add("stats", JSON.toJsonTree(Arrays.asList(subject.getPower().getValue(), subject.getToughness().getValue())));
            value.addProperty("flying", subject.hasAbility(FlyingAbility.getInstance(), game));
            value.addProperty("lifelink", subject.hasAbility(LifelinkAbility.getInstance(), game));
            state.add("subject", value);
        }
        Permanent attached = game.getPermanent(auraId);
        if (attached == null) {
            state.add("attached_to", JsonNull.INSTANCE);
        } else {
            assertEquals(targetId, attached.getAttachedTo());
            state.addProperty("attached_to", game.getPermanent(attached.getAttachedTo()).getName());
        }
        state.add("graveyard", JSON.toJsonTree(Arrays.asList(graveyard(game, caster), graveyard(game, opponent))));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    private Card inHand(Game game, String name) {
        return game.getPlayer(caster.getId()).getHand().getCards(game).stream()
                .filter(card -> name.equals(card.getName())).findFirst().orElseThrow(AssertionError::new);
    }

    private List<String> candidates(Game game, Card card) {
        SpellAbility ability = card.getSpellAbility().copy();
        ability.setControllerId(caster.getId());
        return ability.getTargets().get(0).possibleTargets(caster.getId(), ability, game).stream()
                .map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList());
    }

    private void capture(Game game) {
        if (game.getTurnNum() != 1 || game.getTurnStepType() != MAIN) return;
        if (!result.has("initial")) {
            Card aura = inHand(game, AURA);
            auraId = aura.getId();
            handStamp = aura.getZoneChangeCounter(game);
            Permanent target = game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p -> targetName().equals(p.getName())).findFirst().orElseThrow(AssertionError::new);
            targetId = target.getId();
            targetStamp = target.getZoneChangeCounter(game);
            result.add("initial_targets", JSON.toJsonTree(candidates(game, aura)));
            result.add("initial", board(game));
            if (variant("artifact")) assertFalse(candidates(game, inHand(game, "Smelt")).contains(targetName()));
        }
        if (game.getStack().isEmpty()) {
            long jumps = variant("layers") ? graveyard(game, caster).stream().filter("Jump"::equals).count() : 0;
            if (jumps == 1 && !result.has("before_aura")) result.add("before_aura", board(game));
            if (game.getPermanent(auraId) != null && !result.has("attached")) {
                assertTrue(result.has("cast"));
                assertNotEquals(stackStamp, game.getState().getZoneChangeCounter(auraId));
                result.add("attached", board(game));
                if (variant("artifact")) assertEquals(Arrays.asList(targetName()), candidates(game, inHand(game, "Smelt")));
            }
            if (jumps == 2 && !result.has("later_grant")) result.add("later_grant", board(game));
            return;
        }
        if (!(game.getStack().getFirstOrNull() instanceof Spell)) return;
        Spell top = (Spell) game.getStack().getFirstOrNull();
        if (!auraId.equals(top.getSourceId())) return;
        if (!result.has("cast")) {
            assertEquals(caster.getId(), top.getControllerId());
            stackStamp = game.getState().getZoneChangeCounter(auraId);
            assertNotEquals(handStamp, stackStamp);
            assertEquals(targetId, top.getSpellAbility().getTargets().get(0).getFirstTarget());
            Permanent subject = game.getPermanent(targetId);
            JsonObject announced = new JsonObject();
            announced.addProperty("target", subject.getName());
            announced.addProperty("controller", caster.getId().equals(subject.getControllerId()) ? "caster" : "opponent");
            announced.addProperty("mana_value", top.getManaValue());
            announced.addProperty("mana_paid", top.getStackAbility().getManaCostsToPay().getPayment().count());
            announced.addProperty("stack_size", game.getStack().size());
            result.add("cast", announced);
        } else if (variant("response") && !result.has("after_response")
                && game.getState().getZone(targetId) == Zone.GRAVEYARD) {
            result.add("after_response", board(game));
        }
    }

    @Test public void unableToScream() throws Exception {
        caster = mirrored ? playerB : playerA;
        opponent = mirrored ? playerA : playerB;
        activePlayer = caster;
        skipInitShuffling();
        removeAllCardsFromLibrary(caster);
        removeAllCardsFromLibrary(opponent);
        addCard(Zone.LIBRARY, caster, "Swamp");
        addCard(Zone.LIBRARY, opponent, "Plains");
        addCard(Zone.HAND, caster, AURA);
        addCard(Zone.BATTLEFIELD, caster, "Island");
        boolean friendly = variant("friendly");
        addCard(Zone.BATTLEFIELD, friendly ? caster : opponent, targetName());
        addCard(Zone.BATTLEFIELD, friendly ? opponent : caster, friendly ? VAMPIRE : BEARS);
        if (variant("layers")) {
            for (String land : Arrays.asList("Forest", "Snow-Covered Island", "Volcanic Island", "Plains", "Mountain")) {
                addCard(Zone.BATTLEFIELD, caster, land);
            }
            addCard(Zone.HAND, caster, "Giant Growth");
            addCard(Zone.HAND, caster, "Jump", 2);
            addCard(Zone.HAND, caster, "Disenchant");
            castSpell(1, MAIN, caster, "Giant Growth", targetName(), true);
            castSpell(1, MAIN, caster, "Jump", targetName(), true);
        }
        castSpell(1, MAIN, caster, AURA, targetName(), true);
        if (variant("layers")) {
            castSpell(1, MAIN, caster, "Jump", targetName(), true);
            castSpell(1, MAIN, caster, "Disenchant", AURA, true);
        }
        if (variant("artifact")) {
            addCard(Zone.HAND, caster, "Smelt");
            addCard(Zone.BATTLEFIELD, caster, "Mountain");
            castSpell(1, MAIN, caster, "Smelt", targetName(), true);
        }
        if (variant("response")) {
            addCard(Zone.HAND, opponent, "Lightning Bolt");
            addCard(Zone.BATTLEFIELD, opponent, "Mountain");
            castSpell(1, MAIN, opponent, "Lightning Bolt", targetName(), AURA);
        }
        if (friendly) {
            addCard(Zone.HAND, caster, "Ovinize");
            addCard(Zone.BATTLEFIELD, caster, "Snow-Covered Island");
            addCard(Zone.BATTLEFIELD, caster, "Plains");
            castSpell(1, MAIN, caster, "Ovinize", targetName(), true);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(result.has("cast"));
        assertEquals(!variant("response"), result.has("attached"));
        assertEquals(variant("response"), result.has("after_response"));
        assertTrue(currentGame.getStack().isEmpty());
        assertNotEquals(stackStamp, currentGame.getState().getZoneChangeCounter(auraId));
        result.add("final", board(currentGame));
        String name = window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json");
        Files.write(Paths.get(System.getProperty("magicai.unable-to-scream.output"), name),
                JSON.toJson(result).getBytes(StandardCharsets.UTF_8));
    }
}
