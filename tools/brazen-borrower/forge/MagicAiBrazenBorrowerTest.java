package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.card.CardStateName;
import forge.card.MagicColor;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.combat.CombatUtil;
import forge.game.keyword.Keyword;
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
import java.util.function.Consumer;

import static org.testng.Assert.*;

public class MagicAiBrazenBorrowerTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String BORROWER = "Brazen Borrower";
    private static final String THEFT = "Petty Theft";
    private static final String GROUND = "Grizzly Bears";
    private static final String FLIER = "Ornithopter";
    private static final String PIKER = "Goblin Piker";
    private static final String CRYPT = "Tormod's Crypt";

    @DataProvider(name = "windows")
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(Path.of(System.getProperty("magicai.borrower.input"))))
                .getAsJsonArray().forEach(entry -> {
                    rows.add(new Object[]{entry.getAsJsonObject(), 0});
                    rows.add(new Object[]{entry.getAsJsonObject(), 1});
                });
        return rows.toArray(Object[][]::new);
    }

    @Test(dataProvider = "windows")
    public void borrower(JsonObject input, int seat) throws Exception {
        Game game = initAndCreateGame();
        Player actor = game.getPlayers().get(seat);
        Window window = new Window(game, actor, game.getPlayers().get(1 - seat));
        JsonObject trace = window.run(input);
        String name = input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.borrower.output"), name), JSON.toJson(trace));
    }

    private class Window {
        final Game game;
        final Player actor;
        final Player opponent;

        Window(Game game, Player actor, Player opponent) {
            this.game = game;
            this.actor = actor;
            this.opponent = opponent;
        }

        JsonObject run(JsonObject input) {
            String result = input.get("result").getAsString();
            boolean combat = result.equals("combat");
            boolean target = input.get("target").getAsBoolean();
            game.getPhaseHandler().devModeSet(PhaseType.MAIN1, combat ? opponent : actor);
            Card hand = addCardToZone(BORROWER, actor, ZoneType.Hand);
            Card ground = addCardToZone(GROUND, combat ? opponent : actor, ZoneType.Battlefield);
            addCardToZone("Forest", opponent, ZoneType.Battlefield);
            for (int i = 0; i < input.get("islands").getAsInt(); i++) {
                addCardToZone("Island", actor, ZoneType.Battlefield);
            }
            Card piker = target ? addCardToZone(PIKER, opponent, ZoneType.Battlefield) : null;
            Card crypt = target && !result.equals("availability")
                    ? addCardToZone(CRYPT, opponent, ZoneType.Battlefield) : null;
            Card old = result.equals("resolve") ? addCardToZone(BORROWER, actor, ZoneType.Exile) : null;
            Card flier = combat ? addCardToZone(FLIER, opponent, ZoneType.Battlefield) : null;
            if (result.equals("fizzle")) {
                addCardToZone("Mountain", opponent, ZoneType.Battlefield);
                addCardToZone("Lightning Bolt", opponent, ZoneType.Hand);
            }
            if (result.equals("counter")) {
                addCardToZone("Island", opponent, ZoneType.Battlefield);
                addCardToZone("Island", opponent, ZoneType.Battlefield);
                addCardToZone("Counterspell", opponent, ZoneType.Hand);
            }
            settle();

            SpellAbility theft = hand.getState(CardStateName.Secondary).getSpellAbilities().getFirst();
            theft.setActivatingPlayer(actor);
            List<String> candidates = game.getCardsIn(ZoneType.Battlefield).stream()
                    .filter(theft::canTarget).map(Card::getName).sorted().toList();
            JsonObject trace = new JsonObject();
            JsonObject initial = new JsonObject();
            initial.add("hand", face(hand));
            initial.add("targets", JSON.toJsonTree(candidates));
            initial.add("payable", JSON.toJsonTree(choices(hand, !candidates.isEmpty())));
            trace.add("initial", initial);
            if (result.equals("availability")) return trace;

            if (combat) {
                assertEquals(game.getPhaseHandler().getPlayerTurn(), opponent);
                Card blocker = castBorrower(hand, trace);
                var eligible = new ArrayList<String>();
                for (Card attacker : List.of(ground, flier)) {
                    if (CombatUtil.canBlock(attacker, blocker)) eligible.add(attacker.getName());
                }
                trace.add("blockable_attackers", JSON.toJsonTree(eligible));
                return trace;
            }

            SpellAbility spell = play(form(hand, true), sa -> {
                assertTrue(sa.canTarget(piker));
                sa.getTargets().add(piker);
            });
            assertEquals(spell.getHostCard().getId(), hand.getId());
            assertEquals(spell.getHostCard().getName(), THEFT);
            assertEquals(spell.getTargets().getFirstTargetedCard(), piker);
            JsonObject adventure = new JsonObject();
            adventure.add("stack", face(spell.getHostCard()));
            adventure.add("payment", payment(spell));
            adventure.addProperty("target", spell.getTargets().getFirstTargetedCard().getName());
            trace.add("adventure", adventure);

            if (result.equals("fizzle")) {
                SpellAbility bolt = find(opponent, "Lightning Bolt", ZoneType.Hand).getFirstSpellAbility();
                bolt.setActivatingPlayer(opponent);
                play(bolt, sa -> {
                    assertTrue(sa.canTarget(piker));
                    sa.getTargets().add(piker);
                });
                resolve();
                assertEquals(game.getStack().peekAbility(), spell);
            } else if (result.equals("counter")) {
                SpellAbility counter = find(opponent, "Counterspell", ZoneType.Hand).getFirstSpellAbility();
                counter.setActivatingPlayer(opponent);
                play(counter, sa -> {
                    assertTrue(sa.canTargetSpellAbility(spell));
                    sa.getTargets().add(spell);
                });
                resolve();
            }
            if (!result.equals("counter")) resolve();
            assertTrue(game.getStack().isEmpty());

            boolean success = result.equals("resolve");
            ZoneType finalZone = success ? ZoneType.Exile : ZoneType.Graveyard;
            Card departed = actor.getCardsIn(finalZone).stream().filter(c -> c.getId() == hand.getId())
                    .findFirst().orElseThrow();
            assertEquals(departed.getName(), BORROWER);
            assertNotEquals(departed.getGameTimestamp(), hand.getGameTimestamp());
            assertEquals(departed.isOnAdventure(), success);
            ZoneType targetZone = success ? ZoneType.Hand :
                    (result.equals("fizzle") ? ZoneType.Graveyard : ZoneType.Battlefield);
            Card finalTarget = find(opponent, PIKER, targetZone);
            assertEquals(finalTarget.getId(), piker.getId());
            assertEquals(finalTarget.getOwner(), opponent);
            assertEquals(finalTarget.getGameTimestamp() == piker.getGameTimestamp(), targetZone == ZoneType.Battlefield);
            assertEquals(find(opponent, CRYPT, ZoneType.Battlefield), crypt);
            JsonObject end = new JsonObject();
            end.add("face", face(departed));
            end.addProperty("zone", departed.getZone().getZoneType().name());
            end.add("playable", JSON.toJsonTree(choices(departed, true)));
            end.addProperty("target_zone", finalTarget.getZone().getZoneType().name());
            trace.add("departed", end);
            if (success) {
                assertEquals(choices(old, true), List.of(false, false));
                castBorrower(departed, trace);
                assertEquals(find(actor, BORROWER, ZoneType.Exile), old);
            }
            return trace;
        }

        List<SpellAbility> playable(Card card) {
            return card.getAllPossibleAbilities(actor, true).stream()
                    .filter(SpellAbility::isSpell)
                    .filter(sa -> ComputerUtilCost.canPayCost(sa, actor, false)).toList();
        }

        List<Boolean> choices(Card card, boolean hasTarget) {
            List<SpellAbility> forms = playable(card);
            return List.of(forms.stream().anyMatch(sa -> !sa.isAdventure()),
                    hasTarget && forms.stream().anyMatch(SpellAbility::isAdventure));
        }

        SpellAbility form(Card card, boolean adventure) {
            return playable(card).stream().filter(sa -> sa.isAdventure() == adventure).findFirst().orElseThrow();
        }

        SpellAbility play(SpellAbility ability, Consumer<SpellAbility> target) {
            assertTrue(ComputerUtil.handlePlayingSpellAbility(ability.getActivatingPlayer(), ability, target),
                    ability.toString());
            settle();
            SpellAbility spell = game.getStack().peekAbility();
            assertEquals(spell.getHostCard().getId(), ability.getHostCard().getId());
            return spell;
        }

        Card castBorrower(Card card, JsonObject trace) {
            SpellAbility spell = play(form(card, false), sa -> {});
            JsonObject creature = new JsonObject();
            creature.add("stack", face(spell.getHostCard()));
            creature.add("payment", payment(spell));
            resolve();
            Card permanent = find(actor, BORROWER, ZoneType.Battlefield);
            assertEquals(permanent.getId(), card.getId());
            assertNotEquals(permanent.getGameTimestamp(), card.getGameTimestamp());
            creature.add("stats", JSON.toJsonTree(List.of(permanent.getNetPower(), permanent.getNetToughness())));
            creature.addProperty("flying", permanent.hasKeyword(Keyword.FLYING));
            creature.addProperty("flash", permanent.hasKeyword(Keyword.FLASH));
            trace.add("creature", creature);
            return permanent;
        }

        void resolve() {
            game.getStack().resolveStack();
            settle();
        }

        void settle() {
            game.getAction().checkStateEffects(false, new HashSet<>());
            game.getStack().addAllTriggeredAbilitiesToStack();
        }

        Card find(Player player, String name, ZoneType zone) {
            var matches = player.getCardsIn(zone).stream().filter(c -> name.equals(c.getName())).toList();
            assertEquals(matches.size(), 1, name + " in " + zone);
            return matches.get(0);
        }
    }

    private static JsonObject face(Card card) {
        JsonObject row = new JsonObject();
        row.addProperty("name", card.getName());
        row.addProperty("mana_value", card.getCMC());
        row.addProperty("blue", card.getColor().hasAnyColor(MagicColor.BLUE));
        row.addProperty("creature", card.getType().isCreature());
        row.addProperty("instant", card.getType().isInstant());
        row.add("subtypes", JSON.toJsonTree(card.getType().getSubtypes().stream().sorted().toList()));
        return row;
    }

    private static com.google.gson.JsonArray payment(SpellAbility spell) {
        var mana = new com.google.gson.JsonArray();
        for (byte color : MagicColor.WUBRGC) {
            mana.add(spell.getPayingMana().stream().filter(m -> m.getColor() == color).count());
        }
        return mana;
    }
}
