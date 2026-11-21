package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.AiCostDecision;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.AbilityKey;
import forge.game.card.Card;
import forge.game.cost.Cost;
import forge.game.cost.CostPayLife;
import forge.game.cost.CostPayment;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiHexingSquelcherTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String SQUELCHER = "Hexing Squelcher";
    private static final String COUNTERSPELL = "Counterspell";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = Path.of(System.getProperty("magicai.hexing-squelcher.input"));
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(input)).getAsJsonArray().forEach(row -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static JsonArray list(JsonObject row, String key) {
        return row.has(key) ? row.getAsJsonArray(key) : new JsonArray();
    }

    private static boolean flag(JsonObject row, String key) {
        return row.has(key) && row.get(key).getAsBoolean();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Player actor, Card card, Consumer<SpellAbility> announce) {
        var game = actor.getGame();
        game.getPhaseHandler().setPriority(actor);
        var spell = card.getFirstSpellAbility();
        spell.setActivatingPlayer(actor);
        assertTrue(spell.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, spell, announce));
        settle(game);
        return game.getStack().getInstanceMatchingSpellAbilityID(spell).getSpellAbility();
    }

    private static boolean stacked(Game game, SpellAbility spell) {
        return game.getStack().getInstanceMatchingSpellAbilityID(spell) != null;
    }

    private static JsonObject publicState(Game game, Player caster, Player opponent) {
        var players = List.of(caster, opponent);
        var result = new JsonObject();
        result.add("battlefield", JSON.toJsonTree(players.stream()
                .map(player -> player.getCardsIn(ZoneType.Battlefield).stream()
                        .map(Card::getName).sorted().toList()).toList()));
        result.add("graveyard", JSON.toJsonTree(players.stream()
                .map(player -> player.getCardsIn(ZoneType.Graveyard).stream()
                        .map(Card::getName).sorted().toList()).toList()));
        result.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    @Test(dataProvider = "windows")
    public void hexingSquelcher(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        String name = window.get("name").getAsString();
        String spellName = window.has("spell") ? window.get("spell").getAsString() : "Lightning Bolt";
        var originalCard = addCardToZone(spellName, caster, ZoneType.Hand);
        var counter = addCardToZone(flag(window, "counter") ? COUNTERSPELL : "Ponder", opponent, ZoneType.Hand);
        var mountain = addCard("Mountain", caster);
        var island = addCard("Island", caster);
        addCards("Island", 2, opponent);
        addCardToZone("Swamp", caster, ZoneType.Library);
        addCardToZone("Plains", opponent, ZoneType.Library);
        list(window, "caster_board").forEach(c -> addCard(c.getAsString(), caster));
        list(window, "opponent_board").forEach(c -> addCard(c.getAsString(), opponent));
        var targetOwner = flag(window, "friendly") ? caster : opponent;
        var target = window.has("target") ? targetOwner.getCardsIn(ZoneType.Battlefield).stream()
                .filter(c -> c.getName().equals(window.get("target").getAsString())).findFirst().orElseThrow() : null;
        var decisions = list(window, "pay");
        var payments = new JsonArray();
        var offer = new ArrayList<JsonObject>();
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public boolean payCostToPreventEffect(Cost cost, SpellAbility ability, boolean alreadyPaid,
                                                           FCollectionView<Player> payers) {
                assertEquals(offer.size(), payments.size());
                assertTrue(offer.size() < decisions.size());
                assertFalse(alreadyPaid);
                assertEquals(payers.size(), 1);
                assertTrue(payers.contains(caster));
                assertEquals(ability.getHostCard().getId(), target.getId());
                assertSame(ability.getActivatingPlayer(), opponent);
                assertEquals(cost.getCostParts().size(), 1);
                var life = (CostPayLife) cost.getCostParts().get(0);
                int amount = life.getAbilityAmount(ability);
                assertEquals(amount, 2);
                assertTrue(life.canPay(ability, caster, true));
                var record = new JsonObject();
                record.addProperty("amount", amount);
                record.addProperty("payer_life_before", caster.getLife());
                offer.add(record);
                boolean pay = decisions.get(payments.size()).getAsBoolean();
                if (pay) {
                    assertTrue(new CostPayment(cost, ability)
                            .payComputerCosts(new AiCostDecision(caster, ability, true)));
                }
                return pay;
            }
        });
        settle(game);

        var trace = new JsonObject();
        trace.addProperty("initial_wards", target == null ? 0 : game.getCardState(target).getKeywords(Keyword.WARD).size());
        var spell = cast(caster, originalCard, ability -> {
            if (target != null) {
                assertTrue(ability.canTarget(target));
                ability.getTargets().add(target);
            } else if (!spellName.equals(SQUELCHER)) {
                assertTrue(ability.canTarget(opponent));
                ability.getTargets().add(opponent);
            }
        });
        assertEquals(spell.getHostCard().getId(), originalCard.getId());
        assertSame(spell.getActivatingPlayer(), caster);
        var cast = new JsonObject();
        cast.addProperty("name", spell.getHostCard().getName());
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        cast.addProperty("mana_paid", spell.getPayingMana().size());
        cast.addProperty("lands_tapped", List.of(mountain, island).stream().filter(Card::isTapped).count());
        if (target != null) {
            assertEquals(spell.getTargets().getFirstTargetedCard().getId(), target.getId());
            cast.addProperty("target", target.getName());
        } else if (spellName.equals(SQUELCHER)) {
            assertTrue(spell.getTargets().isEmpty());
            cast.add("target", com.google.gson.JsonNull.INSTANCE);
        } else {
            assertSame(spell.getTargets().getFirstTargetedPlayer(), opponent);
            cast.addProperty("target", "opponent");
        }
        cast.addProperty("stack_size", game.getStack().size());
        int wards = 0;
        for (var instance : game.getStack()) {
            var item = instance.getSpellAbility();
            if (!item.isTrigger()) continue;
            assertEquals(item.getHostCard().getId(), target.getId());
            assertSame(item.getActivatingPlayer(), opponent);
            var taxing = (SpellAbility) item.getTriggeringObject(AbilityKey.SourceSA);
            assertEquals(taxing.getHostCard().getId(), originalCard.getId());
            assertSame(taxing.getActivatingPlayer(), caster);
            wards++;
        }
        assertEquals(wards, decisions.size());
        cast.addProperty("ward_triggers", wards);
        trace.add("cast", cast);

        if (flag(window, "counter")) {
            var answer = cast(opponent, counter, ability -> {
                assertTrue(ability.canTargetSpellAbility(spell));
                ability.getTargets().add(spell);
            });
            assertFalse(answer.getTargets().isEmpty());
            assertEquals(game.getStack().size(), 2);
            resolve(game);
            trace.add("after_counter", publicState(game, caster, opponent));
        }
        for (int i = 0; i < decisions.size(); i++) {
            assertTrue(game.getStack().peekAbility().isTrigger());
            resolve(game);
            assertEquals(offer.size(), i + 1);
            var record = offer.get(i);
            record.addProperty("payer_life_after", caster.getLife());
            record.addProperty("spell_on_stack", stacked(game, spell));
            record.addProperty("stack_size", game.getStack().size());
            payments.add(record);
        }
        trace.add("payments", payments);
        assertEquals(stacked(game, spell), flag(window, "resolves"));
        if (stacked(game, spell)) resolve(game);
        assertTrue(game.getStack().isEmpty());
        trace.add("final", publicState(game, caster, opponent));
        Files.writeString(Path.of(System.getProperty("magicai.hexing-squelcher.output"),
                name + (seat == 0 ? "-One.json" : "-Two.json")), trace.toString());
    }
}
