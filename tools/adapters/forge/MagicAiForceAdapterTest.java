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
/** Project-owned Force of Will fixtures. Exact input hashes bind the scripted decisions.
 * Compares after-cast and final public states, not complete priority equivalence. */
public class MagicAiForceAdapterTest extends AITest {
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
        hashes.put("forceCountersBolt","538c570daec30f877ace1e8d225aab802553ea05cb5ebdc796bc639009df9956");
        hashes.put("forceIsCountered","cafabfe376c295ea9472845502d180a6ee2c5a0ce43843312252ffa2b44b724f");
        hashes.put("forcePaysLastLife","89140f76acab614dcfe8c5bb5483c9676fb4ff83234c45a7537d3231eef90017");

        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString()); // Reject any unimplemented input changes.
        boolean last=name.equals("forcePaysLastLife"), counter=name.equals("forceIsCountered");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(last?1:20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Card mountain=addCardToZone("Mountain",one,ZoneType.Battlefield);
        Card bolt=addCardToZone("Lightning Bolt",one,ZoneType.Hand);
        Card force=addCardToZone("Force of Will",two,ZoneType.Hand);
        addCardToZone("Brainstorm",two,ZoneType.Hand);
        Card counterspell=null;List<Card> islands=new ArrayList<>();
        if(counter) {counterspell=addCardToZone("Counterspell",one,ZoneType.Hand);for(int i=0;i<2;i++)islands.add(addCardToZone("Island",one,ZoneType.Battlefield));}
        SpellAbility mana=mountain.getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
        SpellAbility spell=bolt.getFirstSpellAbility();spell.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,playing->{playing.resetTargets();playing.getTargets().add(two);}));
        SpellAbility target=game.getStack().peekAbility();
        List<SpellAbility> alternatives=forge.game.GameActionUtil.getAlternativeCosts(force.getFirstSpellAbility(),two,true);assertEquals(alternatives.size(),1);
        SpellAbility answer=alternatives.get(0);answer.setActivatingPlayer(two);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(two,answer,playing->{playing.resetTargets();playing.getTargets().add(target);}));
        assertEquals(game.getStack().size(),2);assertEquals(two.getLife(),last?0:19);
        assertEquals(two.getCardsIn(ZoneType.Exile).size(),1);
        JsonObject castProjection=new JsonObject();JsonArray beforePlayers=new JsonArray();beforePlayers.add(normalize(one));beforePlayers.add(normalize(two));castProjection.add("players",beforePlayers);
        JsonArray beforeSizes=new JsonArray();beforeSizes.add(one.getCardsIn(ZoneType.Library).size());beforeSizes.add(two.getCardsIn(ZoneType.Library).size());castProjection.add("library_sizes",beforeSizes);castProjection.addProperty("stack_size",game.getStack().size());
        if(counter) {
            SpellAbility forceTarget=game.getStack().peekAbility();
            for(Card land:islands) {SpellAbility blue=land.getManaAbilities().get(0);blue.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,blue,game,false));}
            SpellAbility response=counterspell.getFirstSpellAbility();response.setActivatingPlayer(one);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one,response,playing->{playing.resetTargets();playing.getTargets().add(forceTarget);}));
        }
        GameSimulator.resolveStack(game,two);
        if(last) {
            // Game.onPlayerLost removes the losing player's stack instances even
            // in a duel. This is terminal cleanup: neither spell has resolved.
            assertTrue(game.isGameOver());assertTrue(one.hasWon());assertTrue(two.hasLost());
            assertEquals(one.getLife(),20);assertEquals(two.getLife(),0);
            assertEquals(game.getStack().size(),1);
            assertEquals(game.getStack().peekAbility().getHostCard(),bolt);
            assertTrue(one.getCardsIn(ZoneType.Graveyard).isEmpty());
            assertTrue(two.getCardsIn(ZoneType.Graveyard).isEmpty());
        }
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
