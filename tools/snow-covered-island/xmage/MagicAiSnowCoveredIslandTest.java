package org.mage.test.magicai;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import mage.abilities.Ability;
import mage.abilities.SpellAbility;
import mage.abilities.costs.AlternativeCost;
import mage.abilities.costs.AlternativeCostSourceAbility;
import mage.abilities.costs.Cost;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.game.stack.Spell;
import mage.players.Player;
import mage.target.Target;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Collectors;

import static org.junit.Assert.*;
import static java.util.Collections.singleton;
import static java.util.Collections.singletonList;

public class MagicAiSnowCoveredIslandTest extends CardTestPlayerBase {
    private static final String SNOW = "Snow-Covered Island";
    private static final String SNOW_MOUNTAIN = "Snow-Covered Mountain";
    private static final String DAZE = "Daze";
    private static final String BOLT = "Lightning Bolt";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final Gson GSON = new Gson();
    private List<String> candidates;
    private final JsonObject tax = new JsonObject();
    private UUID dazeCaster;
    private UUID landId;
    private int battlefieldZoneChange;

    @Test
    public void playOne() throws Exception { play(playerA, playerB, "One"); }

    @Test
    public void playTwo() throws Exception { play(playerB, playerA, "Two"); }

    @Test
    public void islandFetchOne() throws Exception { islandFetch(playerA, playerB, "One"); }

    @Test
    public void islandFetchTwo() throws Exception { islandFetch(playerB, playerA, "Two"); }

    @Test
    public void mountainFetchOne() throws Exception { mountainFetch(playerA, playerB, "One"); }

    @Test
    public void mountainFetchTwo() throws Exception { mountainFetch(playerB, playerA, "Two"); }

    @Test
    public void dazeOne() throws Exception { daze(playerA, playerB, "One"); }

    @Test
    public void dazeTwo() throws Exception { daze(playerB, playerA, "Two"); }

