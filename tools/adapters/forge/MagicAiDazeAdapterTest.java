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

import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.spellability.SpellAbility;
/** Project-owned Daze fixtures. Exact input hashes bind the scripted decisions.
 * Compares alternative-cast and final public states, not complete priority equivalence. */
public class MagicAiDazeAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();

        String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("dazeDeclined","e0efde9692e863f609e5d49cc395f5f5fa236e79e493650021a407adeb08a27f");
        hashes.put("dazePaidWithLandMana","d1f67a25c6ed983a2065704c9ea03690466a5554ade748990f8cb2decd6ddbbc");

        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString()); // Reject any unimplemented input changes.
        boolean pay=name.equals("dazePaidWithLandMana");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        final JsonObject[] paymentRequest={null};
        one.dangerouslySetController(new PlayerControllerAi(game,one,one.getLobbyPlayer()) {
            @Override public boolean payCostToPreventEffect(forge.game.cost.Cost cost,SpellAbility sa,boolean alreadyPaid,forge.util.collect.FCollectionView<Player> allPayers) {
                assertEquals(sa.getHostCard().getName(),"Daze");assertEquals(sa.getParam("UnlessCost"),"1");
                assertEquals(allPayers.size(),1);assertTrue(allPayers.contains(one));assertFalse(alreadyPaid);
                assertNull(paymentRequest[0]);paymentRequest[0]=new JsonObject();paymentRequest[0].addProperty("actor","One");paymentRequest[0].addProperty("generic",1);
                if(!pay)return false;
                return new forge.game.cost.CostPayment(cost,sa).payComputerCosts(new forge.ai.AiCostDecision(one,sa,true));
            }
        });
        Card mountain=addCardToZone("Mountain",one,ZoneType.Battlefield);
        addCardToZone("Forest",one,ZoneType.Battlefield);
        Card bolt=addCardToZone("Lightning Bolt",one,ZoneType.Hand);
        addCardToZone("Island",two,ZoneType.Battlefield);
        Card daze=addCardToZone("Daze",two,ZoneType.Hand);
        SpellAbility mana=mountain.getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
        SpellAbility boltAbility=bolt.getFirstSpellAbility();boltAbility.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,boltAbility,playing->{playing.resetTargets();playing.getTargets().add(two);}));
        SpellAbility target=game.getStack().peekAbility();
        List<SpellAbility> alternatives=forge.game.GameActionUtil.getAlternativeCosts(daze.getFirstSpellAbility(),two,true);
        assertEquals(alternatives.size(),1);
        SpellAbility answer=alternatives.get(0);answer.setActivatingPlayer(two);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(two,answer,playing->{playing.resetTargets();playing.getTargets().add(target);}));
        assertEquals(game.getStack().size(),2);assertEquals(two.getCardsIn(ZoneType.Hand).size(),1);
        assertEquals(two.getCardsIn(ZoneType.Hand).get(0).getName(),"Island");
        JsonObject castProjection=new JsonObject();JsonArray beforePlayers=new JsonArray();beforePlayers.add(normalize(one));beforePlayers.add(normalize(two));castProjection.add("players",beforePlayers);
        JsonArray beforeSizes=new JsonArray();beforeSizes.add(one.getCardsIn(ZoneType.Library).size());beforeSizes.add(two.getCardsIn(ZoneType.Library).size());castProjection.add("library_sizes",beforeSizes);castProjection.addProperty("stack_size",game.getStack().size());
        // Preserve the targeted spell controller's requested payment choice.
        GameSimulator.resolveStack(game,two);
        assertNotNull(paymentRequest[0]);
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",game.getStack().size());
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);
        result.add("after_cast",castProjection);result.add("payment_request",paymentRequest[0]);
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
