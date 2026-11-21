package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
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

import static org.testng.Assert.*;

public class MagicAiUnableToScreamTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String AURA = "Unable to Scream";
    private static final String BEARS = "Grizzly Bears";
    private static final String VAMPIRE = "Child of Night";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var path = Path.of(System.getProperty("magicai.unable-to-scream.input"));
        JsonParser.parseString(Files.readString(path)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[] {window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility cast(Game game, Player caster, Card spell, Card target) {
        game.getPhaseHandler().setPriority(caster);
        var ability = spell.getFirstSpellAbility();
        ability.setActivatingPlayer(caster);
        assertTrue(ability.canPlay());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, ability, chosen -> {
            assertTrue(chosen.canTarget(target));
            chosen.getTargets().add(target);
        }));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), spell.getId());
        assertTrue(stacked.getTargets().getTargetCards().getFirst().equalsWithGameTimestamp(target));
        return stacked;
    }

    private static JsonObject board(Game game, Player caster, Player opponent, Card subject, Card aura) {
        var result = new JsonObject();
        var target = game.getCardState(subject);
        if (target.isInZone(ZoneType.Battlefield)) {
            assertTrue(target.equalsWithGameTimestamp(subject));
            var value = new JsonObject();
            value.addProperty("artifact", target.isArtifact());
            value.addProperty("creature", target.isCreature());
            value.addProperty("legendary", target.getType().isLegendary());
            var color = target.getColor();
            var colors = new ArrayList<String>();
            if (color.hasWhite()) colors.add("White");
            if (color.hasBlue()) colors.add("Blue");
            if (color.hasBlack()) colors.add("Black");
            if (color.hasRed()) colors.add("Red");
            if (color.hasGreen()) colors.add("Green");
            value.add("colors", JSON.toJsonTree(colors));
            value.add("subtypes", JSON.toJsonTree(target.getType().getCreatureTypes().stream().sorted().toList()));
            value.add("stats", JSON.toJsonTree(List.of(target.getNetPower(), target.getNetToughness())));
            value.addProperty("flying", target.hasKeyword(Keyword.FLYING));
            value.addProperty("lifelink", target.hasKeyword(Keyword.LIFELINK));
            result.add("subject", value);
        } else {
            result.add("subject", JsonNull.INSTANCE);
        }
        var source = game.getCardState(aura);
        if (source.isInZone(ZoneType.Battlefield)) {
            assertTrue(source.getEnchantingCard().equalsWithGameTimestamp(target));
            result.addProperty("attached_to", source.getEnchantingCard().getName());
        } else {
            result.add("attached_to", JsonNull.INSTANCE);
        }
        result.add("graveyard", JSON.toJsonTree(List.of(caster, opponent).stream()
                .map(p -> p.getCardsIn(ZoneType.Graveyard).stream().map(Card::getName).sorted().toList()).toList()));
        result.addProperty("stack_size", game.getStack().size());
        return result;
    }

    @Test(dataProvider = "windows")
    public void unableToScream(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        String variant = window.get("case").getAsString();
        boolean friendly = variant.equals("friendly");
        addCard("Island", caster);
        var aura = addCardToZone(AURA, caster, ZoneType.Hand);
        var subject = addCard(window.get("target").getAsString(), friendly ? caster : opponent);
        long subjectStamp = subject.getGameTimestamp();
        addCard(friendly ? VAMPIRE : BEARS, friendly ? opponent : caster);
        settle(game);

        var result = new JsonObject();
        game.getPhaseHandler().setPriority(caster);
        var printed = aura.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        result.add("initial_targets", JSON.toJsonTree(printed.getTargetRestrictions().getAllCandidates(printed)
                .stream().map(card -> ((Card) card).getName()).sorted().toList()));
        result.add("initial", board(game, caster, opponent, subject, aura));

        if (variant.equals("layers")) {
            for (String land : List.of("Forest", "Snow-Covered Island", "Volcanic Island", "Plains", "Mountain")) {
                addCard(land, caster);
            }
            cast(game, caster, addCardToZone("Giant Growth", caster, ZoneType.Hand), subject);
            resolve(game);
            cast(game, caster, addCardToZone("Jump", caster, ZoneType.Hand), subject);
            resolve(game);
            result.add("before_aura", board(game, caster, opponent, subject, aura));
        }
        if (variant.equals("artifact")) {
            addCard("Mountain", caster);
            var smelt = addCardToZone("Smelt", caster, ZoneType.Hand);
            var ability = smelt.getFirstSpellAbility();
            ability.setActivatingPlayer(caster);
            assertFalse(ability.canTarget(subject));
        }
        if (variant.equals("friendly")) {
            addCard("Snow-Covered Island", caster);
            addCard("Plains", caster);
        }

        var stacked = cast(game, caster, aura, subject);
        long auraStackStamp = stacked.getHostCard().getGameTimestamp();
        assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
        assertFalse(caster.getCardsIn(ZoneType.Hand).contains(aura));
        var actualTarget = stacked.getTargets().getTargetCards().getFirst();
        var announced = new JsonObject();
        announced.addProperty("target", actualTarget.getName());
        announced.addProperty("controller", actualTarget.getController() == caster ? "caster" : "opponent");
        announced.addProperty("mana_value", stacked.getHostCard().getCMC());
        announced.addProperty("mana_paid", stacked.getPayingMana().size());
        announced.addProperty("stack_size", game.getStack().size());
        result.add("cast", announced);
        if (variant.equals("response")) {
            addCard("Mountain", opponent);
            cast(game, opponent, addCardToZone("Lightning Bolt", opponent, ZoneType.Hand), subject);
            resolve(game);
            assertSame(game.getStack().peekAbility(), stacked);
            result.add("after_response", board(game, caster, opponent, subject, aura));
        }
        resolve(game);
        assertNotEquals(game.getCardState(aura).getGameTimestamp(), auraStackStamp);
        if (!variant.equals("response")) result.add("attached", board(game, caster, opponent, subject, aura));

        switch (variant) {
            case "layers":
                cast(game, caster, addCardToZone("Jump", caster, ZoneType.Hand), subject);
                resolve(game);
                result.add("later_grant", board(game, caster, opponent, subject, aura));
                cast(game, caster, addCardToZone("Disenchant", caster, ZoneType.Hand), game.getCardState(aura));
                resolve(game);
                break;
            case "artifact":
                cast(game, caster, caster.getCardsIn(ZoneType.Hand).getFirst(), subject);
                resolve(game);
                break;
            case "friendly":
                cast(game, caster, addCardToZone("Ovinize", caster, ZoneType.Hand), subject);
                resolve(game);
                break;
            default:
                assertEquals(variant, "response");
        }
        result.add("final", board(game, caster, opponent, subject, aura));
        assertTrue(game.getStack().isEmpty());
        if (variant.equals("artifact") || variant.equals("response")) {
            assertNotEquals(game.getCardState(subject).getGameTimestamp(), subjectStamp);
        } else {
            assertEquals(game.getCardState(subject).getGameTimestamp(), subjectStamp);
        }
        Files.writeString(Path.of(System.getProperty("magicai.unable-to-scream.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(result));
    }
}
