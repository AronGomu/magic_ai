package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.GameEntity;
import forge.game.card.Card;
import forge.game.cost.Cost;
import forge.game.keyword.Keyword;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.spellability.AbilitySub;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

import static org.testng.Assert.*;

/** Authored response branches using the pinned Forge rules. */
public class ForgeCutterResponseTest extends AITest {
    private static final String CUTTER = "Cori-Steel Cutter";
    private static final String BOLT = "Lightning Bolt";
    private static final Gson JSON = new GsonBuilder().setPrettyPrinting().create();

    @Test
    public void destroyBeforeFlurry() throws Exception {
        runBranch("destroy");
    }

    @Test
    public void counterSecondSpell() throws Exception {
        runBranch("counter");
    }

    private void runBranch(String branch) throws Exception {
        Scenario s = new Scenario(branch);
        s.tap(s.one, 1);
        s.cast(s.spell(3), ability -> ability.getTargets().add(s.two));
        s.resolve();
        s.tap(s.one, 2);
        SpellAbility bolt = s.spell(4);
        s.cast(bolt, ability -> ability.getTargets().add(s.two));
        s.point("flurry", 2);
        if (branch.equals("destroy")) {
            s.tap(s.two, 5);
            s.tap(s.two, 6);
            s.cast(s.spell(7), ability -> {
                SpellAbility selected = ability.getSubAbility();
                assertNotNull(selected);
                assertTrue(selected.canTarget(s.objects.get(0)));
                selected.getTargets().add(s.objects.get(0));
            });
        } else {
            List<SpellAbility> alternatives = GameActionUtil.getAlternativeCosts(s.spell(6), s.two, true);
            assertEquals(alternatives.size(), 1);
            SpellAbility target = s.game.getStack().getSpellMatchingHost(bolt.getHostCard());
            assertNotNull(target);
            s.cast(alternatives.get(0), ability -> ability.getTargets().add(target));
            assertEquals(s.two.getCardsIn(ZoneType.Hand).get(0).getName(), "Island");
        }
        s.point("response", 3);
        s.resolve();
        s.point("response_resolved", branch.equals("destroy") ? 2 : 1);
        s.resolve();
        if (branch.equals("destroy")) {
            s.resolve();
        }
        s.point("finished", 0);
        Files.writeString(Path.of(System.getProperty("magicai.card06.output"), branch + ".json"),
                JSON.toJson(s.trace) + "\n");
    }

    private final class Scenario {
        final Game game = initAndCreateGame();
        final Player one = game.getPlayers().get(0);
        final Player two = game.getPlayers().get(1);
        final JsonObject trace = new JsonObject();
        final List<Card> objects = new ArrayList<>();

