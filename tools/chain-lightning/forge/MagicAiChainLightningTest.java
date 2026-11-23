package forge.ai;

import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.game.Game;
import forge.game.GameObject;
import forge.game.card.Card;
import forge.game.cost.Cost;
import forge.game.cost.CostPayment;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiChainLightningTest extends AITest {
    private static final String CHAIN = "Chain Lightning";
    private static final String BEARS = "Grizzly Bears";
    private static final String SWORDS = "Swords to Plowshares";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.chainlightning.input")))).getAsJsonArray();
        return input.asList().stream().flatMap(row ->
                Stream.of(new Object[]{row.getAsJsonObject(), 0},
                          new Object[]{row.getAsJsonObject(), 1})).toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void chainLightning(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);
        prepare(actor, input.getAsJsonArray("actor"));
        prepare(opponent, input.getAsJsonArray("opponent"));
        game.getAction().checkStateEffects(false);
        String name = input.get("name").getAsString();
        var trace = new Trace(name, actor, opponent);
        for (var player : new Player[]{actor, opponent}) {
            player.dangerouslySetController(new ScriptedPlayer(game, player, trace));
        }
        Card bear = opponent.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> BEARS.equals(card.getName())).findFirst().orElse(null);
        var spell = cast(game, actor, CHAIN, bear == null ? opponent : bear);
        assertTrue(spell.getHostCard().isSorcery() && spell.getHostCard().isRed());
        assertEquals(spell.getHostCard().getCMC(), 1);
        assertEquals(spell.getPayingMana().size(), 1);
        int original = spell.getHostCard().getId();

        if (name.equals("illegal-original")) {
            cast(game, opponent, SWORDS, bear);
            resolve(game);
            assertEquals(game.getStack().peekAbility().getHostCard().getId(), original);
        }

        while (!game.getStack().isEmpty()) {
            resolve(game);
            if (!game.getStack().isEmpty()) {
                assertTrue(trace.copies.size() < 2);
                assertEquals(game.getStack().size(), 1);
                assertEquals(count(actor, CHAIN, ZoneType.Graveyard), 1L);
                var copy = game.getStack().peekAbility();
                assertTrue(copy.isCopied());
                assertNotEquals(copy.getHostCard().getId(), original);
                assertEquals(copy.getHostCard().getOwner(), copy.getActivatingPlayer());
                var row = new JsonObject();
                row.addProperty("controller", trace.side(copy.getActivatingPlayer()));
                var target = copy.getTargets().get(0);
                row.addProperty("target", target instanceof Player p ? trace.side(p) : ((Card) target).getName());
                row.add("life", trace.life());
                trace.copies.add(row);
            }
        }
        long castCount = game.getStack().getSpellsCastThisTurn().stream()
                .filter(sa -> CHAIN.equals(sa.getHostCard().getName())).count();
        assertEquals(castCount, 1L);

        var result = new JsonObject();
        result.add("payments", trace.payments);
        result.add("copies", trace.copies);
        var end = new JsonObject();
        end.add("life", trace.life());
        var mana = new JsonArray();
        mana.add(tappedMountains(actor));
        mana.add(tappedMountains(opponent));
        end.add("tapped_mountains", mana);
        end.addProperty("original_graveyard", count(actor, CHAIN, ZoneType.Graveyard)
                + count(opponent, CHAIN, ZoneType.Graveyard));
        end.addProperty("bear_graveyard", count(opponent, BEARS, ZoneType.Graveyard));
        end.addProperty("bear_exile", count(opponent, BEARS, ZoneType.Exile));
        end.addProperty("stack_size", game.getStack().size());
        result.add("final", end);
        Files.writeString(Path.of(System.getProperty("magicai.chainlightning.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }

    private void prepare(Player player, JsonArray objects) {
        player.setLife(20, null);
        for (var entry : objects) {
            var object = entry.getAsJsonObject();
            int count = object.has("count") ? object.get("count").getAsInt() : 1;
            for (int i = 0; i < count; i++) {
                addCardToZone(object.get("card").getAsString(), player,
                        ZoneType.valueOf(object.get("zone").getAsString()));
            }
        }
    }

    private static SpellAbility cast(Game game, Player player, String name, GameObject target) {
        var spell = player.getCardsIn(ZoneType.Hand).stream().filter(card -> name.equals(card.getName()))
                .findFirst().orElseThrow().getFirstSpellAbility();
        game.getPhaseHandler().setPriority(player);
        spell.setActivatingPlayer(player);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, spell, playing -> {
            assertTrue(playing.canTarget(target));
            playing.getTargets().add(target);
        }));
        return game.getStack().peekAbility();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        game.getAction().checkStateEffects(false);
    }

    private static long count(Player player, String name, ZoneType zone) {
        return player.getCardsIn(zone).stream().filter(card -> name.equals(card.getName())).count();
    }

    private static long tappedMountains(Player player) {
        return player.getCardsIn(ZoneType.Battlefield).stream()
                .filter(card -> "Mountain".equals(card.getName()) && card.isTapped()).count();
    }

    private record Trace(String name, Player actor, Player opponent, JsonArray payments, JsonArray copies) {
        Trace(String name, Player actor, Player opponent) {
            this(name, actor, opponent, new JsonArray(), new JsonArray());
        }

        String side(Player player) {
            assertTrue(player == actor || player == opponent);
            return player == actor ? "actor" : "opponent";
        }

        JsonArray life() {
            var totals = new JsonArray();
            totals.add(actor.getLife());
            totals.add(opponent.getLife());
            return totals;
        }
    }

    private static final class ScriptedPlayer extends PlayerControllerAi {
        private final Player payer;
        private final Trace trace;

        ScriptedPlayer(Game game, Player player, Trace trace) {
            super(game, player, player.getLobbyPlayer());
            this.payer = player;
            this.trace = trace;
        }

        @Override
        public boolean payCostToPreventEffect(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                              FCollectionView<Player> allPayers) {
            assertEquals(ability.getHostCard().getName(), CHAIN);
            assertEquals(cost.getTotalMana().getShortString(), "{R} {R}");
            assertFalse(alreadyPaid);
            assertEquals(allPayers.size(), 1);
            var row = new JsonObject();
            row.addProperty("payer", trace.side(payer));
            row.add("life", trace.life());
            var target = ability.getRootAbility().getTargets().get(0);
            if (target instanceof Card card) {
                assertTrue(card.isInPlay());
                row.addProperty("damage_on_target", card.getDamage());
            } else {
                row.add("damage_on_target", JsonNull.INSTANCE);
            }
            int index = trace.payments.size();
            trace.payments.add(row);
            boolean pay = trace.name.equals("lethal-permanent") || (trace.name.equals("chain") && index < 2)
                    || (trace.name.equals("decline") && "corrected".equals(System.getProperty("magicai.chainlightning.mode")));
            if (!pay) {
                return false;
            }
            long before = tappedMountains(payer);
            assertTrue(ComputerUtilCost.canPayCost(cost, ability, payer, true));
            assertTrue(new CostPayment(cost, ability).payComputerCosts(new AiCostDecision(payer, ability, true)));
            assertEquals(tappedMountains(payer) - before, 2L);
            return true;
        }

        @Override
        public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                                     String message, List<String> options, Card cardToShow,
                                     Map<String, Object> params) {
            if (CHAIN.equals(ability.getHostCard().getName())
                    && ability.getApi() == forge.game.ability.ApiType.CopySpellAbility) {
                return !trace.name.equals("decline");
            }
            return super.confirmAction(ability, mode, message, options, cardToShow, params);
        }

        @Override
        void chooseNewTargetsForCopy(SpellAbility copy) {
            assertEquals(copy.getHostCard().getName(), CHAIN);
            assertSame(copy.getActivatingPlayer(), payer);
            if (trace.name.equals("chain")) {
                var target = payer == trace.actor ? trace.opponent : trace.actor;
                assertTrue(copy.canTarget(target));
                copy.getTargets().clear();
                copy.getTargets().add(target);
            } else {
                assertEquals(trace.name, "lethal-permanent");
                assertEquals(copy.getTargets().getFirstTargetedCard().getName(), BEARS);
            }
        }
    }
}
