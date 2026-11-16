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
import forge.game.spellability.SpellAbility;
/** Project-owned Force of Negation fixtures. Exact input hashes bind the scripted decisions.
 * Compares after-cast and final public states, not complete priority equivalence. */
public class MagicAiNegationAdapterTest extends AITest {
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
        hashes.put("negationArtifact","1509e9e395f2671114e357d7f08fbd21d6f4ba63d7158e98efebbfeb3fb2fd93");
        hashes.put("negationIsCountered","ce977ca01a8fbb303d5d825468f084836dea3c59c6f2e66cfef8661cc7fb9a63");
        hashes.put("negationLostTarget","eeab4158beb519efa8fcf98dae2e330b84a9abbe34801932cd8b513802831829");
        hashes.put("negationManaOwnTurn","41e6a3b1a6b4195719ed14c421bd7236e1da6c2d4e1367621d26f0e80bab3300");
        hashes.put("negationPitchBolt","f5e74b9aeb2279578580d6526604e31e1609720758cb1d43aba9420492f46d6a");
        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean normal=name.equals("negationManaOwnTurn"), counter=name.equals("negationIsCountered") || name.equals("negationLostTarget"), artifact=name.equals("negationArtifact"), lost=name.equals("negationLostTarget");

        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Player caster=normal?two:one, answerPlayer=normal?one:two;
        String targetCard=artifact?"Mishra's Bauble":"Lightning Bolt";
        Card mountain=addCardToZone("Mountain",caster,ZoneType.Battlefield);
        Card bolt=addCardToZone(targetCard,caster,ZoneType.Hand);
        Card force=addCardToZone("Force of Negation",answerPlayer,ZoneType.Hand);
        addCardToZone("Brainstorm",answerPlayer,ZoneType.Hand);
        List<Card> ownIslands=new ArrayList<>(),counterIslands=new ArrayList<>();Card counterspell=null;
        if(normal) for(int i=0;i<3;i++)ownIslands.add(addCardToZone("Island",answerPlayer,ZoneType.Battlefield));
        if(counter) {counterspell=addCardToZone("Counterspell",one,ZoneType.Hand);for(int i=0;i<2;i++)counterIslands.add(addCardToZone("Island",one,ZoneType.Battlefield));}
        if(!artifact) {SpellAbility mana=mountain.getManaAbilities().get(0);mana.setActivatingPlayer(caster);assertTrue(ComputerUtil.playNoStack(caster,mana,game,false));}
        SpellAbility spell=bolt.getFirstSpellAbility();spell.setActivatingPlayer(caster);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster,spell,playing->{playing.resetTargets();if(!artifact)playing.getTargets().add(answerPlayer);}));
        SpellAbility target=game.getStack().peekAbility();
        List<SpellAbility> alternatives=forge.game.GameActionUtil.getAlternativeCosts(force.getFirstSpellAbility(),answerPlayer,true);
        assertEquals(alternatives.size(),normal?0:1);
        for(Card land:ownIslands) {SpellAbility blue=land.getManaAbilities().get(0);blue.setActivatingPlayer(answerPlayer);assertTrue(ComputerUtil.playNoStack(answerPlayer,blue,game,false));}
        SpellAbility answer=normal?force.getFirstSpellAbility():alternatives.get(0);answer.setActivatingPlayer(answerPlayer);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(answerPlayer,answer,playing->{playing.resetTargets();playing.getTargets().add(target);}));
        assertEquals(game.getStack().size(),2);assertEquals(answerPlayer.getLife(),20);assertEquals(answerPlayer.getCardsIn(ZoneType.Exile).size(),normal?0:1);
        JsonObject castProjection=new JsonObject();JsonArray beforePlayers=new JsonArray();beforePlayers.add(normalize(one));beforePlayers.add(normalize(two));castProjection.add("players",beforePlayers);
        JsonArray beforeSizes=new JsonArray();beforeSizes.add(one.getCardsIn(ZoneType.Library).size());beforeSizes.add(two.getCardsIn(ZoneType.Library).size());castProjection.add("library_sizes",beforeSizes);castProjection.addProperty("stack_size",game.getStack().size());
        if(counter) {
            SpellAbility counterTarget=lost?target:game.getStack().peekAbility();
            for(Card land:counterIslands) {SpellAbility blue=land.getManaAbilities().get(0);blue.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,blue,game,false));}
            SpellAbility response=counterspell.getFirstSpellAbility();response.setActivatingPlayer(one);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one,response,playing->{playing.resetTargets();playing.getTargets().add(counterTarget);}));
        }
        GameSimulator.resolveStack(game,two);
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",game.getStack().size());
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);
        result.add("after_cast",castProjection);
        result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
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
        List<String> exile=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Exile))exile.add(card.getName());
        Collections.sort(exile);result.add("exile",gson.toJsonTree(exile));
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));return result;
    }
}
