package org.mage.test.magicai;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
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
import mage.watchers.common.SpellsCastWatcher;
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
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.UUID;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiChainLightningTest extends CardTestPlayerBase {
    private static final String CHAIN = "Chain Lightning";
    private static final String BEARS = "Grizzly Bears";
    private static final String SWORDS = "Swords to Plowshares";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private final String name;
    private final JsonObject input;
    private final boolean mirrored;
    private final JsonArray payments = new JsonArray();
    private final JsonArray copies = new JsonArray();
    private final Set<UUID> seenCopies = new HashSet<>();
    private UUID actorId;
    private UUID opponentId;
    private UUID original;

    public MagicAiChainLightningTest(String name, JsonObject input, boolean mirrored) {
        this.name = name;
        this.input = input;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        byte[] bytes = Files.readAllBytes(Paths.get(System.getProperty("magicai.chainlightning.input")));
        List<Object[]> rows = new ArrayList<>();
        for (JsonElement row : JsonParser.parseString(new String(bytes, StandardCharsets.UTF_8)).getAsJsonArray()) {
            JsonObject input = row.getAsJsonObject();
            String name = input.get("name").getAsString();
            rows.add(new Object[]{name, input, false});
            rows.add(new Object[]{name, input, true});
        }
        return rows;
    }

    @Test
    public void chainLightning() throws Exception {
        TestPlayer actor = mirrored ? playerB : playerA;
        TestPlayer opponent = mirrored ? playerA : playerB;
        actorId = actor.getId();
        opponentId = opponent.getId();
        activePlayer = actor;
        skipInitShuffling();
        prepare(actor, input.getAsJsonArray("actor"));
        prepare(opponent, input.getAsJsonArray("opponent"));

        if (name.equals("illegal-original") || name.equals("lethal-permanent")) {
            castSpell(1, MAIN, actor, CHAIN, BEARS);
        } else {
            castSpell(1, MAIN, actor, CHAIN, opponent);
        }
        if (name.equals("illegal-original")) {
            castSpell(1, MAIN, opponent, SWORDS, BEARS, CHAIN, StackClause.WHILE_ON_STACK);
        }
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        Game game = currentGame;
        assertNotNull("original cast checkpoint", original);
        SpellsCastWatcher watcher = game.getState().getWatcher(SpellsCastWatcher.class);
        assertEquals(1L, watcher.getSpellsCastThisTurn(actorId).stream().filter(s -> CHAIN.equals(s.getName())).count());
        assertEquals(0L, watcher.getSpellsCastThisTurn(opponentId).stream().filter(s -> CHAIN.equals(s.getName())).count());

        JsonObject result = new JsonObject();
        result.add("payments", payments);
        result.add("copies", copies);
        JsonObject end = new JsonObject();
        end.add("life", life(game));
        JsonArray mana = new JsonArray();
        mana.add(tappedMountains(game, actorId));
        mana.add(tappedMountains(game, opponentId));
        end.add("tapped_mountains", mana);
        end.addProperty("original_graveyard", graveyard(game, actorId, CHAIN) + graveyard(game, opponentId, CHAIN));
        end.addProperty("bear_graveyard", graveyard(game, opponentId, BEARS));
        end.addProperty("bear_exile", game.getExile().getCardsOwned(game, opponentId).stream()
                .filter(card -> BEARS.equals(card.getName()) && game.getState().getZone(card.getId()) == Zone.EXILED).count());
        end.addProperty("stack_size", game.getStack().size());
        result.add("final", end);
        Files.write(Paths.get(System.getProperty("magicai.chainlightning.output"),
                name + (mirrored ? "-Two.json" : "-One.json")), result.toString().getBytes(StandardCharsets.UTF_8));
    }

    private void prepare(TestPlayer player, JsonArray objects) {
        removeAllCardsFromLibrary(player);
        for (JsonElement entry : objects) {
            JsonObject object = entry.getAsJsonObject();
            int count = object.has("count") ? object.get("count").getAsInt() : 1;
            Zone zone = Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT));
            addCard(zone, player, object.get("card").getAsString(), count);
        }
    }

    private String side(UUID player) {
        assertTrue(actorId.equals(player) || opponentId.equals(player));
        return actorId.equals(player) ? "actor" : "opponent";
    }

    private JsonArray life(Game game) {
        JsonArray life = new JsonArray();
        life.add(game.getPlayer(actorId).getLife());
        life.add(game.getPlayer(opponentId).getLife());
        return life;
    }

    private static long graveyard(Game game, UUID player, String name) {
        return game.getPlayer(player).getGraveyard().getCards(game).stream()
                .filter(card -> name.equals(card.getName())).count();
    }

    private static long tappedMountains(Game game, UUID player) {
        return game.getBattlefield().getAllActivePermanents(player).stream()
                .filter(card -> "Mountain".equals(card.getName()) && card.isTapped()).count();
    }

    private void capture(Game game) {
        for (mage.game.stack.StackObject item : game.getStack()) {
            if (!(item instanceof Spell) || !CHAIN.equals(item.getName())) {
                continue;
            }
            Spell spell = (Spell) item;
            if (!spell.isCopy() && original == null) {
                assertEquals(actorId, spell.getControllerId());
                assertEquals(1, spell.getManaValue());
                assertTrue(spell.getCard().getCardType(game).contains(CardType.SORCERY));
                assertTrue(spell.getCard().getColor(game).isRed());
                assertEquals(1L, tappedMountains(game, actorId));
                original = spell.getCard().getId();
            }
            if (spell.isCopy() && game.getStack().size() == 1 && seenCopies.add(spell.getId())) {
                assertNotNull(original);
                assertNotEquals(original, spell.getCard().getId());
                assertEquals(spell.getControllerId(), spell.getCard().getOwnerId());
                assertEquals(1L, graveyard(game, actorId, CHAIN));
                JsonObject row = new JsonObject();
                row.addProperty("controller", side(spell.getControllerId()));
                UUID chosen = spell.getSpellAbility().getFirstTarget();
                // The lethal target can have left by this priority checkpoint.
                row.addProperty("target", game.getPlayer(chosen) == null
                        ? game.getCard(chosen).getName() : side(chosen));
                row.add("life", life(game));
                copies.add(row);
            }
        }
    }

    @Override
    protected TestPlayer createNewPlayer(String playerName, RangeOfInfluence range) {
        return new ScriptedPlayer(playerName, range, this);
    }

    private static final class ScriptedPlayer extends TestPlayer {
        private final MagicAiChainLightningTest trace;
        private boolean choosingCopyTarget;

        ScriptedPlayer(String name, RangeOfInfluence range, MagicAiChainLightningTest trace) {
            super(new TestComputerPlayer(name, range));
            this.trace = trace;
        }

        private ScriptedPlayer(ScriptedPlayer source) {
            super(source);
            this.trace = source.trace;
            this.choosingCopyTarget = source.choosingCopyTarget;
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

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if ("Pay {R}{R} to copy the spell?".equals(message)) {
                assertNotNull(game.getStack().getSpell(source.getSourceId()));
                assertEquals(CHAIN, game.getStack().getSpell(source.getSourceId()).getName());
                JsonObject row = new JsonObject();
                row.addProperty("payer", trace.side(getId()));
                row.add("life", trace.life(game));
                Permanent permanent = game.getPermanent(source.getFirstTarget());
                if (permanent == null) {
                    assertNotNull(game.getPlayer(source.getFirstTarget()));
                    row.add("damage_on_target", JsonNull.INSTANCE);
                } else {
                    assertEquals(getId(), permanent.getControllerId());
                    row.addProperty("damage_on_target", permanent.getDamage());
                }
                int index = trace.payments.size();
                trace.payments.add(row);
                return trace.name.equals("lethal-permanent") || (trace.name.equals("chain") && index < 2)
                        || (trace.name.equals("decline") && "corrected".equals(System.getProperty("magicai.chainlightning.mode")));
            }
            if ("Copy the spell?".equals(message) && outcome == Outcome.Copy
                    && game.getStack().getSpell(source.getSourceId()) != null
                    && CHAIN.equals(game.getStack().getSpell(source.getSourceId()).getName())) {
                return !trace.name.equals("decline");
            }
            if (message != null && message.startsWith("Change this ") && source.getSourceObject(game) != null
                    && CHAIN.equals(source.getSourceObject(game).getName())) {
                assertEquals(getId(), source.getControllerId());
                choosingCopyTarget = trace.name.equals("chain");
                return choosingCopyTarget;
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            if (choosingCopyTarget) {
                choosingCopyTarget = false;
                UUID chosen = trace.actorId.equals(getId()) ? trace.opponentId : trace.actorId;
                assertTrue(target.possibleTargets(getId(), source, game).contains(chosen));
                target.addTarget(chosen, source, game);
                return true;
            }
            return super.chooseTarget(outcome, target, source, game);
        }
    }
}
