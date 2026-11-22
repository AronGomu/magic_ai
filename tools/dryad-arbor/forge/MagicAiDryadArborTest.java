package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.CardType.Supertype;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiDryadArborTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String IO = "magicai.arbor.";

    @DataProvider
    public Object[][] seats() throws Exception {
        var input = JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonObject();
        return new Object[][] {{input, 0}, {input, 1}};
    }

    private Game start(int seat) {
        var game = initAndCreateGame();
        var a = game.getPlayers().get(seat);
        var b = game.getPlayers().get(1 - seat);
        a.setLife(20, null);
        b.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        game.getPhaseHandler().setPriority(a);
        return game;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static Card card(Player owner, ZoneType zone, String name) {
        return owner.getCardsIn(zone).stream().filter(c -> c.getName().equals(name))
                .findFirst().orElseThrow();
    }

    private static JsonObject state(Card card) {
        var row = new JsonObject();
        row.add("types", JSON.toJsonTree(card.getType().getCoreTypes().stream().map(Enum::name).sorted().toList()));
        row.add("subtypes", JSON.toJsonTree(card.getType().getSubtypes().stream().sorted().toList()));
        row.addProperty("green", card.getColor().getColor() == MagicColor.GREEN);
        row.addProperty("basic", card.getType().hasSupertype(Supertype.Basic));
        row.add("stats", JSON.toJsonTree(List.of(card.getNetPower(), card.getNetToughness())));
        row.addProperty("mana_value", card.getCMC());
        return row;
    }

    private static String manaName(String symbol) {
        return switch (symbol) {
            case "G" -> "Green";
            case "R" -> "Red";
            case "U" -> "Blue";
            default -> throw new AssertionError(symbol);
        };
    }

    private static List<SpellAbility> availableMana(Card land) {
        return land.getManaAbilities().stream().map(sa -> sa.copy(land.getController()))
                .filter(SpellAbility::canPlay).toList();
    }

    private static List<String> mana(Card land) {
        return availableMana(land).stream().map(sa -> manaName(sa.getManaPart().getOrigProduced()))
                .distinct().sorted().toList();
    }

    private static void tap(Player actor, Card land) {
        var ability = availableMana(land).stream().findFirst().orElseThrow();
        assertTrue(ComputerUtil.playNoStack(actor, ability, actor.getGame(), false));
    }

    private static void write(int seat, String window, JsonObject result) throws Exception {
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }

    private static String text(JsonObject input, String key) {
        return input.get(key).getAsString();
    }

    @Test(dataProvider = "seats")
    public void play(JsonObject input, int seat) throws Exception {
        var game = start(seat);
        var a = game.getPlayers().get(seat);
        var b = game.getPlayers().get(1 - seat);
        var phase = game.getPhaseHandler();
        var name = text(input, "land");
        var second = text(input, "second_land");
        Card land = addCardToZone(name, a, ZoneType.Hand);
        Card secondLand = addCardToZone(second, a, ZoneType.Hand);
        Card opposingLand = addCardToZone(second, b, ZoneType.Hand);
        addCardToZone("Island", a, ZoneType.Library);
        addCardToZone("Island", b, ZoneType.Library);

        var row = new JsonObject();
        row.add("hand", state(land));
        row.addProperty("cast_offered", land.getSpellAbilities().stream()
                .filter(SpellAbility::isSpell).map(sa -> sa.copy(a)).anyMatch(SpellAbility::canPlay));
        assertFalse(b.canPlayLand(opposingLand, false, null));
        assertTrue(a.canPlayLand(land, false, null));
        long handStamp = land.getGameTimestamp();
        assertNotNull(a.playLand(land, null));
        settle(game);
        Card arbor = card(a, ZoneType.Battlefield, name);
        assertEquals(arbor.getId(), land.getId());
        assertNotEquals(arbor.getGameTimestamp(), handStamp);
        assertFalse(a.canPlayLand(secondLand, false, null));
        row.add("entry", state(arbor));
        row.addProperty("lands_played", a.getLandsPlayedThisTurn());
        row.addProperty("entry_tapped", arbor.isTapped());
        row.addProperty("entry_stack", game.getStack().size());
        row.add("fresh_mana", JSON.toJsonTree(mana(arbor)));
        row.addProperty("fresh_attack", CombatUtil.canAttack(arbor, b));

        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.MAIN1, null));
        assertSame(phase.getPlayerTurn(), b);
        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.MAIN1, null));
        assertSame(phase.getPlayerTurn(), a);
        row.addProperty("ready_attack", CombatUtil.canAttack(arbor, b));
        phase.setPriority(a);
        row.add("ready_mana", JSON.toJsonTree(mana(arbor)));
        tap(a, arbor);
        row.addProperty("paid_green", a.getManaPool().getAmountOfColor(MagicColor.GREEN));
        row.addProperty("tapped", arbor.isTapped());
        row.addProperty("mana_stack", game.getStack().size());
        write(seat, "play", row);
    }

    @Test(dataProvider = "seats")
    public void fetch(JsonObject input, int seat) throws Exception {
        var game = start(seat);
        var a = game.getPlayers().get(seat);
        var b = game.getPlayers().get(1 - seat);
        var phase = game.getPhaseHandler();
        var name = text(input, "land");
        var sourceName = text(input, "fetch");
        var second = text(input, "second_land");
        Card source = addCardToZone(sourceName, a, ZoneType.Battlefield);
        Card secondLand = addCardToZone(second, a, ZoneType.Hand);
        Card goyf = addCardToZone("Nethergoyf", a, ZoneType.Battlefield);
        Card attacker = addCardToZone(text(input, "attacker"), b, ZoneType.Battlefield);
        input.getAsJsonArray("library").forEach(c -> addCardToZone(c.getAsString(), a, ZoneType.Library));
        var libraryArbor = card(a, ZoneType.Library, name);
        long libraryStamp = libraryArbor.getGameTimestamp();
        addCardToZone("Island", b, ZoneType.Library);
        settle(game);

        var row = new JsonObject();
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal, String prompt,
                    boolean optional, Player decider) {
                assertSame(decider, a);
                assertEquals(destination, ZoneType.Battlefield);
                assertEquals(origin, List.of(ZoneType.Library));
                row.add("candidates", JSON.toJsonTree(choices.stream().map(Card::getName).sorted().toList()));
                Card selected = choices.stream().filter(c -> name.equals(c.getName())).findFirst().orElseThrow();
                row.addProperty("selected", selected.getName());
                return selected;
            }
        });
        var ability = source.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.ChangeZone)
                .findFirst().orElseThrow().copy(a);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(a, ability, ignored -> {}));
        row.addProperty("activation_life", a.getLife());
        row.addProperty("activation_stack", game.getStack().size());
        assertEquals(card(a, ZoneType.Graveyard, sourceName).getId(), source.getId());
        assertFalse(row.has("selected"));
        resolve(game);
        Card arbor = card(a, ZoneType.Battlefield, name);
        assertEquals(arbor.getId(), libraryArbor.getId());
        assertNotEquals(arbor.getGameTimestamp(), libraryStamp);
        long battlefieldStamp = arbor.getGameTimestamp();
        row.add("entry", state(arbor));
        row.addProperty("entry_tapped", arbor.isTapped());
        row.addProperty("entry_stack", game.getStack().size());
        row.addProperty("lands_played", a.getLandsPlayedThisTurn());
        row.add("fresh_mana", JSON.toJsonTree(mana(arbor)));
        assertTrue(a.canPlayLand(secondLand, false, null));
        assertNotNull(a.playLand(secondLand, null));
        settle(game);

        phase.devModeSet(PhaseType.MAIN2, a, 1);
        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.MAIN1, null));
        assertSame(phase.getPlayerTurn(), b);
        assertTrue(CombatUtil.canAttack(attacker, a));
        assertTrue(arbor.isSick());
        phase.devModeSet(PhaseType.COMBAT_DECLARE_BLOCKERS, b, true, 2);
        var combat = new Combat(b);
        phase.setCombat(combat);
        combat.addAttacker(attacker, a);
        row.addProperty("block_legal", CombatUtil.canBlock(attacker, arbor, combat));
        assertTrue(row.get("block_legal").getAsBoolean());
        combat.addBlocker(attacker, arbor);
        combat.setBlocked(attacker, true);
        combat.orderBlockersForDamageAssignment();
        combat.orderAttackersForDamageAssignment();
        assertTrue(phase.devAdvanceToPhase(PhaseType.COMBAT_DAMAGE));
        Card grave = card(a, ZoneType.Graveyard, name);
        assertEquals(grave.getId(), arbor.getId());
        assertNotEquals(grave.getGameTimestamp(), battlefieldStamp);
        row.addProperty("combat_life", a.getLife());
        row.add("graveyard", state(grave));
        row.addProperty("attacker_died", b.getCardsIn(ZoneType.Graveyard).stream()
                .anyMatch(c -> c.getId() == attacker.getId()));
        row.add("goyf_stats", JSON.toJsonTree(List.of(goyf.getNetPower(), goyf.getNetToughness())));
        write(seat, "fetch", row);
    }

    private static JsonObject layered(Card arbor) {
        var row = new JsonObject();
        row.add("arbor", state(arbor));
        row.add("mana", JSON.toJsonTree(mana(arbor)));
        return row;
    }

    private static void cast(Player a, Card card, Card target) {
        var game = a.getGame();
        game.getPhaseHandler().setPriority(a);
        var spell = card.getSpellAbilities().stream().filter(SpellAbility::isSpell)
                .findFirst().orElseThrow().copy(a);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(a, spell, announced -> {
            if (target != null) announced.getTargets().add(target);
        }));
        assertEquals(game.getStack().size(), 1);
    }

    @Test(dataProvider = "seats")
    public void layers(JsonObject input, int seat) throws Exception {
        var game = start(seat);
        var a = game.getPlayers().get(seat);
        var name = text(input, "land");
        Card arbor = addCardToZone(name, a, ZoneType.Battlefield);
        long stamp = arbor.getGameTimestamp();
        var setters = input.getAsJsonArray("setters");
        var removal = input.getAsJsonArray("removal");
        Card moon = addCardToZone(setters.get(0).getAsString(), a, ZoneType.Hand);
        Card harbinger = addCardToZone(setters.get(1).getAsString(), a, ZoneType.Hand);
        Card bolt = addCardToZone(removal.get(0).getAsString(), a, ZoneType.Hand);
        Card disenchant = addCardToZone(removal.get(1).getAsString(), a, ZoneType.Hand);
        var basics = List.of("Mountain", "Mountain", "Forest", "Forest", "Forest",
                "Plains", "Island", "Island", "Island").stream()
                .map(basic -> addCardToZone(basic, a, ZoneType.Battlefield)).toList();
        // The prepared Arbor was already under this player's control before their turn.
        addCardToZone("Island", a, ZoneType.Library);
        var phase = game.getPhaseHandler();
        phase.devModeSet(PhaseType.MAIN2, game.getPlayers().get(1 - seat), 0);
        assertTrue(phase.devAdvanceThroughTurnEnd(PhaseType.MAIN1, null));
        assertSame(phase.getPlayerTurn(), a);
        phase.setPriority(a);
        settle(game);
        var row = new JsonObject();
        row.add("before", layered(arbor));
        for (int i : new int[] {0, 2, 3}) tap(a, basics.get(i));
        cast(a, moon, null);
        assertEquals(layered(arbor), row.get("before"));
        resolve(game);
        row.add("mountain", layered(arbor));
        for (int i : new int[] {6, 7, 8}) tap(a, basics.get(i));
        cast(a, harbinger, null);
        assertEquals(layered(arbor), row.get("mountain"));
        resolve(game);
        row.add("island", layered(arbor));
        tap(a, basics.get(1));
        cast(a, bolt, card(a, ZoneType.Battlefield, harbinger.getName()));
        resolve(game);
        row.add("after_bolt", layered(arbor));
        for (int i : new int[] {4, 5}) tap(a, basics.get(i));
        cast(a, disenchant, card(a, ZoneType.Battlefield, moon.getName()));
        resolve(game);
        assertEquals(card(a, ZoneType.Battlefield, name).getGameTimestamp(), stamp);
        row.add("restored", layered(arbor));
        write(seat, "layers", row);
    }
}
