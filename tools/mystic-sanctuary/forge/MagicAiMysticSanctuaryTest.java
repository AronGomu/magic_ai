package forge.ai;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.replacement.ReplacementEffect;
import forge.game.spellability.SpellAbility;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;
import java.util.stream.Stream;

import static org.testng.Assert.*;

public class MagicAiMysticSanctuaryTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String PREFIX = "magicai.mystic-sanctuary.";
    private static final String LAND = "Mystic Sanctuary";
    private static final String FETCH = "Flooded Strand";
    private static final String CRYPT = "Tormod's Crypt";
    private static final List<String> ISLANDS = List.of("Island", "Snow-Covered Island", "Volcanic Island", "Island");

    @DataProvider
    public Object[][] windows() throws Exception {
        var cases = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty(PREFIX + "input"))))
                .getAsJsonArray().forEach(row -> {
                    for (int seat : new int[]{0, 1}) cases.add(new Object[]{row.getAsJsonObject(), seat});
                });
        return cases.toArray(Object[][]::new);
    }

    private static boolean flag(JsonObject input, String field) {
        return input.has(field) && input.get(field).getAsBoolean();
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false);
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static void activate(Player actor, Card source, ApiType api, Consumer<SpellAbility> target) {
        var game = actor.getGame();
        game.getPhaseHandler().setPriority(actor);
        var ability = source.getSpellAbilities().stream().filter(sa -> sa.getApi() == api).findFirst().orElseThrow();
        ability.setActivatingPlayer(actor);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor, ability, target));
        settle(game);
        assertEquals(game.getStack().peekAbility().getHostCard().getId(), source.getId());
    }

    private static List<String> names(Stream<Card> cards) {
        return cards.map(Card::getName).sorted().toList();
    }

    @Test(dataProvider = "windows")
    public void sanctuary(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var owner = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var fetch = flag(input, "fetch");
        var name = input.get("name").getAsString();
        var role = seat == 0 ? "One" : "Two";
        var targetName = input.has("target") ? input.get("target").getAsString() : null;
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, fetch ? opponent : owner);
        owner.setLife(20, null);
        opponent.setLife(20, null);
        addCardToZone("Mountain", owner, ZoneType.Library);
        var card = addCardToZone(LAND, owner, fetch ? ZoneType.Library : ZoneType.Hand);
        for (String island : ISLANDS.subList(0, input.get("islands").getAsInt())) addCard(island, owner);
        addCard("Island", opponent);
        addCard("Wasteland", owner);
        addCardToZone("Grizzly Bears", owner, ZoneType.Graveyard);
        addCardToZone("Lightning Bolt", opponent, ZoneType.Graveyard);
        if (!flag(input, "no_spells")) {
            addCardToZone("Brainstorm", owner, ZoneType.Graveyard);
            addCardToZone("Ponder", owner, ZoneType.Graveyard);
        }
        if (flag(input, "force_tap")) addCard("Root Maze", opponent);
        var crypt = flag(input, "exile") ? addCard(CRYPT, opponent) : null;

        var trace = new JsonObject();
        trace.add("target_candidates", JSON.toJsonTree(List.of()));
        trace.add("announced_target", JsonNull.INSTANCE);
        trace.add("put_card", JsonNull.INSTANCE);
        owner.dangerouslySetController(new PlayerControllerAi(game, owner, owner.getLobbyPlayer()) {
            @Override
            public ReplacementEffect chooseSingleReplacementEffect(List<ReplacementEffect> effects) {
                if (effects.size() == 1) return super.chooseSingleReplacementEffect(effects);
                assertTrue(flag(input, "force_tap"));
                var sources = names(effects.stream().map(ReplacementEffect::getHostCard));
                System.out.println("MagicAI replacement order " + name + "-" + role + " " + JSON.toJson(sources));
                return effects.stream().filter(effect -> effect.getHostCard().getName().equals("Root Maze"))
                        .findFirst().orElseThrow();
            }

            @Override
            public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin,
                    SpellAbility ability, CardCollection choices, DelayedReveal reveal,
                    String prompt, boolean optional, Player decider) {
                assertTrue(fetch);
                assertSame(decider, owner);
                assertEquals(destination, ZoneType.Battlefield);
                assertEquals(origin, List.of(ZoneType.Library));
                assertEquals(names(choices.stream()), List.of(LAND));
                return choices.getFirst();
            }

            @Override
            public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                for (SpellAbility ability : abilities) {
                    assertEquals(ability.getHostCard().getName(), LAND);
                    assertSame(ability.getActivatingPlayer(), owner);
                    assertEquals(ability.getMinTargets(), 1);
                    assertEquals(ability.getMaxTargets(), 1);
                    var candidates = Stream.concat(owner.getCardsIn(ZoneType.Graveyard).stream(),
                            opponent.getCardsIn(ZoneType.Graveyard).stream()).filter(ability::canTarget).toList();
                    trace.add("target_candidates", JSON.toJsonTree(names(candidates.stream())));
                    if (candidates.isEmpty()) {
                        super.orderAndPlaySimultaneousSa(List.of(ability));
                        continue;
                    }
                    var target = candidates.stream().filter(c -> c.getName().equals(targetName)).findFirst().orElseThrow();
                    ability.resetTargets();
                    ability.getTargets().add(target);
                    assertTrue(game.getStack().hasLegalTargeting(ability));
                    assertTrue(ComputerUtil.playStack(ability, owner, game));
                }
            }

            @Override
            public boolean confirmTrigger(WrappedAbility ability) {
                assertEquals(ability.getHostCard().getName(), LAND);
                assertEquals(ability.getTargets().getTargetCards().getFirst().getName(), targetName);
                boolean put = input.get("put_card").getAsBoolean();
                assertTrue(trace.get("put_card").isJsonNull());
                trace.addProperty("put_card", put);
                return put;
            }
        });
        settle(game);

        if (fetch) {
            var strand = addCard(FETCH, owner);
            activate(owner, strand, ApiType.ChangeZone, sa -> {});
            assertEquals(owner.getLife(), 19);
            assertTrue(owner.getCardsIn(ZoneType.Graveyard).stream().anyMatch(c -> c.getName().equals(FETCH)));
            resolve(game);
        } else {
            assertTrue(owner.canPlayLand(card, false, null));
            assertNotNull(owner.playLand(card, null));
            settle(game);
        }
        var land = owner.getCardsIn(ZoneType.Battlefield).stream()
                .filter(c -> c.getName().equals(LAND)).findFirst().orElseThrow();
        assertSame(land.getController(), owner);
        assertSame(land.getOwner(), owner);
        assertTrue(land.isLand());
        var entry = new JsonObject();
        entry.addProperty("tapped", land.isTapped());
        entry.addProperty("island", land.getType().hasSubtype("Island"));
        entry.addProperty("controller", role);
        entry.addProperty("lands_played", owner.getLandsPlayedThisTurn());
        trace.add("entry", entry);
        assertEquals(game.getStack().size(), targetName == null ? 0 : 1);
        if (targetName != null) {
            var trigger = game.getStack().peekAbility();
            assertTrue(trigger.isTrigger());
            assertSame(trigger.getActivatingPlayer(), owner);
            assertEquals(trigger.getHostCard().getId(), land.getId());
            trace.addProperty("announced_target", trigger.getTargets().getTargetCards().getFirst().getName());
            if (crypt != null) {
                activate(opponent, crypt, ApiType.ChangeZoneAll, sa -> sa.getTargets().add(owner));
                assertEquals(game.getStack().size(), 2);
                resolve(game);
                assertTrue(owner.getCardsIn(ZoneType.Graveyard).isEmpty());
                assertEquals(game.getStack().size(), 1);
            }
            resolve(game);
        }

        var end = new JsonObject();
        end.addProperty("stack_size", game.getStack().size());
        end.addProperty("library_top", owner.getCardsIn(ZoneType.Library).getFirst().getName());
        end.addProperty("controller_life", owner.getLife());
        end.add("controller_graveyard", JSON.toJsonTree(names(owner.getCardsIn(ZoneType.Graveyard).stream())));
        end.add("opponent_graveyard", JSON.toJsonTree(names(opponent.getCardsIn(ZoneType.Graveyard).stream())));
        end.add("controller_exile", JSON.toJsonTree(names(game.getCardsIn(ZoneType.Exile).stream()
                .filter(c -> c.getOwner().equals(owner)))));
        trace.add("final", end);
        Files.writeString(Path.of(System.getProperty(PREFIX + "output"), name + "-" + role + ".json"), JSON.toJson(trace));
    }
}
