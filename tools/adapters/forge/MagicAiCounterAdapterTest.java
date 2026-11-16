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
/** Project-owned Counterspell/Lightning Bolt fixture. Exact input shape only;
 * final projection, not intermediate priority equivalence. */
public class MagicAiCounterAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();

        assertEquals(3,scenario.get("schema").getAsInt());
        assertEquals("Turns",scenario.get("flow").getAsString());
        assertEquals(JsonParser.parseString("{\"active\":\"One\",\"life\":[20,20],\"objects\":[{\"card\":\"Mountain\",\"owner\":\"One\",\"zone\":\"Battlefield\"},{\"card\":\"Island\",\"owner\":\"Two\",\"zone\":\"Battlefield\"},{\"card\":\"Island\",\"owner\":\"Two\",\"zone\":\"Battlefield\"},{\"card\":\"Lightning Bolt\",\"owner\":\"One\",\"zone\":\"Hand\"},{\"card\":\"Counterspell\",\"owner\":\"Two\",\"zone\":\"Hand\"}]}"),scenario.get("setup"));
        assertEquals(JsonParser.parseString("[{\"actor\":\"One\",\"action\":{\"TapForMana\":{\"source\":1}}},{\"actor\":\"One\",\"action\":{\"Cast\":{\"spell\":4,\"target\":{\"Player\":\"Two\"},\"payment\":[0,0,0,1,0,0]}}},{\"actor\":\"One\",\"action\":\"Pass\"},{\"actor\":\"Two\",\"action\":{\"TapForMana\":{\"source\":2}}},{\"actor\":\"Two\",\"action\":{\"TapForMana\":{\"source\":3}}},{\"actor\":\"Two\",\"action\":{\"Cast\":{\"spell\":5,\"target\":{\"Object\":6},\"payment\":[0,2,0,0,0,0]}}},{\"actor\":\"Two\",\"action\":\"Pass\"},{\"actor\":\"One\",\"action\":\"Pass\"}]"),scenario.get("decisions"));
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Card mountain=addCardToZone("Mountain",one,ZoneType.Battlefield);
        Card island1=addCardToZone("Island",two,ZoneType.Battlefield),island2=addCardToZone("Island",two,ZoneType.Battlefield);
        Card bolt=addCardToZone("Lightning Bolt",one,ZoneType.Hand),counter=addCardToZone("Counterspell",two,ZoneType.Hand);
        SpellAbility mana=mountain.getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
        SpellAbility boltAbility=bolt.getFirstSpellAbility();boltAbility.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,boltAbility,playing->{playing.resetTargets();playing.getTargets().add(two);}));
        SpellAbility target=game.getStack().peekAbility();
        for(Card land:Arrays.asList(island1,island2)) {SpellAbility blue=land.getManaAbilities().get(0);blue.setActivatingPlayer(two);assertTrue(ComputerUtil.playNoStack(two,blue,game,false));}
        SpellAbility counterAbility=counter.getFirstSpellAbility();counterAbility.setActivatingPlayer(two);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(two,counterAbility,playing->{playing.resetTargets();playing.getTargets().add(target);}));
        GameSimulator.resolveStack(game,one);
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