    private void play(TestPlayer actor, TestPlayer opponent, String role) throws Exception {
        activePlayer = actor;
        addCard(Zone.HAND, actor, SNOW);
        addCard(Zone.HAND, actor, "Island");
        addCard(Zone.HAND, opponent, SNOW);
        JsonObject result = new JsonObject();

        playLand(1, MAIN, actor, SNOW);
        runCode("special action and land limits", 1, MAIN, actor, (info, player, game) -> {
            Permanent land = land(player, game, SNOW);
            assertEquals(0, game.getStack().size());
            JsonObject afterPlay = new JsonObject();
            afterPlay.add("land", landProjection(land, game, SNOW));
            afterPlay.addProperty("stack_size", game.getStack().size());
            result.add("after_play", afterPlay);

            Player other = game.getPlayer(opponent.getId());
            boolean secondRejected = !player.playLand(hand(player, game, "Island"), game, false);
            boolean otherRejected = !other.playLand(hand(other, game, SNOW), game, false);
            assertTrue(secondRejected);
            assertTrue(otherRejected);
            JsonObject rejected = new JsonObject();
            rejected.addProperty("second_land", secondRejected);
            rejected.addProperty("opposing_turn", otherRejected);
            result.add("rejected", rejected);
        });
        activateManaAbility(1, MAIN, actor, "{T}: Add {U}");
        runCode("immediate blue mana", 1, MAIN, actor, (info, player, game) -> {
            Permanent land = land(player, game, SNOW);
            assertTrue(land.isTapped());
            assertEquals(0, game.getStack().size());
            assertEquals(1, player.getManaPool().getBlue());
            assertEquals(1, player.getManaPool().count());
            JsonObject afterTap = new JsonObject();
            afterTap.addProperty("tapped", land.isTapped());
            afterTap.addProperty("blue", player.getManaPool().getBlue());
            afterTap.addProperty("pool", player.getManaPool().count());
            afterTap.addProperty("stack_size", game.getStack().size());
            result.add("after_tap", afterTap);
        });
        runCode("pool expiry", 1, PhaseStep.BEGIN_COMBAT, actor, (info, player, game) -> {
            assertTrue(player.getManaPool().isEmpty());
            result.addProperty("empty_at_combat", player.getManaPool().isEmpty());
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        write("play", role, result);
    }

    private void islandFetch(TestPlayer actor, TestPlayer opponent, String role) throws Exception {
        fetch(actor, opponent, role, "Flooded Strand", "flooded-strand", SNOW, Arrays.asList("Island", SNOW));
    }

    private void mountainFetch(TestPlayer actor, TestPlayer opponent, String role) throws Exception {
        fetch(actor, opponent, role, "Bloodstained Mire", "bloodstained-mire", SNOW_MOUNTAIN, singletonList(SNOW_MOUNTAIN));
    }

    private void fetch(TestPlayer actor, TestPlayer opponent, String role, String fetch, String window,
                       String choice, List<String> expectedCandidates) throws Exception {
        activePlayer = actor;
        removeAllCardsFromLibrary(actor);
        removeAllCardsFromLibrary(opponent);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, actor, fetch);
        for (String name : Arrays.asList(SNOW, "Island", SNOW_MOUNTAIN, "Forest")) {
            addCard(Zone.LIBRARY, actor, name);
        }
        addCard(Zone.LIBRARY, opponent, SNOW);

        JsonObject result = new JsonObject();
        activateAbility(1, MAIN, actor, "{T}, Pay 1 life");
        runCode("fetch activation", 1, MAIN, actor, (info, player, game) -> {
            boolean inGraveyard = player.getGraveyard().getCards(game).stream()
                    .anyMatch(card -> card.getName().equals(fetch));
            assertTrue(inGraveyard);
            assertEquals(1, game.getStack().size());
            assertEquals(19, player.getLife());
            JsonObject activation = new JsonObject();
            activation.addProperty("life", player.getLife());
            activation.addProperty("source_in_graveyard", inGraveyard);
            activation.addProperty("stack_size", game.getStack().size());
            activation.addProperty("library_size", player.getLibrary().size());
            result.add("activation", activation);
        });
        addTarget(actor, choice);
        waitStackResolved(1, MAIN, actor);
        runCode("fetch resolution", 1, MAIN, actor, (info, player, game) -> {
            assertEquals(0, game.getStack().size());
            assertEquals(3, player.getLibrary().size());
            assertEquals(1, game.getPlayer(opponent.getId()).getLibrary().size());
            JsonObject resolution = new JsonObject();
            resolution.add("land", landProjection(land(player, game, choice), game, choice));
            resolution.addProperty("stack_size", game.getStack().size());
            resolution.addProperty("library_size", player.getLibrary().size());
            result.add("resolution", resolution);
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertEquals(expectedCandidates, candidates);
        result.add("candidates", GSON.toJsonTree(candidates));
        write(window, role, result);
    }

    private void daze(TestPlayer caster, TestPlayer payer, String role) throws Exception {
        activePlayer = payer;
        dazeCaster = caster.getId();
        addCard(Zone.HAND, payer, BOLT);
        addCard(Zone.BATTLEFIELD, payer, "Mountain");
        addCard(Zone.BATTLEFIELD, payer, "Island");
        addCard(Zone.HAND, caster, DAZE);
        addCard(Zone.BATTLEFIELD, caster, SNOW);
        addCard(Zone.BATTLEFIELD, caster, SNOW_MOUNTAIN);
        JsonObject result = new JsonObject();

        castSpell(1, MAIN, payer, BOLT, caster);
        activateManaAbility(1, MAIN, caster, "{T}: Add {U}");
        runCode("return candidates after tapping the Island", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Permanent source = land(player, game, SNOW);
            assertTrue(source.isTapped());
            landId = source.getId();
            battlefieldZoneChange = source.getZoneChangeCounter(game);
            Card daze = hand(player, game, DAZE);
            SpellAbility spell = daze.getSpellAbility().copy();
            spell.setControllerId(player.getId());
            AlternativeCostSourceAbility alternative = daze.getAbilities(game).stream()
                    .filter(AlternativeCostSourceAbility.class::isInstance)
                    .map(AlternativeCostSourceAbility.class::cast).findFirst().orElseThrow(AssertionError::new);
            Cost cost = ((AlternativeCost) alternative.getCosts().get(0)).getCost();
            Target target = cost.getTargets().get(0);
            assertTrue(cost.canPay(spell, spell, player.getId(), game));
            assertEquals(singleton(landId), target.possibleTargets(player.getId(), spell, game));
            Player other = game.getPlayer(payer.getId());
            assertFalse(target.canTarget(player.getId(), land(player, game, SNOW_MOUNTAIN).getId(), spell, game));
            assertFalse(target.canTarget(player.getId(), land(other, game, "Island").getId(), spell, game));
            result.add("eligible_return", GSON.toJsonTree(singletonList(source.getName())));
        });
        castSpell(1, MAIN, caster, DAZE, BOLT, BOLT);
        setChoice(caster, "Cast with alternative cost:");
        setChoice(caster, SNOW);
        runCode("Daze on stack with its alternative cost paid", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(2, game.getStack().size());
            Card returned = hand(player, game, SNOW);
            assertEquals(landId, returned.getId());
            assertEquals(player.getId(), returned.getOwnerId());
            assertTrue(returned.getZoneChangeCounter(game) > battlefieldZoneChange);
            assertFalse(game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                    .anyMatch(card -> card.getName().equals(SNOW)));
            assertEquals(1, player.getManaPool().getBlue());
            JsonObject cast = new JsonObject();
            cast.addProperty("returned", returned.getName());
            cast.addProperty("new_identity", true);
            cast.addProperty("blue_in_pool", player.getManaPool().getBlue());
            cast.addProperty("stack_size", game.getStack().size());
            result.add("after_cast", cast);
        });
        waitStackResolved(1, MAIN, caster);
        runCode("Daze resolved with tax declined", 1, MAIN, caster, (info, player, game) -> {
            boolean boltInGraveyard = inGraveyard(game.getPlayer(payer.getId()), game, BOLT);
            boolean dazeInGraveyard = inGraveyard(player, game, DAZE);
            assertTrue(boltInGraveyard);
            assertTrue(dazeInGraveyard);
            assertEquals(0, game.getStack().size());
            assertEquals(20, player.getLife());
            JsonObject resolution = new JsonObject();
            resolution.addProperty("bolt_in_graveyard", boltInGraveyard);
            resolution.addProperty("daze_in_graveyard", dazeInGraveyard);
            resolution.addProperty("caster_life", player.getLife());
            resolution.addProperty("stack_size", game.getStack().size());
            result.add("resolution", resolution);
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertTrue(tax.has("generic"));
        result.add("tax", tax);
        write("daze", role, result);
    }

    private static boolean inGraveyard(Player player, Game game, String name) {
        return player.getGraveyard().getCards(game).stream().anyMatch(card -> card.getName().equals(name));
    }

    private static Card hand(Player player, Game game, String name) {
        return player.getHand().getCards(game).stream().filter(card -> card.getName().equals(name))
                .findFirst().orElseThrow(() -> new AssertionError(name));
    }

    private static Permanent land(Player player, Game game, String name) {
        return game.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .filter(card -> card.getName().equals(name))
                .findFirst().orElseThrow(() -> new AssertionError(name));
    }

    private static JsonObject landProjection(Permanent land, Game game, String name) {
        assertEquals(name, land.getName());
        assertTrue(land.isLand(game));
        assertTrue(land.isBasic(game));
        assertTrue(land.isSnow(game));
        assertTrue(land.hasSubtype(name.equals(SNOW) ? SubType.ISLAND : SubType.MOUNTAIN, game));
        assertFalse(land.isTapped());
        JsonObject result = new JsonObject();
        result.addProperty("name", land.getName());
        result.addProperty("basic", land.isBasic(game));
        result.addProperty("snow", land.isSnow(game));
        result.addProperty("island", land.hasSubtype(SubType.ISLAND, game));
        result.addProperty("untapped", !land.isTapped());
        return result;
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new Scripted(name, range);
    }

    private class Scripted extends TestPlayer {
        Scripted(String name, RangeOfInfluence range) {
            super(new TestComputerPlayer(name, range));
        }

        Scripted(Scripted other) {
            super(other);
        }

        @Override
        public TestPlayer copy() { return new Scripted(this); }

        @Override
        public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (target.getOriginalTarget() instanceof TargetCardInLibrary) {
                candidates = cards.getCards(game).stream()
                        .filter(card -> target.getFilter().match(card, source.getControllerId(), source, game))
                        .map(Card::getName).sorted().collect(Collectors.toList());
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }

        @Override
        public boolean chooseUse(Outcome outcome, String message, String second,
                                 String trueText, String falseText, Ability source, Game game) {
            if (source != null && DAZE.equals(game.getObject(source).getName()) && message.equals("Pay {1}?")) {
                assertFalse(tax.has("generic"));
                assertEquals(dazeCaster, source.getControllerId());
                Spell target = game.getStack().getSpell(source.getFirstTarget());
                assertEquals(BOLT, target.getName());
                assertEquals(getId(), target.getControllerId());
                assertNotEquals(dazeCaster, getId());
                assertFalse(land(game.getPlayer(getId()), game, "Island").isTapped());
                tax.addProperty("target", target.getName());
                tax.addProperty("generic", 1);
                tax.addProperty("paid", false);
                return false;
            }
            return super.chooseUse(outcome, message, second, trueText, falseText, source, game);
        }
    }

    private static void write(String window, String seat, JsonObject projection) throws Exception {
        Files.write(Paths.get(System.getProperty("magicai.output"), window + "-" + seat + ".json"),
                GSON.toJson(projection).getBytes(StandardCharsets.UTF_8));
    }
}
