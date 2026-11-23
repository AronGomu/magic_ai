package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.card.CounterType;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.Consumer;
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiDuressTest extends AITest {
    private static final String DURESS = "Duress";
    private static final Gson GSON = new Gson();

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.duress.input")))).getAsJsonArray();
        return input.asList().stream().flatMap(window -> Stream.of(
                new Object[]{window.getAsJsonObject(), 0},
                new Object[]{window.getAsJsonObject(), 1})).toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void duress(JsonObject input, int seat) throws Exception {
        Game game = initAndCreateGame();
        Player caster = game.getRegisteredPlayers().get(seat);
        Player opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        Card original = addCardToZone(DURESS, caster, ZoneType.Hand);
        addCardToZone("Grizzly Bears", caster, ZoneType.Hand);
        addCardToZone("Swamp", caster, ZoneType.Battlefield);
        for (int i = 0; i < 2; i++) addCardToZone("Island", opponent, ZoneType.Battlefield);
        for (var name : input.getAsJsonArray("hand")) {
            addCardToZone(name.getAsString(), opponent, ZoneType.Hand);
        }
        boolean voidwalker = input.has("voidwalker") && input.get("voidwalker").getAsBoolean();
        if (voidwalker) addCardToZone("Dauthi Voidwalker", caster, ZoneType.Battlefield);
        settle(game);

        String selected = input.get("choose").isJsonNull() ? null : input.get("choose").getAsString();
        var revealed = new AtomicReference<>(List.<String>of());
        var choice = new AtomicReference<JsonObject>();
        for (Player player : List.of(caster, opponent)) {
            player.dangerouslySetController(new PlayerControllerAi(game, player, player.getLobbyPlayer()) {
                @Override public void reveal(CardCollectionView cards, ZoneType zone, Player owner,
                        String message, boolean suffix) {
                    if (player == caster && zone == ZoneType.Hand) {
                        assertSame(owner, opponent);
                        assertTrue(revealed.get().isEmpty());
                        assertEquals(names(cards), names(opponent.getCardsIn(ZoneType.Hand)));
                        revealed.set(names(cards));
                    }
                }

                @Override public CardCollection chooseCardsToDiscardFrom(Player owner,
                        SpellAbility effect, CardCollection valid, int min, int max,
                        CardCollectionView visible) {
                    assertSame(player, caster);
                    assertSame(owner, opponent);
                    assertEquals(effect.getHostCard().getName(), DURESS);
                    assertEquals(min, 1);
                    assertEquals(max, 1);
                    assertFalse(revealed.get().isEmpty());
                    assertEquals(names(visible), revealed.get());
                    assertNotNull(selected);
                    Card chosen = valid.stream().filter(card -> card.getName().equals(selected))
                            .findFirst().orElseThrow();
                    var row = new JsonObject();
                    row.addProperty("actor", "caster");
                    row.addProperty("minimum", min);
                    row.addProperty("maximum", max);
                    row.add("candidates", GSON.toJsonTree(names(valid)));
                    row.addProperty("selected", chosen.getName());
                    assertTrue(choice.compareAndSet(null, row));
                    return new CardCollection(chosen);
                }
            });
        }
        tap(game, caster, "Swamp", 1);
        var stack = new JsonObject();
        SpellAbility spell = announce(game, caster, original.getFirstSpellAbility(), ability -> {
            var targets = Stream.of(caster, opponent).filter(ability::canTarget).toList();
            stack.add("legal_targets", GSON.toJsonTree(targets.stream()
                    .map(target -> target == caster ? "caster" : "opponent").toList()));
            assertEquals(targets, List.of(opponent));
            ability.getTargets().add(opponent);
        });
        Card stacked = spell.getHostCard();
        assertEquals(stacked.getId(), original.getId());
        assertNotSame(stacked, original);
        long stackTimestamp = stacked.getGameTimestamp();
        assertTrue(stacked.isInZone(ZoneType.Stack));
        assertSame(spell.getTargets().getTargetPlayers().iterator().next(), opponent);
        assertEquals(spell.getPayingMana().get(0).getColor(), MagicColor.BLACK);
        stack.addProperty("target", "opponent");
        stack.addProperty("mana_value", stacked.getCMC());
        stack.addProperty("mana_paid", spell.getPayingMana().size());
        assertTrue(revealed.get().isEmpty());
        assertNull(choice.get());

        if (input.has("response")) {
            String response = input.get("response").getAsString();
            Card answer = opponent.getCardsIn(ZoneType.Hand, response).get(0);
            tap(game, opponent, "Island", 2);
            announce(game, opponent, answer.getFirstSpellAbility(), ability -> {
                if (response.equals("Counterspell")) {
                    assertTrue(ability.canTargetSpellAbility(spell));
                    ability.getTargets().add(spell);
                }
            });
            resolve(game);
        }
        if (!game.getStack().isEmpty()) resolve(game);
        assertTrue(game.getStack().isEmpty());
        var finished = caster.getCardsIn(ZoneType.Graveyard, DURESS).get(0);
        assertEquals(finished.getId(), stacked.getId());
        assertNotEquals(finished.getGameTimestamp(), stackTimestamp);
        assertEquals(choice.get() != null, selected != null);
        if (voidwalker) {
            Card exiled = opponent.getCardsIn(ZoneType.Exile, selected).get(0);
            assertEquals(exiled.getCounters(CounterType.getType("VOID")), 1);
        }
        var result = new JsonObject();
        result.add("stack", stack);
        result.add("revealed", GSON.toJsonTree(revealed.get()));
        result.add("choice", choice.get());
        result.add("caster", zones(caster));
        result.add("opponent", zones(opponent));
        result.add("life", GSON.toJsonTree(List.of(caster.getLife(), opponent.getLife())));
        Files.writeString(Path.of(System.getProperty("magicai.duress.output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }

    private static List<String> names(CardCollectionView cards) {
        return cards.stream().map(Card::getName).sorted().toList();
    }

    private static JsonObject zones(Player player) {
        var row = new JsonObject();
        row.add("hand", GSON.toJsonTree(names(player.getCardsIn(ZoneType.Hand))));
        row.add("graveyard", GSON.toJsonTree(names(player.getCardsIn(ZoneType.Graveyard))));
        row.add("exile", GSON.toJsonTree(names(player.getCardsIn(ZoneType.Exile))));
        return row;
    }

    private static SpellAbility announce(Game game, Player player, SpellAbility ability,
            Consumer<SpellAbility> targets) {
        game.getPhaseHandler().setPriority(player);
        ability.setActivatingPlayer(player);
        assertTrue(ability.canPlay() && ability.checkRestrictions(player));
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, targets));
        return game.getStack().peekAbility();
    }

    private static void tap(Game game, Player player, String name, int count) {
        game.getPhaseHandler().setPriority(player);
        for (Card card : player.getCardsIn(ZoneType.Battlefield, name).stream().limit(count).toList()) {
            var ability = card.getSpellAbilities().stream().filter(SpellAbility::isManaAbility)
                    .findFirst().orElseThrow().copy(player);
            assertTrue(ComputerUtil.playNoStack(player, ability, game, false));
        }
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }
}
