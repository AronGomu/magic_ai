package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CounterEnumType;
import forge.game.player.DelayedReveal;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.replacement.ReplacementEffect;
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
import java.util.Map;
import java.util.stream.StreamSupport;

import static org.testng.Assert.*;

public class MagicAiMockingbirdTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String BIRD = "Mockingbird";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = Files.readString(Path.of(System.getProperty("magicai.mockingbird.input")));
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static JsonObject permanent(Card card, Player actor) {
        var result = new JsonObject();
        result.addProperty("name", card.getName());
        result.addProperty("mana_value", card.getCMC());
        result.addProperty("actor_owns", card.getOwner() == actor);
        result.addProperty("actor_controls", card.getController() == actor);
        result.addProperty("tapped", card.isTapped());
        result.addProperty("token", card.isToken());
        result.addProperty("artifact", card.isArtifact());
        result.add("stats", JSON.toJsonTree(List.of(card.getNetPower(), card.getNetToughness())));
        result.add("subtypes", JSON.toJsonTree(card.getType().getSubtypes().stream().sorted().toList()));
        result.addProperty("flying", card.hasKeyword(Keyword.FLYING));
        result.addProperty("shadow", card.hasKeyword(Keyword.SHADOW));
        result.addProperty("plus_counters", card.getCounters(CounterEnumType.P1P1));
        return result;
    }

    @Test(dataProvider = "windows")
    public void mockingbird(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var a = game.getRegisteredPlayers().get(seat);
        var b = game.getRegisteredPlayers().get(1 - seat);
        var expected = window.get("copy");
        String chosen = expected.isJsonNull() ? null : expected.getAsString();
        var entry = new JsonObject();
        entry.add("candidates", JsonNull.INSTANCE);
        entry.add("chosen", JsonNull.INSTANCE);
        a.dangerouslySetController(new PlayerControllerAi(game, a, a.getLobbyPlayer()) {
            @Override
            public boolean confirmReplacementEffect(ReplacementEffect replacement, SpellAbility effect,
                                                    GameEntity affected, String question) {
                if (BIRD.equals(replacement.getHostCard().getName())) {
                    entry.addProperty("optional", true);
                    return chosen != null;
                }
                return super.confirmReplacementEffect(replacement, effect, affected, question);
            }

            @Override
            public <T extends GameEntity> T chooseSingleEntityForEffect(FCollectionView<T> options,
                    DelayedReveal reveal, SpellAbility effect, String title, boolean optional,
                    Player related, Map<String, Object> params) {
                if (effect.getApi() != ApiType.Clone || !BIRD.equals(effect.getHostCard().getName())) {
                    return super.chooseSingleEntityForEffect(options, reveal, effect, title, optional, related, params);
                }
                var targets = StreamSupport.stream(options.spliterator(), false).toList();
                var candidates = targets.stream().map(GameEntity::getName).sorted().toList();
                assertEquals(JSON.toJsonTree(candidates), window.get("candidates"));
                entry.add("candidates", JSON.toJsonTree(candidates));
                assertFalse(effect.usesTargeting());
                var picked = targets.stream().filter(card -> card.getName().equals(chosen)).findFirst().orElseThrow();
                entry.addProperty("chosen", picked.getName());
                return picked;
            }
        });
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, a, 1);
        game.getPhaseHandler().setPriority(a);
        var original = addCardToZone(BIRD, a, ZoneType.Hand);
        addCardToZone("Ponder", b, ZoneType.Hand);
        addCards("Island", window.get("paid").getAsInt(), a);
        addCard("Ornithopter", a);
        addCard("Stitcher's Supplier", a);
        addCard("Delver of Secrets", b);
        addCard("Dauthi Voidwalker", b);
        if (window.has("modifier")) addCard(window.get("modifier").getAsString(), a);
        settle(game);
        int x = window.get("x").getAsInt();
        assertEquals(original.getCMC(), 1);
        var announce = original.getFirstSpellAbility();
        announce.setActivatingPlayer(a);
        assertTrue(announce.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(a, announce, sa -> sa.setXManaCostPaid(x)));
        var spell = game.getStack().peekAbility();
        assertEquals(spell.getHostCard().getId(), original.getId());
        assertEquals(game.getStack().size(), 1);
        assertEquals(spell.getTotalManaSpent(), window.get("paid").getAsInt());
        assertTrue(spell.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(a.getCardsIn(ZoneType.Hand).contains(original));
        long stackStamp = spell.getHostCard().getGameTimestamp();
        var cast = new JsonObject();
        cast.addProperty("x", spell.getXManaCostPaid());
        cast.addProperty("mana_paid", spell.getTotalManaSpent());
        cast.addProperty("mana_value", spell.getHostCard().getCMC());
        cast.addProperty("targets", spell.getTargets().size());
        cast.addProperty("stack_size", game.getStack().size());
        game.getStack().resolveStack();
        settle(game);
        var current = game.getCardState(original);
        assertEquals(current.getName(), chosen == null ? BIRD : chosen);
        assertTrue(current.isInZone(ZoneType.Battlefield));
        assertNotEquals(current.getGameTimestamp(), stackStamp);
        assertTrue(game.getStack().isEmpty());
        assertTrue(entry.get("optional").getAsBoolean());
        entry.add("permanent", permanent(current, a));
        entry.addProperty("stack_size", game.getStack().size());
        var trace = new JsonObject();
        trace.add("cast", cast);
        trace.add("entry", entry);
        Files.writeString(Path.of(System.getProperty("magicai.mockingbird.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
