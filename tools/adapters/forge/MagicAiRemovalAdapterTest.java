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
/** Project-owned Swords to Plowshares fixtures. Exact input hashes bind the scripted decisions.
 * Compares after-cast and final public states, not complete priority equivalence. */
public class MagicAiRemovalAdapterTest extends AITest {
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
        hashes.put("swordsBears","59e2adadd44a261e092f1e052d2619b32b9834da787c3cf9ebc3675d11ca4e82");
        hashes.put("swordsOwnWurm","5f39071dcf38e9d4196648910999f564e40a238261ff5055cf69b9591550d112");
        hashes.put("swordsTargetDiesInResponse","6d27f6b7fb2c7af3133042fe301f789b33365548c9193ccc86fc5c8b32884819");

        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString()); // Reject any unimplemented input changes.
        boolean self=name.equals("swordsOwnWurm"), response=name.equals("swordsTargetDiesInResponse");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Card plains=addCardToZone("Plains",one,ZoneType.Battlefield);
        Card swords=addCardToZone("Swords to Plowshares",one,ZoneType.Hand);
        Card target=addCardToZone(self?"Craw Wurm":"Grizzly Bears",self?one:two,ZoneType.Battlefield);
        Card mountain=null,bolt=null;
        if(response) {mountain=addCardToZone("Mountain",two,ZoneType.Battlefield);bolt=addCardToZone("Lightning Bolt",two,ZoneType.Hand);}
        SpellAbility mana=plains.getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
        SpellAbility spell=swords.getFirstSpellAbility();spell.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,playing->{playing.resetTargets();playing.setTargetCard(target);}));
        assertEquals(game.getStack().size(),1);
        JsonObject castProjection=new JsonObject();JsonArray beforePlayers=new JsonArray();beforePlayers.add(normalize(one));beforePlayers.add(normalize(two));castProjection.add("players",beforePlayers);
        JsonArray beforeSizes=new JsonArray();beforeSizes.add(one.getCardsIn(ZoneType.Library).size());beforeSizes.add(two.getCardsIn(ZoneType.Library).size());castProjection.add("library_sizes",beforeSizes);castProjection.addProperty("stack_size",game.getStack().size());
        if(response) {
            SpellAbility red=mountain.getManaAbilities().get(0);red.setActivatingPlayer(two);assertTrue(ComputerUtil.playNoStack(two,red,game,false));
            SpellAbility answer=bolt.getFirstSpellAbility();answer.setActivatingPlayer(two);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(two,answer,playing->{playing.resetTargets();playing.setTargetCard(target);}));
        }
        GameSimulator.resolveStack(game,two);
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",game.getStack().size());
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);
        result.add("after_cast",castProjection);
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
