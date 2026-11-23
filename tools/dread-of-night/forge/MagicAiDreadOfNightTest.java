package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.ColorSet;
import forge.game.Game;
import forge.game.GameObject;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiDreadOfNightTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.dread.";
    private static final String DREAD = "Dread of Night";
    private static final String PAINTER = "Painter's Servant";
    private static final String ZULAPORT = "Zulaport Cutthroat";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(IO + "input"))))
                .getAsJsonArray().forEach(window -> {
                    for (int seat : new int[]{0, 1}) rows.add(new Object[]{window.getAsJsonObject(), seat});
                });
        return rows.toArray(Object[][]::new);
    }

    private static int number(JsonObject row, String field) {
        return row.has(field) ? row.get(field).getAsInt() : 0;
    }

    private static String white(Card card) {
        return card.isWhite() ? "white" : "nonwhite";
    }

    private static JsonObject board(Game game, List<Player> players) {
        var row = new JsonObject();
        row.add("creatures", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Battlefield)
                .stream().filter(Card::isCreature).map(card -> (card.isToken() ? "Soldier" : card.getName())
                        + ":" + card.getNetPower() + "/" + card.getNetToughness() + ":" + white(card))
                .sorted().toList()).toList()));
        row.add("noncreatures", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Battlefield)
                .stream().filter(card -> !card.isCreature() && !card.isLand())
                .map(card -> card.getName() + ":" + white(card)).sorted().toList()).toList()));
        row.add("graveyards", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Graveyard)
                .stream().filter(card -> !card.isToken()).map(Card::getName).sorted().toList()).toList()));
        row.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        row.addProperty("stack_size", game.getStack().size());
        return row;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static Card card(Player player, ZoneType zone, String name) {
        return player.getCardsIn(zone).stream().filter(c -> c.getName().equals(name)).findFirst().orElseThrow();
    }

    private static void fund(Game game, Player actor, JsonArray mana) {
        for (var entry : mana) {
            var land = actor.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(c -> !c.isTapped() && c.getName().equals(entry.getAsString())).findFirst().orElseThrow();
            var ability = land.getManaAbilities().iterator().next().copy(actor);
            assertTrue(ability.canPlay());
            assertTrue(ComputerUtil.playNoStack(actor, ability, game, false));
            assertTrue(land.isTapped());
        }
    }

    private static JsonObject cast(Game game, List<Player> players, JsonObject step) {
        var actor = players.get(number(step, "player"));
        game.getPhaseHandler().setPriority(actor);
        var hand = card(actor, ZoneType.Hand, step.get("spell").getAsString());
        var printed = hand.getSpellAbilities().stream().filter(SpellAbility::isSpell).findFirst().orElseThrow();
        printed.setActivatingPlayer(actor);
        GameObject target = null;
        var specification = step.getAsJsonObject("target");
        if (specification != null) {
            var owner = players.get(number(specification, "player"));
            String name = specification.get("card").getAsString();
            if (specification.has("zone")) {
                var held = game.getStack().peekAbility();
                assertSame(held.getActivatingPlayer(), owner);
                assertEquals(held.getHostCard().getName(), name);
                target = held;
            } else {
                target = card(owner, ZoneType.Battlefield, name);
            }
        }
        var mana = step.getAsJsonArray("mana");
        fund(game, actor, mana);
        if (DREAD.equals(hand.getName())) {
            assertTrue(hand.isBlack() && !hand.isWhite() && hand.isEnchantment());
            assertEquals(hand.getCMC(), 1);
        }
        var chosen = target;
        assertTrue(printed.canPlay(), hand.getName());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, printed, announced -> {
            assertEquals(announced.usesTargeting(), chosen != null);
            if (chosen != null) assertTrue(announced.getTargets().add(chosen));
        }));
        settle(game);
        var spell = game.getStack().peekAbility();
        var stackCard = spell.getHostCard();
        assertSame(spell.getActivatingPlayer(), actor);
        assertEquals(stackCard.getId(), hand.getId());
        assertFalse(actor.getCardsIn(ZoneType.Hand).contains(hand));
        assertTrue(stackCard.isInZone(ZoneType.Stack));
        assertEquals(spell.getPayingMana().size(), mana.size());
        assertEquals(spell.getTargets().size(), chosen == null ? 0 : 1);

        var announcement = new JsonObject();
        announcement.addProperty("mana_value", stackCard.getCMC());
        announcement.addProperty("mana_paid", spell.getPayingMana().size());
        announcement.addProperty("targets", spell.getTargets().size());
        announcement.addProperty("white", stackCard.isWhite());
        announcement.addProperty("enchantment", stackCard.isEnchantment());
        announcement.add("stats", JSON.toJsonTree(stackCard.isCreature()
                ? List.of(stackCard.getNetPower(), stackCard.getNetToughness()) : null));
        var row = new JsonObject();
        row.add("spell", announcement);
        row.add("on_stack", board(game, players));
        if (step.has("hold") && step.get("hold").getAsBoolean()) return row;

        long stackStamp = stackCard.getGameTimestamp();
        resolve(game);
        assertNotEquals(game.getCardState(stackCard).getGameTimestamp(), stackStamp);
        int triggers = number(step, "triggers");
        assertEquals(game.getStack().size(), triggers);
        if (triggers > 0) row.add("after_spell", board(game, players));
        for (int i = 0; i < triggers; i++) {
            var trigger = game.getStack().peekAbility();
            assertTrue(trigger.isTrigger());
            assertSame(trigger.getActivatingPlayer(), actor);
            assertEquals(trigger.getHostCard().getName(), ZULAPORT);
            resolve(game);
        }
        assertTrue(game.getStack().isEmpty());
        row.add("resolved", board(game, players));
        return row;
    }

    @Test(dataProvider = "windows")
    public void dreadOfNight(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var first = game.getRegisteredPlayers().get(seat);
        var second = game.getRegisteredPlayers().get(1 - seat);
        var players = List.of(first, second);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, first);
        first.dangerouslySetController(new PlayerControllerAi(game, first, first.getLobbyPlayer()) {
            @Override public ColorSet chooseColors(String prompt, SpellAbility ability, int min, int max, ColorSet options) {
                assertEquals(ability.getHostCard().getName(), PAINTER);
                assertEquals(min, 1);
                assertEquals(max, 1);
                assertTrue(options.hasWhite());
                return ColorSet.fromNames(List.of("white"));
            }
        });
        for (int index = 0; index < players.size(); index++) {
            var player = players.get(index);
            player.setLife(20, null);
            for (int i = 0; i < 2; i++) addCardToZone("Forest", player, ZoneType.Library);
            window.getAsJsonArray("battlefield").get(index).getAsJsonArray()
                    .forEach(entry -> addCard(entry.getAsString(), player));
            window.getAsJsonArray("hands").get(index).getAsJsonArray()
                    .forEach(entry -> addCardToZone(entry.getAsString(), player, ZoneType.Hand));
        }
        addCardToZone("Ponder", second, ZoneType.Hand);
        settle(game);
        var projection = new JsonObject();
        projection.add("initial", board(game, players));
        var casts = new JsonArray();
        for (var entry : window.getAsJsonArray("casts")) casts.add(cast(game, players, entry.getAsJsonObject()));
        projection.add("casts", casts);
        Files.writeString(Path.of(System.getProperty(IO + "output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(projection));
    }
}
