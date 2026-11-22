package forge.ai.simulation;

import com.google.common.eventbus.Subscribe;
import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CounterType;
import forge.game.event.GameEventSpellResolved;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

import static org.testng.Assert.*;

public class MagicAiShootTheSheriffTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String IO = "magicai.sheriff.";
    private static final String SHERIFF = "Shoot the Sheriff";
    private static final List<String> OUTLAWS = List.of("Assassin", "Mercenary", "Pirate", "Rogue", "Warlock");

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Path.of(System.getProperty(IO + "input"));
        JsonParser.parseString(Files.readString(input)).getAsJsonArray().forEach(item -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{item.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private void prepare(Player owner, JsonArray entries) {
        entries.forEach(entry -> {
            var row = entry.getAsJsonArray();
            addCardToZone(row.get(0).getAsString(), owner, ZoneType.valueOf(row.get(1).getAsString()));
        });
    }

    private static Card battlefield(Game game, String name) {
        return game.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getName().equals(name)).findFirst().orElseThrow();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static void tap(Player actor, String name) {
        var land = actor.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> card.getName().equals(name) && !card.isTapped()).findFirst().orElseThrow();
        var ability = land.getManaAbilities().getFirst().copy(actor);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.playNoStack(actor, ability, actor.getGame(), false));
        assertTrue(land.isTapped());
    }

    private static SpellAbility cast(Game game, Player actor, String name, Card target) {
        var hand = actor.getCardsIn(ZoneType.Hand).stream()
                .filter(c -> c.getName().equals(name)).findFirst().orElseThrow();
        game.getPhaseHandler().setPriority(actor);
        var ability = hand.getFirstSpellAbility();
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay(), name);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, chosen -> {
            assertTrue(chosen.canTarget(target), name);
            chosen.getTargets().add(target);
        }), name);
        settle(game);
        var stack = game.getStack().peekAbility();
        assertTrue(stack.isSpell());
        assertSame(stack.getActivatingPlayer(), actor);
        assertEquals(stack.getHostCard().getId(), hand.getId());
        assertNotSame(stack.getHostCard(), hand);
        assertFalse(actor.getCardsIn(ZoneType.Hand).contains(hand));
        assertTrue(stack.getHostCard().isInZone(ZoneType.Stack));
        assertTrue(stack.getTargets().getTargetCards().getFirst().equalsWithGameTimestamp(target));
        assertEquals(stack.getTargets().size(), 1);
        return stack;
    }

    private static List<String> targets(Game game, Player actor, Card hand) {
        game.getPhaseHandler().setPriority(actor);
        var spell = hand.getFirstSpellAbility();
        spell.setActivatingPlayer(actor);
        return game.getCardsIn(ZoneType.Battlefield).stream().filter(spell::canTarget)
                .map(Card::getName).sorted().toList();
    }

    private static JsonObject board(Game game, Player a, Player b, Card target, long stamp) {
        var current = game.getCardState(target);
        boolean present = current.isInZone(ZoneType.Battlefield);
        var row = new JsonObject();
        row.addProperty("target_present", present);
        if (present) {
            assertEquals(current.getGameTimestamp(), stamp);
            row.add("target_outlaw_types", JSON.toJsonTree(OUTLAWS.stream()
                    .filter(kind -> current.getType().hasCreatureType(kind)).toList()));
        } else {
            assertNotEquals(current.getGameTimestamp(), stamp);
            row.add("target_outlaw_types", JsonNull.INSTANCE);
        }
        var players = List.of(a, b);
        row.add("graveyard", JSON.toJsonTree(players.stream().map(player -> player.getCardsIn(ZoneType.Graveyard)
                .stream().map(Card::getName).sorted().toList()).toList()));
        row.add("exile", JSON.toJsonTree(players.stream().map(player -> game.getCardsIn(ZoneType.Exile)
                .stream().filter(c -> c.getOwner() == player).map(Card::getName).sorted().toList()).toList()));
        row.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        row.addProperty("stack_size", game.getStack().size());
        return row;
    }

    @Test(dataProvider = "windows")
    public void sheriff(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a);
        a.setLife(20, null);
        b.setLife(20, null);
        prepare(a, window.getAsJsonArray("caster"));
        prepare(b, window.getAsJsonArray("opponent"));
        addCardToZone("Forest", a, ZoneType.Library);
        addCardToZone("Mountain", b, ZoneType.Library);
        addCardToZone("Ponder", b, ZoneType.Hand);
        var hand = addCardToZone(SHERIFF, a, ZoneType.Hand);
        settle(game);
        var target = battlefield(game, window.get("target").getAsString());
        long targetStamp = target.getGameTimestamp();
        var result = new JsonObject();
        result.add("initial_targets", JSON.toJsonTree(targets(game, a, hand)));
        assertEquals(result.get("initial_targets"), window.get("initial_targets"));

        if (window.has("before")) {
            String name = window.get("before").getAsString();
            String subject = window.has("before_target") ? window.get("before_target").getAsString() : target.getName();
            if (name.equals("Nameless Inversion")) tap(a, "Swamp");
            tap(a, "Island");
            cast(game, a, name, battlefield(game, subject));
            resolve(game);
        }
        result.add("ready_targets", JSON.toJsonTree(targets(game, a, hand)));
        assertEquals(result.get("ready_targets"),
                window.get(window.has("ready_targets") ? "ready_targets" : "initial_targets"));
        tap(a, "Swamp");
        tap(a, "Island");
        var spell = cast(game, a, SHERIFF, target);
        var stackCard = spell.getHostCard();
        var announcement = new JsonObject();
        assertTrue(stackCard.isInstant());
        assertTrue(stackCard.getColor().hasBlack() && stackCard.getColor().isMonoColor());
        announcement.addProperty("target", target.getName());
        announcement.addProperty("controller", target.getController() == a ? "caster" : "opponent");
        announcement.addProperty("mana_value", stackCard.getCMC());
        announcement.addProperty("mana_paid", spell.getPayingMana().size());
        announcement.addProperty("black_paid", spell.getPayingMana().stream()
                .filter(mana -> mana.getColor() == MagicColor.BLACK).count());
        announcement.addProperty("stack_size", game.getStack().size());
        result.add("cast", announcement);

        if (window.has("response")) {
            cast(game, b, window.get("response").getAsString(), target);
            assertEquals(game.getStack().size(), 2);
            resolve(game);
            assertSame(game.getStack().peekAbility(), spell);
            result.add("after_response", board(game, a, b, target, targetStamp));
        } else {
            result.add("after_response", JsonNull.INSTANCE);
        }
        if (window.get("name").getAsString().equals("loses-outlaw-type")) {
            var chosen = spell.getTargets().getTargetCards().getFirst();
            var current = game.getCardState(chosen);
            System.out.printf("Before Sheriff resolution: chosen=%s current=%s legal=%s/%s sameStamp=%s%n",
                    chosen.getType(), current.getType(), spell.canTarget(chosen, true),
                    spell.canTarget(current, true), chosen.equalsWithGameTimestamp(current));
            game.subscribeToEvents(new Object() {
                @Subscribe
                public void resolved(GameEventSpellResolved event) {
                    System.out.printf("Forge resolution: %s fizzled=%s%n", event.spell(), event.hasFizzled());
                }
            });
        }
        resolve(game);
        assertTrue(game.getStack().isEmpty());
        var resolved = game.getCardState(stackCard);
        assertNotEquals(resolved.getGameTimestamp(), stackCard.getGameTimestamp());
        if (window.get("name").getAsString().equals("graveyard-replacement")) {
            for (Card exiled : List.of(resolved, game.getCardState(target))) {
                assertEquals(exiled.getCounters(CounterType.getType("VOID")), 1);
            }
        }
        result.add("settled", board(game, a, b, target, targetStamp));
        String file = window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty(IO + "output"), file), JSON.toJson(result));
    }
}
