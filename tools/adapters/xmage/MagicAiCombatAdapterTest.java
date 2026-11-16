package org.mage.test.magicai;

import com.google.gson.*;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;

/** One original firstStrikeBoth scenario; reference scheduler handles passes.
 * The bridge rejects other inputs. Final projection only, not priority equivalence.
 * Adapted intent: XMage FirstStrikeTest.firstStrikeBoth (MIT, pinned revision).
 */
@RunWith(Parameterized.class)
public class MagicAiCombatAdapterTest extends CardTestPlayerBase {
    private final Path input;
    public MagicAiCombatAdapterTest(Path input) { this.input=input; }
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();

        assertEquals(3, scenario.get("schema").getAsInt());
        assertEquals("Turns", scenario.get("flow").getAsString());
        assertEquals(JsonParser.parseString("{\"active\":\"One\",\"life\":[20,20],\"objects\":[{\"card\":\"Anaba Bodyguard\",\"owner\":\"One\",\"zone\":\"Battlefield\"},{\"card\":\"Dragon's Eye Sentry\",\"owner\":\"Two\",\"zone\":\"Battlefield\"}]}"), scenario.get("setup"));
        assertEquals(JsonParser.parseString("[{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":{\"DeclareAttackers\":{\"attackers\":[1]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":{\"DeclareBlockers\":{\"blocks\":[{\"blocker\":2,\"attacker\":1}]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":{\"AssignCombatDamage\":{\"assignments\":[{\"source\":1,\"damage\":[{\"recipient\":{\"Object\":2},\"amount\":2}]}]}}},{\"actor\":\"Two\",\"action\":{\"AssignCombatDamage\":{\"assignments\":[{\"source\":2,\"damage\":[{\"recipient\":{\"Object\":1},\"amount\":1}]}]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":{\"AssignCombatDamage\":{\"assignments\":[]}}},{\"actor\":\"Two\",\"action\":{\"AssignCombatDamage\":{\"assignments\":[]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"}]"), scenario.get("decisions"));

        addCard(Zone.BATTLEFIELD, playerA, "Anaba Bodyguard");
        addCard(Zone.BATTLEFIELD, playerB, "Dragon's Eye Sentry");
        attack(1, playerA, "Anaba Bodyguard", playerB);
        block(1, playerB, "Dragon's Eye Sentry", "Anaba Bodyguard");
        checkDamage("first strike A",1,PhaseStep.FIRST_COMBAT_DAMAGE,playerA,"Anaba Bodyguard",1);
        checkDamage("first strike B",1,PhaseStep.FIRST_COMBAT_DAMAGE,playerB,"Dragon's Eye Sentry",2);
        setStrictChooseMode(true);
        setStopAt(1,PhaseStep.POSTCOMBAT_MAIN);
        execute();
        JsonArray players=new JsonArray();
        players.add(normalize(currentGame.getPlayer(playerA.getId())));
        players.add(normalize(currentGame.getPlayer(playerB.getId())));
        JsonObject result=new JsonObject();
        result.addProperty("scenario",scenario.get("name").getAsString());
        result.add("players",players);
        result.addProperty("stack_size",currentGame.getStack().size());

        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);
        Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player) {
        JsonObject result=new JsonObject();
        result.addProperty("life",player.getLife());
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getHand().getCards(currentGame))hand.add(card.getName());
        for(Card card:player.getGraveyard().getCards(currentGame))graveyard.add(card.getName());
        for(Permanent permanent:currentGame.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName()+"|"+permanent.isTapped());
            if(permanent.isCreature(currentGame))creatures.add(permanent.getName()+"|"+permanent.getPower().getValue()+"|"+permanent.getToughness().getValue()+"|"+permanent.getDamage());
        }
        Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        return result;
    }
}
