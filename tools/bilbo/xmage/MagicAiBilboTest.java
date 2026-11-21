package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.abilities.effects.common.ExileAdventureSpellEffect;
import mage.cards.Card;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.game.ExileZone;
import mage.players.Player;
import mage.players.PlayerImpl;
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
import java.util.List;
import java.util.Map;
import java.util.UUID;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiBilboTest extends CardTestPlayerBase {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String BILBO = "Bilbo, Thief in the Night";
    private static final String ADVENTURER = "Brazen Borrower";
    private static final String ADVENTURE = "Petty Theft";
    private static final PhaseStep ATTACK = PhaseStep.DECLARE_ATTACKERS;
    private final JsonObject window;
    private final boolean mirrored;
    private final JsonObject trace = new JsonObject();
    private TestPlayer a;
    private TestPlayer b;
    private String cardName;

    public MagicAiBilboTest(String name, JsonObject window, boolean mirrored) {
        this.window = window;
        this.mirrored = mirrored;
    }

    @Parameterized.Parameters(name = "{0}, mirrored={2}")
    public static List<Object[]> windows() throws Exception {
        List<Object[]> rows = new ArrayList<Object[]>();
        String input = new String(Files.readAllBytes(Paths.get(System.getProperty("magicai.bilbo.input"))),
                StandardCharsets.UTF_8);
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            JsonObject window = row.getAsJsonObject();
            for (boolean seat : new boolean[]{false, true}) {
                rows.add(new Object[]{window.get("name").getAsString(), window, seat});
            }
        });
        return rows;
    }

    private String zone(Game game, Player player, String name) {
        if (game.getStack().stream().anyMatch(o -> o.getControllerId().equals(player.getId())
                && !(o instanceof StackAbility) && (o.getName().equals(name)
                || (name.equals(ADVENTURER) && o.getName().equals(ADVENTURE))))) return "Stack";
        if (game.getBattlefield().getAllActivePermanents().stream().anyMatch(o ->
                o.getOwnerId().equals(player.getId()) && o.getName().equals(name))) return "Battlefield";
        if (player.getHand().getCards(game).stream().anyMatch(o -> o.getName().equals(name))) return "Hand";
        if (player.getGraveyard().getCards(game).stream().anyMatch(o -> o.getName().equals(name))) return "Graveyard";
        if (game.getExile().getAllCards(game).stream().anyMatch(o ->
                o.getOwnerId().equals(player.getId()) && o.getName().equals(name))) return "Exile";
        return null;
    }

    private JsonObject state(Game game) {
        Player actor = game.getPlayer(a.getId());
        Player other = game.getPlayer(b.getId());
        JsonObject result = new JsonObject();
        result.addProperty("bilbo_zone", zone(game, actor, BILBO));
        result.addProperty("card_zone", zone(game, actor, cardName));
        result.addProperty("target_zone", zone(game, other, "Grizzly Bears"));
        result.addProperty("stack", game.getStack().size());
        String land = window.has("land") ? window.get("land").getAsString() : "";
        result.addProperty("tapped_lands", game.getBattlefield().getAllActivePermanents().stream()
                .filter(o -> o.getControllerId().equals(a.getId()) && o.isTapped() && o.getName().equals(land)).count());
        result.addProperty("opponent_life", other.getLife());
        ExileZone adventureZone = game.getExile().getExileZone(ExileAdventureSpellEffect.adventureExileId(a.getId(), game));
        result.addProperty("adventure_permission", adventureZone != null && adventureZone.getCards(game).stream()
                .anyMatch(card -> card.getName().equals(cardName)));
        return result;
    }

    private class Observer extends TestPlayer {
        Observer(String name, RangeOfInfluence range) { super(new TestComputerPlayer(name, range)); }
        Observer(Observer other) { super(other); }
        @Override public TestPlayer copy() { return new Observer(this); }

        @Override public boolean priority(Game game) {
            if (game.getTurnNum() == 1 && game.getTurnStepType() == ATTACK) {
                StackObject top = game.getStack().getFirstOrNull();
                if (!trace.has("declared") && top instanceof StackAbility) {
                    Card source = game.getCard(top.getSourceId());
                    if (source != null && source.getName().equals(BILBO)) trace.add("declared", state(game));
                } else if (trace.has("declared") && !trace.has("cast") && top != null
                        && (top.getName().equals(cardName) || top.getName().equals(ADVENTURE))) {
                    trace.add("cast", state(game));
                }
            }
            return super.priority(game);
        }

        @Override public boolean chooseUse(Outcome outcome, String message, Ability source, Game game) {
            if (message.startsWith("Cast an artifact, instant, or sorcery spell from your graveyard?")) {
                assertEquals(a.getId(), getId());
                return !window.has("decline");
            }
            return super.chooseUse(outcome, message, source, game);
        }

        @Override public SpellAbility chooseAbilityForCast(Card card, Game game, boolean noMana) {
            if (getId().equals(a.getId()) && game.getTurnStepType() == ATTACK
                    && card.getName().equals(cardName)) {
                Map<UUID, SpellAbility> candidates = PlayerImpl.getCastableSpellAbilities(game, getId(), card,
                        game.getState().getZone(card.getId()), noMana);
                if (cardName.equals(ADVENTURER)) {
                    return candidates.values().stream().filter(sa -> sa.toString().contains(ADVENTURE))
                            .findFirst().orElse(null);
                }
                return candidates.values().stream().findFirst().orElse(null);
            }
            return super.chooseAbilityForCast(card, game, noMana);
        }
    }

    @Override protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Observer(name, range);
    }

    @Test public void bilbo() throws Exception {
        a = mirrored ? playerB : playerA;
        b = mirrored ? playerA : playerB;
        activePlayer = a;
        cardName = window.get("card").getAsString();
        boolean adventure = cardName.equals(ADVENTURER);
        skipInitShuffling();
        removeAllCardsFromLibrary(a);
        removeAllCardsFromLibrary(b);
        addCard(Zone.LIBRARY, a, "Forest", 8);
        addCard(Zone.LIBRARY, b, "Forest", 8);
        addCard(Zone.BATTLEFIELD, a, BILBO);
        addCard(Zone.GRAVEYARD, a, cardName);
        if (window.has("land")) addCard(Zone.BATTLEFIELD, a, window.get("land").getAsString());
        if (window.has("cage")) addCard(Zone.BATTLEFIELD, b, "Grafdigger's Cage");
        if (cardName.equals("Pyroclasm") || adventure) addCard(Zone.BATTLEFIELD, b, "Grizzly Bears");

        attack(1, a, BILBO);
        // The pinned Bilbo filter checks graveyard card types before it presents
        // an optional choice. Retain the unmodified engine's Adventure result.
        if (!adventure && !window.has("decline")) {
            setChoice(a, cardName);
            if (cardName.equals("Lightning Bolt") && !window.has("cage")) addTarget(a, b);
        }
        if (window.has("counter") && !adventure) {
            addCard(Zone.HAND, b, "Counterspell");
            addCard(Zone.BATTLEFIELD, b, "Island", 2);
            castSpell(1, ATTACK, b, "Counterspell", cardName, cardName);
        }
        setStopAt(1, PhaseStep.DECLARE_BLOCKERS);
        setStrictChooseMode(true);
        execute();
        assertTrue(trace.has("declared"));
        trace.add("final", state(currentGame));
        Files.write(Paths.get(System.getProperty("magicai.bilbo.output"),
                window.get("name").getAsString() + (mirrored ? "-Two.json" : "-One.json")),
                trace.toString().getBytes(StandardCharsets.UTF_8));
    }
}
