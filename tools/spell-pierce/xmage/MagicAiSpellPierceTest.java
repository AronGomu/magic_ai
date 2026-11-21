package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.events.GameEvent;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.players.Player;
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
public class MagicAiSpellPierceTest extends CardTestPlayerBase {
    private static final Gson JSON = new Gson();
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String PIERCE = "Spell Pierce";
    private static final String BOLT = "Lightning Bolt";
    private static final String VEIL = "Veil of Summer";

    private final String name;
    private final String targetName;
    private final boolean pay;
    private final boolean veil;
    private final boolean mirrored;
    private final JsonObject trace = new JsonObject();
    private UUID caster;
    private UUID payer;
    private UUID targetId;

    public MagicAiSpellPierceTest(String name, JsonObject input, boolean mirrored) {
        this.name = name;
        this.targetName = input.get("target").getAsString();
        this.pay = input.get("pay").getAsBoolean();
        this.veil = input.has("veil") && input.get("veil").getAsBoolean();
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        String json = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.spell-pierce.input"))),
                StandardCharsets.UTF_8);
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement entry : JsonParser.parseString(json).getAsJsonArray()) {
            JsonObject input = entry.getAsJsonObject();
            for (boolean seat : new boolean[]{false, true}) {
                rows.add(new Object[]{input.get("name").getAsString(), input, seat});
            }
        }
        return rows;
    }

    private static List<String> graveyard(Player player, Game game) {
        return player.getGraveyard().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
    }

    private long tappedIslands(Game game) {
        return game.getBattlefield().getAllActivePermanents(payer).stream()
                .filter(card -> card.getName().equals("Island")).filter(Permanent::isTapped).count();
    }

    private void capture(Game game) {
        if (caster == null || game.getTurnNum() != 1 || game.getStep().getType() != MAIN) return;
        Spell pierce = game.getStack().stream().filter(s -> PIERCE.equals(s.getName()))
                .map(Spell.class::cast).findFirst().orElse(null);
        if (pierce != null && !trace.has("cast")) {
            assertEquals(caster, pierce.getControllerId());
            targetId = pierce.getSpellAbility().getFirstTarget();
            Spell target = game.getStack().getSpell(targetId);
            assertEquals(payer, target.getControllerId());
            JsonObject cast = new JsonObject();
            cast.addProperty("target", target.getName());
            cast.addProperty("mana_value", pierce.getManaValue());
            cast.addProperty("mana_paid", pierce.getSpellAbility().getManaCostsToPay().getPayment().count());
            trace.add("cast", cast);
        }
        if (pierce == null && trace.has("tax") && !trace.has("after_tax")) {
            boolean survives = game.getStack().getSpell(targetId) != null;
            assertEquals(pay || veil, survives);
            assertEquals(pay ? 2L : 0L, tappedIslands(game));
            assertEquals(0, game.getPlayer(payer).getManaPool().getMana().count());
            JsonObject after = new JsonObject();
            after.addProperty("target_survived", survives);
            after.addProperty("tax_sources_tapped", tappedIslands(game));
            trace.add("after_tax", after);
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

        @Override public boolean chooseUse(Outcome outcome, String message, String second,
                                           String yes, String no, Ability source, Game game) {
            if (source != null && game.getObject(source) != null
                    && PIERCE.equals(game.getObject(source).getName()) && message.equals("Pay {2}?")) {
                assertFalse(trace.has("tax"));
                assertEquals(payer, getId());
                assertEquals(caster, source.getControllerId());
                Spell target = game.getStack().getSpell(source.getFirstTarget());
                assertEquals(payer, target.getControllerId());
                assertEquals(targetName, target.getName());
                assertEquals(0, tappedIslands(game));
                assertEquals(0, game.getPlayer(payer).getManaPool().getMana().count());
                GameEvent counter = GameEvent.getEvent(GameEvent.EventType.COUNTER, target.getId(), source, payer);
                boolean protectedTarget = game.getContinuousEffects()
                        .preventedByRuleModification(counter, source, game, true);
                assertEquals(veil, protectedTarget);
                JsonObject tax = new JsonObject();
                tax.addProperty("payer", "target controller");
                tax.addProperty("target", target.getName());
                tax.addProperty("generic", 2);
                tax.addProperty("protected", protectedTarget);
                tax.addProperty("paid", pay);
                trace.add("tax", tax);
                return pay;
            }
            return super.chooseUse(outcome, message, second, yes, no, source, game);
        }
    }

    @Test
    public void spellPierce() throws Exception {
        TestPlayer a = mirrored ? playerB : playerA;
        TestPlayer b = mirrored ? playerA : playerB;
        activePlayer = b;
        caster = a.getId();
        payer = b.getId();
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Ponder");
        addCard(Zone.LIBRARY, b, "Ponder");
        addCard(Zone.HAND, b, "Ponder");
        addCard(Zone.BATTLEFIELD, a, "Island");
        addCard(Zone.BATTLEFIELD, b, "Island", 2);
        addCard(Zone.HAND, a, PIERCE);
        addCard(Zone.HAND, b, targetName);
        if (BOLT.equals(targetName)) {
            addCard(Zone.BATTLEFIELD, b, "Mountain");
            castSpell(1, MAIN, b, BOLT, a);
        } else {
            castSpell(1, MAIN, b, targetName);
        }
        castSpell(1, MAIN, a, PIERCE, targetName, targetName);
        if (veil) {
            addCard(Zone.HAND, b, VEIL);
            addCard(Zone.BATTLEFIELD, b, "Forest");
            castSpell(1, MAIN, b, VEIL, TestPlayer.NO_TARGET, PIERCE);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTrue(trace.has("cast"));
        assertTrue(trace.has("tax"));
        assertTrue(trace.has("after_tax"));
        Game game = currentGame;
        Player casterEnd = game.getPlayer(caster);
        Player payerEnd = game.getPlayer(payer);
        assertTrue(game.getStack().isEmpty());
        JsonObject end = new JsonObject();
        end.add("life", JSON.toJsonTree(Arrays.asList(casterEnd.getLife(), payerEnd.getLife())));
        end.add("graveyard", JSON.toJsonTree(Arrays.asList(graveyard(casterEnd, game), graveyard(payerEnd, game))));
        end.addProperty("stack_size", game.getStack().size());
        trace.add("final", end);
        Files.write(Paths.get(System.getProperty("magicai.spell-pierce.output"),
                name + (mirrored ? "-Two.json" : "-One.json")),
                JSON.toJson(trace).getBytes(StandardCharsets.UTF_8));
    }
}
