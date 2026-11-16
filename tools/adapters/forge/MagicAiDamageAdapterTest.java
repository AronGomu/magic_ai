package forge.ai.simulation;

import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Project-owned fixture bridge using Forge's test infrastructure (GPL-3.0;
 * accompanying LICENSE). Final projections only; not a priority-loop adapter.
 * Spell choices/targets are scripted. Costs are paid through the engine.
 */
public class MagicAiDamageAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();
        assertEquals(scenario.get("schema").getAsInt(),2);
        JsonObject setup=scenario.getAsJsonObject("setup");
        assertEquals(setup.get("active").getAsString(),"One");
        assertEquals(setup.get("life").toString(),"[20,20]");
        Game game=initAndCreateGame();
        Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Set<String> supported=new HashSet<>(Arrays.asList("Mountain","Forest","Lightning Bolt","Craw Wurm","Sejiri Merfolk","Tarmogoyf","Clear a Path"));
        Map<Integer,Card> objects=new HashMap<>();
        int identity=1;
        for(JsonElement element:setup.getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();
            String name=object.get("card").getAsString(),owner=object.get("owner").getAsString(),zone=object.get("zone").getAsString();
            assertTrue(supported.contains(name));assertTrue(owner.equals("One")||owner.equals("Two"));
            assertTrue(zone.equals("Hand")||zone.equals("Battlefield")||zone.equals("Graveyard"));
            objects.put(identity++,addCardToZone(name,owner.equals("One")?one:two,ZoneType.valueOf(zone)));
        }
        game.getAction().checkStateEffects(true);
        JsonArray decisions=scenario.getAsJsonArray("decisions");
        assertTrue(decisions.size()>=6 && (decisions.size()-2)%4==0);
        for(int offset=0;offset<decisions.size()-2;offset+=4) {
            JsonObject tap=decisions.get(offset).getAsJsonObject(),cast=decisions.get(offset+1).getAsJsonObject();
            assertEquals(tap.get("actor").getAsString(),"One");assertEquals(cast.get("actor").getAsString(),"One");
            Card land=objects.get(tap.getAsJsonObject("action").getAsJsonObject("TapForMana").get("source").getAsInt());
            assertNotNull(land);assertEquals(land.getName(),"Mountain");assertEquals(land.getController(),one);
            assertTrue(land.isInZone(ZoneType.Battlefield));assertFalse(land.isTapped());
            SpellAbility mana=land.getManaAbilities().get(0);mana.setActivatingPlayer(one);
            assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
            JsonObject choice=cast.getAsJsonObject("action").getAsJsonObject("Cast");
            assertEquals(choice.get("payment").toString(),"[0,0,0,1,0,0]");
            Card spell=objects.get(choice.get("spell").getAsInt());
            assertNotNull(spell);assertEquals(spell.getName(),"Lightning Bolt");assertTrue(spell.isInZone(ZoneType.Hand));assertEquals(spell.getOwner(),one);
            SpellAbility ability=spell.getFirstSpellAbility();ability.setActivatingPlayer(one);
            JsonObject target=choice.getAsJsonObject("target");assertEquals(target.size(),1);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one,ability,playing->{
                playing.resetTargets();
                if(target.has("Player")) {
                    String actor=target.get("Player").getAsString();assertTrue(actor.equals("One")||actor.equals("Two"));
                    playing.getTargets().add(actor.equals("One")?one:two);
                } else {
                    Card creature=objects.get(target.get("Object").getAsInt());
                    assertNotNull(creature);assertTrue(creature.isInZone(ZoneType.Battlefield));assertTrue(creature.isCreature());
                    playing.setTargetCard(creature);
                }
            }));
            assertPass(decisions,offset+2,"One");assertPass(decisions,offset+3,"Two");
            GameSimulator.resolveStack(game,two);
        }
        assertPass(decisions,decisions.size()-2,"One");assertPass(decisions,decisions.size()-1,"Two");
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",game.getStack().size());
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);
        Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private void assertPass(JsonArray decisions,int index,String actor) {
        JsonObject decision=decisions.get(index).getAsJsonObject();assertEquals(decision.get("actor").getAsString(),actor);assertEquals(decision.get("action").getAsString(),"Pass");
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
