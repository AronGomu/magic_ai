package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import org.apache.commons.lang3.tuple.ImmutablePair;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Exact-input Heat bridge: original damage calculation and Channeler triggers. */
public class MagicAiHeatAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    private JsonObject projection(Game game,Player one,Player two) {
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("heatNoDelirium","6f3b9e70558e8df781e27f59bd339fa9d8bb5ac146c44b05ed45cf4119413668");
        hashes.put("heatStifled","f5525ec3337841872c92a08e8e8e31e85dbb9383760bf91bd4f1fa901fb95d05");
        hashes.put("heatSurveilDelirium","0e51592540cdbbbb99b183bd2b9376de93a86b8e849eb3577ca496021810d956");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean trigger=!name.equals("heatNoDelirium"),counter=name.equals("heatStifled");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Map<Integer,Card> objects=new HashMap<>();int id=1;
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();Player owner=object.get("owner").getAsString().equals("One")?one:two;
            Card card=addCardToZone(object.get("card").getAsString(),owner,ZoneType.valueOf(object.get("zone").getAsString()));
            card.setSickness(false);objects.put(id++,card);
        }
        game.getAction().checkStateEffects(false,new HashSet<>());
        JsonObject result;
            final JsonObject[] request={null};
            one.dangerouslySetController(new PlayerControllerAi(game,one,one.getLobbyPlayer()) {
                @Override public ImmutablePair<CardCollection,CardCollection> arrangeForSurveil(CardCollection top) {
                    assertNull(request[0]);assertFalse(counter);assertTrue(trigger);assertEquals(top.size(),1);assertEquals(top.get(0).getName(),"Lightning Bolt");
                    request[0]=new JsonObject();request[0].addProperty("actor","One");JsonArray cards=new JsonArray();for(Card c:top)cards.add(c.getName());request[0].add("cards",cards);
                    return new ImmutablePair<>(new CardCollection(),new CardCollection(top));
                }
            });
            SpellAbility mana=objects.get(1).getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
            SpellAbility heat=objects.get(2).getFirstSpellAbility();heat.setActivatingPlayer(one);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one,heat,playing->{playing.resetTargets();playing.getTargets().add(objects.get(3));}));
            game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
            assertEquals(game.getStack().size(),trigger?2:1);assertNull(request[0]);JsonObject afterCast=projection(game,one,two);
            if(counter) {
                SpellAbility target=game.getStack().peekAbility();
                SpellAbility blue=objects.get(9).getManaAbilities().get(0);blue.setActivatingPlayer(two);assertTrue(ComputerUtil.playNoStack(two,blue,game,false));
                SpellAbility stifle=objects.get(10).getFirstSpellAbility();stifle.setActivatingPlayer(two);
                assertTrue(ComputerUtil.handlePlayingSpellAbility(two,stifle,playing->{playing.resetTargets();playing.getTargets().add(target);}));
            }
            JsonObject afterTrigger=null;
            if(trigger) {
                // Resolve only Surveil/Stifle; Heat remains on the stack.
                game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
                assertEquals(game.getStack().size(),1);afterTrigger=projection(game,one,two);
            }
            if(counter || !trigger)assertNull(request[0]);else assertNotNull(request[0]);
            GameSimulator.resolveStack(game,two);
            result=projection(game,one,two);result.add("after_cast",afterCast);
            if(trigger)result.add("after_trigger",afterTrigger);
            result.add("surveil_request",request[0]==null?JsonNull.INSTANCE:request[0]);
        result.addProperty("scenario",name);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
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
