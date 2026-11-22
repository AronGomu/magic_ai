package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.ability.AbilityKey;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CounterEnumType;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.apache.commons.lang3.tuple.ImmutablePair;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

/** Prepared phases with native costs, targeting, continuous layers and combat. */
public class MagicAiKaitoTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.kaito.";
    private static final String KAITO = "Kaito, Bane of Nightmares";
    private static final String BEARS = "Grizzly Bears";
    private static final String WALKER = "Chandra, Chill of Compliance";

    @DataProvider public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Files.readString(Path.of(System.getProperty(IO + "input")));
        JsonParser.parseString(input).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) {
                rows.add(new Object[]{window.getAsJsonObject().get("name").getAsString(), seat});
            }
        });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void play(Player actor, SpellAbility ability, GameEntity target) {
        var game = actor.getGame();
        game.getPhaseHandler().setPriority(actor);
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, target == null ? null : sa -> {
            assertTrue(sa.canTarget(target), target.toString());
            sa.getTargets().add(target);
        }), ability.toString());
        settle(game);
    }

    private static void resolve(Game game) {
        assertEquals(game.getStack().size(), 1);
        game.getStack().resolveStack();
        settle(game);
    }

    private static void damage(Combat combat, Game game, Player a) {
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DAMAGE, a, false, 1);
        assertTrue(combat.assignCombatDamage(false));
        combat.dealAssignedDamage();
        settle(game);
    }

    private static List<String> cards(Player player, ZoneType zone) {
        return player.getCardsIn(zone).stream().map(Card::getName).sorted().toList();
    }

    private static JsonObject state(Player a, Player b, Card kaito, Card target) {
        var game = a.getGame();
        kaito = game.getCardState(kaito);
        var row = new JsonObject();
        row.add("life", JSON.toJsonTree(List.of(a.getLife(), b.getLife())));
        row.add("library", JSON.toJsonTree(List.of(a.getCardsIn(ZoneType.Library).size(),
                b.getCardsIn(ZoneType.Library).size())));
        row.add("hand", JSON.toJsonTree(List.of(cards(a, ZoneType.Hand), cards(b, ZoneType.Hand))));
        row.add("graveyard", JSON.toJsonTree(cards(a, ZoneType.Graveyard)));
        row.addProperty("emblems", a.getCardsIn(ZoneType.Command).stream().filter(Card::isEmblem).count());
        row.addProperty("stack", game.getStack().size());
        JsonObject permanent = null;
        if (kaito.isInPlay()) {
            permanent = new JsonObject();
            permanent.add("stats", JSON.toJsonTree(kaito.isCreature()
                    ? List.of(kaito.getNetPower(), kaito.getNetToughness()) : null));
            permanent.addProperty("creature", kaito.isCreature());
            permanent.addProperty("walker", kaito.isPlaneswalker());
            permanent.addProperty("ninja", kaito.getType().hasSubtype("Ninja"));
            permanent.addProperty("hexproof", kaito.hasKeyword("Hexproof"));
            permanent.addProperty("loyalty", kaito.getCounters(CounterEnumType.LOYALTY));
            permanent.addProperty("tapped", kaito.isTapped());
            permanent.addProperty("attacking", game.getCombat() != null && game.getCombat().isAttacking(kaito));
        }
        row.add("kaito", permanent);
        JsonObject targetState = null;
        if (target != null) {
            target = game.getCardState(target);
            if (target.isInPlay()) {
                targetState = new JsonObject();
                targetState.addProperty("loyalty", target.getCounters(CounterEnumType.LOYALTY));
                targetState.addProperty("stun", target.getCounters(CounterEnumType.STUN));
                targetState.addProperty("tapped", target.isTapped());
            }
        }
        row.add("target", targetState);
        return row;
    }

    private void combatWindow(String name, Player a, Player b, Card kaito, JsonObject trace) {
        var game = a.getGame();
        var bears = addCard(BEARS, a);
        var target = name.equals("ninjutsu-planeswalker")
                ? game.getAction().moveToPlay(addCardToZone(WALKER, b, ZoneType.Hand), null, AbilityKey.newMap())
                : null;
        boolean late = name.equals("ninjutsu-late");
        for (String land : List.of("Island", "Swamp", "Mountain")) addCard(land, a);
        addCardToZone("Ponder", a, ZoneType.Hand);

        var ability = kaito.getSpellAbilities().stream().filter(SpellAbility::isNinjutsu)
                .findFirst().orElseThrow();
        ability.setActivatingPlayer(a);
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS, a, 1);
        var combat = new Combat(a);
        game.getPhaseHandler().setCombat(combat);
        bears.setSickness(false);
        settle(game);
        GameEntity destination = target == null ? b : target;
        assertTrue(CombatUtil.canAttack(bears, destination));
        combat.addAttacker(bears, destination);
        bears.tap(true, null, null);
        CombatUtil.checkDeclaredAttacker(game, bears, combat, true);
        assertFalse(ability.canPlay());
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_BLOCKERS, a, false, 1);
        combat.orderBlockersForDamageAssignment();
        combat.orderAttackersForDamageAssignment();
        combat.fireTriggersForUnblockedAttackers(game);
        if (late) damage(combat, game, a);
        settle(game);
        trace.add("before", state(a, b, kaito, target));
        play(a, ability, null);
        assertTrue(game.getStack().peekAbility().isNinjutsu());
        assertEquals(cards(a, ZoneType.Hand), List.of(BEARS, KAITO, "Ponder"));
        trace.add("announced", state(a, b, kaito, target));
        resolve(game);
        var entered = game.getCardState(kaito);
        assertSame(combat.getDefenderByAttacker(entered), destination);
        assertTrue(entered.isTapped() && combat.isAttacking(entered));
        trace.add("after", state(a, b, kaito, target));
        if (!late) damage(combat, game, a);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN2, a, 1);
        settle(game);
        trace.add("later", state(a, b, kaito, target));
    }

    private void loyaltyWindow(String name, Player a, Player b, Card kaito, JsonObject trace) {
        var game = a.getGame();
        var petal = addCard("Lotus Petal", b);
        var target = name.equals("stun") ? addCard(BEARS, b) : null;
        var api = switch (name) {
            case "emblem" -> ApiType.Effect;
            case "surveil-loss", "surveil-no-loss" -> ApiType.Surveil;
            case "stun" -> ApiType.Tap;
            default -> throw new IllegalArgumentException(name);
        };
        if (name.equals("surveil-loss")) {
            addCard("Mountain", a);
            var bolt = addCardToZone("Lightning Bolt", a, ZoneType.Hand).getFirstSpellAbility();
            play(a, bolt, b);
            resolve(game);
        }
        if (api == ApiType.Surveil) {
            a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
                @Override public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection cards) {
                    assertEquals(cards.stream().map(Card::getName).toList(), List.of("Swamp", "Island"));
                    return new ImmutablePair<>(new CardCollection(cards.get(1)), new CardCollection(cards.get(0)));
                }
            });
        }
        settle(game);
        var ability = kaito.getSpellAbilities().stream()
                .filter(sa -> sa.isPwAbility() && sa.getApi() == api).findFirst().orElseThrow();
        if (api == ApiType.Tap) {
            ability.setActivatingPlayer(a);
            assertFalse(ability.canTarget(petal));
        }
        trace.add("before", state(a, b, kaito, target));
        play(a, ability, target);
        trace.add("announced", state(a, b, kaito, target));
        resolve(game);
        trace.add("after", state(a, b, kaito, target));
        game.onCleanupPhase();
        game.getPhaseHandler().devModeSet(PhaseType.UNTAP, b, 2);
        game.getUntap().executeAt();
        settle(game);
        trace.add("later", state(a, b, kaito, target));
    }

    @Test(dataProvider = "windows") public void kaito(String name, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a, 1);
        int index = 0;
        for (String land : List.of("Swamp", "Island", "Forest", "Island", "Island")) {
            var card = addCardToZone(land, a, ZoneType.Library);
            a.getZone(ZoneType.Library).reorder(card, index++);
            addCardToZone("Island", b, ZoneType.Library);
        }
        var kaito = addCardToZone(KAITO, a, ZoneType.Hand);
        var trace = new JsonObject();
        if (name.startsWith("ninjutsu")) {
            combatWindow(name, a, b, kaito, trace);
        } else {
            kaito = game.getAction().moveToPlay(kaito, null, AbilityKey.newMap());
            loyaltyWindow(name, a, b, kaito, trace);
        }
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
