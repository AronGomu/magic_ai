package forge.ai.simulation;

import com.google.gson.*;
import forge.ai.AITest;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

import forge.game.combat.Combat;
/** Project-owned firstStrikeBoth bridge (Forge infrastructure GPL-3.0).
 * Only the nonbranching one-attacker/one-blocker fixture is accepted. Forge
 * chooses the unique damage assignments. This does not compare priority loops.
 */
public class MagicAiCombatAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();

        assertEquals(3, scenario.get("schema").getAsInt());
        assertEquals("Turns", scenario.get("flow").getAsString());
        assertEquals(JsonParser.parseString("{\"active\":\"One\",\"life\":[20,20],\"objects\":[{\"card\":\"Anaba Bodyguard\",\"owner\":\"One\",\"zone\":\"Battlefield\"},{\"card\":\"Dragon's Eye Sentry\",\"owner\":\"Two\",\"zone\":\"Battlefield\"}]}"), scenario.get("setup"));
        assertEquals(JsonParser.parseString("[{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":{\"DeclareAttackers\":{\"attackers\":[1]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":{\"DeclareBlockers\":{\"blocks\":[{\"blocker\":2,\"attacker\":1}]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":{\"AssignCombatDamage\":{\"assignments\":[{\"source\":1,\"damage\":[{\"recipient\":{\"Object\":2},\"amount\":2}]}]}}},{\"actor\":\"Two\",\"action\":{\"AssignCombatDamage\":{\"assignments\":[{\"source\":2,\"damage\":[{\"recipient\":{\"Object\":1},\"amount\":1}]}]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":{\"AssignCombatDamage\":{\"assignments\":[]}}},{\"actor\":\"Two\",\"action\":{\"AssignCombatDamage\":{\"assignments\":[]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":\"Pass\"}]"), scenario.get("decisions"));

        Game game=initAndCreateGame();
        Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);
        Card attacker=addCardToZone("Anaba Bodyguard",one,ZoneType.Battlefield);
        Card blocker=addCardToZone("Dragon's Eye Sentry",two,ZoneType.Battlefield);
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS,one);
        Combat combat=new Combat(one);game.getPhaseHandler().setCombat(combat);
        combat.addAttacker(attacker,two);attacker.setTapped(true);
        combat.addBlocker(attacker,blocker);combat.setBlocked(attacker,true);
        combat.orderBlockersForDamageAssignment();combat.orderAttackersForDamageAssignment();
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_FIRST_STRIKE_DAMAGE,one,false,1);
        assertTrue(combat.assignCombatDamage(true));combat.dealAssignedDamage();
        game.getAction().checkStateEffects(true);
        assertEquals(attacker.getDamage(),1);assertEquals(blocker.getDamage(),2);
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DAMAGE,one,false,1);
        assertFalse(combat.assignCombatDamage(false));
        game.getAction().checkStateEffects(true);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN2,one);
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",game.getStack().size());

        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);
        Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player) {
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Hand))hand.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Graveyard))graveyard.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Battlefield)) {
            battlefield.add(card.getName()+"|"+card.isTapped());
            if(card.isCreature())creatures.add(card.getName()+"|"+card.getNetPower()+"|"+card.getNetToughness()+"|"+card.getDamage());
        }
        Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);Collections.sort(creatures);
        Gson gson=new Gson();JsonObject result=new JsonObject();result.addProperty("life",player.getLife());
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));return result;
    }
}
