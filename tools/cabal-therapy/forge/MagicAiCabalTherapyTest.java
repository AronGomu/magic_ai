package forge.ai.simulation;

import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.StaticData;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.card.ICardFace;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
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
import java.util.Locale;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.Consumer;
import java.util.function.Predicate;
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiCabalTherapyTest extends AITest {
    private static final String THERAPY = "Cabal Therapy";
    private static final String SACRIFICE = "Grizzly Bears";

    @DataProvider
    public Object[][] windows() throws Exception {
        var inputs = JsonParser.parseString(Files.readString(
                Path.of(System.getProperty("magicai.cabal.input")))).getAsJsonArray();
        return inputs.asList().stream().flatMap(window -> Stream.of(
                new Object[]{window.getAsJsonObject(), 0},
                new Object[]{window.getAsJsonObject(), 1})).toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void therapy(JsonObject input, int seat) throws Exception {
        Game game = initAndCreateGame();
        Player actor = game.getRegisteredPlayers().get(seat);
        Player opponent = game.getRegisteredPlayers().get(1 - seat);
        actor.setLife(20, null);
        opponent.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);
        Player target = input.get("self_target").getAsBoolean() ? actor : opponent;
        ZoneType origin = ZoneType.valueOf(input.get("origin").getAsString());
        boolean flashback = origin == ZoneType.Graveyard;
        Card original = addCardToZone(THERAPY, actor, origin);
        Card sacrifice = addCardToZone(SACRIFICE, actor, ZoneType.Battlefield);
        for (var card : input.getAsJsonArray("hand")) {
            addCardToZone(card.getAsString(), target, ZoneType.Hand);
        }
        addCardToZone("Swamp", actor, ZoneType.Battlefield);
        for (int i = 0; i < 3; i++) addCardToZone("Island", opponent, ZoneType.Battlefield);
        String response = input.has("response") ? input.get("response").getAsString() : null;
        Card answer = response == null ? null : addCardToZone(response, opponent, ZoneType.Hand);
        settle(game);

        String choice = input.get("chosen").isJsonNull() ? null : input.get("chosen").getAsString();
        var chosen = new AtomicReference<String>();
        var revealed = new AtomicReference<>(List.<String>of());
        for (Player player : List.of(actor, opponent)) {
            player.dangerouslySetController(new PlayerControllerAi(game, player, player.getLobbyPlayer()) {
                @Override public String chooseCardName(SpellAbility ability, Predicate<ICardFace> validFace,
                        String valid, String message) {
                    assertEquals(player, actor);
                    assertEquals(ability.getHostCard().getName(), THERAPY);
                    assertNotNull(choice);
                    assertTrue(StaticData.instance().getCommonCards().streamAllFaces().anyMatch(face ->
                            face.getName().equals(choice) && validFace.test(face)));
                    assertTrue(chosen.compareAndSet(null, choice));
                    return choice;
                }

                @Override public CardCollectionView choosePermanentsToSacrifice(SpellAbility ability,
                        int min, int max, CardCollectionView candidates, String message) {
                    assertTrue(flashback);
                    assertEquals(min, 1);
                    assertEquals(max, 1);
                    assertTrue(candidates.contains(sacrifice));
                    return new CardCollection(sacrifice);
                }

                @Override public void reveal(CardCollectionView cards, ZoneType zone, Player owner,
                        String message, boolean suffix) {
                    assertEquals(owner, target);
                    assertEquals(zone, ZoneType.Hand);
                    assertNotNull(chosen.get());
                    revealed.set(names(cards));
                }
            });
        }
        if (!flashback) tap(game, actor, "Swamp", 1);
        SpellAbility ability = flashback
                ? original.getAllPossibleAbilities(actor, false).stream().filter(SpellAbility::isFlashback)
                    .findFirst().orElseThrow()
                : original.getFirstSpellAbility();
        SpellAbility announced = announce(game, actor, ability, playing -> {
            var discard = playing.getSubAbility();
            assertTrue(discard.canTarget(target));
            discard.getTargets().add(target);
        });
        Card stacked = announced.getHostCard();
        long stackTimestamp = stacked.getGameTimestamp();
        assertEquals(stacked.getId(), original.getId());
        // Forge creates a new stack object while retaining the prior game timestamp.
        assertNotSame(stacked, original);
        assertTrue(actor.getCardsIn(origin, THERAPY).isEmpty());
        assertTrue(stacked.isInZone(ZoneType.Stack));
        assertNull(chosen.get());
        assertTrue(revealed.get().isEmpty());
        var result = new JsonObject();
        var stack = new JsonObject();
        stack.addProperty("self_target", announced.getSubAbility().getTargets().getTargetPlayers().iterator().next().equals(actor));
        stack.addProperty("mana_value", stacked.getCMC());
        stack.addProperty("mana_paid", announced.getPayingMana() == null ? 0 : announced.getPayingMana().size());
        stack.addProperty("sacrificed", !actor.getCardsIn(ZoneType.Graveyard, SACRIFICE).isEmpty());
        result.add("stack", stack);
        if (answer != null) {
            tap(game, opponent, "Island", response.equals("Counterspell") ? 2 : 3);
            announce(game, opponent, answer.getFirstSpellAbility(), playing -> {
                assertTrue(playing.canTargetSpellAbility(announced));
                playing.getTargets().add(announced);
            });
        }
        resolve(game);
        assertTrue(game.getStack().isEmpty());
        ZoneType destination = flashback ? ZoneType.Exile : ZoneType.Graveyard;
        Card finished = actor.getCardsIn(destination, THERAPY).get(0);
        assertEquals(finished.getId(), stacked.getId());
        assertNotEquals(finished.getGameTimestamp(), stackTimestamp);
        assertEquals(chosen.get(), choice);
        result.addProperty("destination", destination.name().toUpperCase(Locale.ROOT));
        result.addProperty("named", chosen.get());
        var gson = new com.google.gson.Gson();
        result.add("revealed", gson.toJsonTree(revealed.get()));
        result.add("hand", gson.toJsonTree(names(target.getCardsIn(ZoneType.Hand))));
        result.add("discarded", gson.toJsonTree(names(target.getCardsIn(ZoneType.Graveyard)).stream()
                .filter(card -> !card.equals(THERAPY) && !card.equals(response)).toList()));
        Files.writeString(Path.of(System.getProperty("magicai.cabal.output"),
                input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), result.toString());
    }

    private static List<String> names(CardCollectionView cards) {
        return cards.stream().map(Card::getName).sorted().toList();
    }

    private static SpellAbility announce(Game game, Player player, SpellAbility ability,
            Consumer<SpellAbility> target) {
        game.getPhaseHandler().setPriority(player);
        ability.setActivatingPlayer(player);
        assertTrue(ability.canPlay() && ability.checkRestrictions(player));
        assertTrue(ComputerUtil.handlePlayingSpellAbility(player, ability, target));
        return game.getStack().peekAbility();
    }

    private static void tap(Game game, Player player, String name, int count) {
        game.getPhaseHandler().setPriority(player);
        for (var card : player.getCardsIn(ZoneType.Battlefield, name).stream().limit(count).toList()) {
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