        Scenario(String branch) throws Exception {
            JsonObject input = JsonParser.parseString(Files.readString(
                    Path.of(System.getProperty("magicai.card06.input")))).getAsJsonObject();
            JsonObject setup = input.getAsJsonObject("setup");
            one.setLife(setup.getAsJsonArray("life").get(0).getAsInt(), null);
            two.setLife(setup.getAsJsonArray("life").get(1).getAsInt(), null);
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, one);
            JsonArray rows = setup.getAsJsonArray("objects");
            rows.addAll(input.getAsJsonArray(branch));
            for (JsonElement row : rows) {
                JsonObject object = row.getAsJsonObject();
                Player owner = object.get("owner").getAsString().equals("One") ? one : two;
                objects.add(addCardToZone(object.get("card").getAsString(), owner,
                        ZoneType.valueOf(object.get("zone").getAsString())));
            }
            for (Player player : List.of(one, two)) {
                player.dangerouslySetController(new PlayerControllerAi(game, player, player.getLobbyPlayer()) {
                    @Override
                    public List<AbilitySub> chooseModeForAbility(SpellAbility sa, List<AbilitySub> offered,
                                                                 int min, int count, boolean repeat) {
                        assertSame(player, two);
                        assertEquals(sa.getHostCard().getName(), "Abrade");
                        AbilitySub selected = sa.getAdditionalAbilityList("Choices").get(1);
                        assertTrue(offered.contains(selected));
                        assertFalse(trace.has("mode"));
                        trace.add("mode", JSON.toJsonTree(List.of("Two", 1)));
                        return new ArrayList<>(List.of(selected));
                    }

                    @Override
                    public <T extends GameEntity> T chooseSingleEntityForEffect(
                            FCollectionView<T> options, DelayedReveal reveal, SpellAbility sa, String title,
                            boolean optional, Player related, Map<String, Object> params) {
                        assertSame(player, one);
                        assertEquals(sa.getHostCard().getName(), CUTTER);
                        assertEquals(options.size(), 1);
                        assertEquals(options.get(0).getName(), "Monk Token");
                        return options.get(0);
                    }

                    @Override
                    public boolean confirmAction(SpellAbility sa, PlayerActionConfirmMode mode, String message,
                                                 List<String> options, Card shown, Map<String, Object> params) {
                        assertSame(player, one);
                        assertEquals(sa.getHostCard().getName(), CUTTER);
                        assertTrue(sa.hasParam("Optional"));
                        assertFalse(trace.has("attach"));
                        trace.add("attach", JSON.toJsonTree(List.of("One", CUTTER, "Monk Token", true)));
                        return true;
                    }

                    @Override
                    public boolean payCostToPreventEffect(Cost cost, SpellAbility sa, boolean alreadyPaid,
                                                          FCollectionView<Player> payers) {
                        assertSame(player, one);
                        assertEquals(sa.getHostCard().getName(), "Daze");
                        assertEquals(sa.getParam("UnlessCost"), "1");
                        assertEquals(payers.size(), 1);
                        assertTrue(payers.contains(one));
                        assertFalse(alreadyPaid);
                        trace.add("tax", JSON.toJsonTree(List.of("One", 1, false)));
                        return false;
                    }
                });
            }
            update();
        }

        SpellAbility spell(int index) {
            Card card = objects.get(index);
            SpellAbility ability = card.getFirstSpellAbility();
            ability.setActivatingPlayer(card.getOwner());
            return ability;
        }

        void cast(SpellAbility ability, Consumer<SpellAbility> target) {
            assertTrue(ComputerUtil.handlePlayingSpellAbility(ability.getActivatingPlayer(), ability, playing -> {
                target.accept(playing);
                assertTrue(game.getStack().hasLegalTargeting(playing));
            }));
            update();
        }

        void tap(Player actor, int index) {
            SpellAbility mana = objects.get(index).getManaAbilities().get(0);
            mana.setActivatingPlayer(actor);
            assertTrue(ComputerUtil.playNoStack(actor, mana, game, false));
        }

        void resolve() {
            game.getStack().resolveStack();
            update();
        }

        void update() {
            game.getAction().checkStateEffects(false, new HashSet<>());
            game.getStack().addAllTriggeredAbilitiesToStack();
        }

        void point(String label, int size) {
            assertEquals(game.getStack().size(), size);
            JsonObject state = new JsonObject();
            state.add("counts", JSON.toJsonTree(List.of(one.getSpellsCastThisTurn(), two.getSpellsCastThisTurn())));
            state.add("life", JSON.toJsonTree(List.of(one.getLife(), two.getLife())));
            state.addProperty("stack_size", size);
            state.addProperty("cutter_on_board", game.getCardsIn(ZoneType.Battlefield).stream().anyMatch(c -> c.getName().equals(CUTTER)));
            state.addProperty("bolts_in_graveyard", one.getCardsIn(ZoneType.Graveyard).stream().filter(c -> c.getName().equals(BOLT)).count());
            JsonArray tokens = new JsonArray();
            for (Card token : game.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isToken).toList()) {
                assertSame(token.getOwner(), one);
                assertSame(token.getController(), one);
                assertTrue(token.isCreature());
                assertTrue(token.getColor().hasWhite() && token.getColor().isMonoColor());
                assertTrue(token.getType().hasSubtype("Monk"));
                tokens.add(JSON.toJsonTree(List.of(token.getName(), token.getNetPower(), token.getNetToughness(),
                        token.hasKeyword(Keyword.PROWESS), token.hasKeyword(Keyword.HASTE), token.hasKeyword(Keyword.TRAMPLE))));
            }
            state.add("tokens", tokens);
            trace.add(label, state);
        }
    }
}
