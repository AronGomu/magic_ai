package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import forge.game.spellability.*;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Original Essence Warden entry triggers and life gain; derived from project-owned Thrull/Drake triggers, target candidates and exchange/sacrifice execution. */
public class MagicAiEntryAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private void resolveTop(Game game){game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
    private JsonObject projection(Game game,Player one,Player two){
        JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));result.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Card p:game.getCardsIn(ZoneType.Battlefield))owners.add(p.getName()+"|"+(p.getOwner()==one?"One":"Two")+"|"+(p.getController()==one?"One":"Two"));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));List<String> controllers=new ArrayList<>();for(forge.game.spellability.SpellAbilityStackInstance item:game.getStack())controllers.add(item.getSpellAbility().getActivatingPlayer()==one?"One":"Two");Collections.reverse(controllers);result.add("stack_controllers",new Gson().toJsonTree(controllers));return result;
    }
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("wardenAPNAP","35c1f8087a9fdb48bbcc342d27c659fd1d575f6aaa9c55a61feeb2f212ec0505");
        hashes.put("wardenDiesAfter","589e0c2269e61b3f4aa11cb15c9230e4879903bb1f79e4f21897ee2ebffb87fb");
        hashes.put("wardenDiesBefore","b1f1ce3d8aab5024d886163ed41c75a1b350cd0709535d994534bf3b2e3cc3ee");
        hashes.put("wardenEnteringThrull","ba9215ec4a58ed72c323d3f1e171e2195a3b8259b7f1fddc5bcedb5e51022971");
        hashes.put("wardenOpponent","76b2eebebf2b5579c608efbec11ead6e1c2162d14c0a44da139cb5ab080878d3");
        hashes.put("wardenOrb","b95aeb804c754d15c72d972b55178b90770c77617b292c8b38182c714c365ef8");
        hashes.put("wardenOwn","7071b5dacc42e616b526a3728ce0cfb69b3980086ece6eba997a96b936a26723");
        hashes.put("wardenSelf","da12036be5aee48d9f11d00a4375bfed2adf81d572f0374ce6b3a8e4afdeb1e7");
        hashes.put("wardenThrull","9ce5a804c7b1b2ec5a7e4f3f63df4ee33eb9ba5b1775b617a398a64875f672cf");
        hashes.put("wardenTokens","fc3c28e07c2e0f33ab99a06c95ac62e00746777733b338f4594dab54b572d99a");
        hashes.put("wardenTokensSuppressed","1f027e7f124a9a66aa3c6c71f669c225ff2357a9ee57b4a2907ac15cf4d9e4a3");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();Card card=addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString()));card.setSickness(false);cards.add(card);}
        final JsonObject[] targetRequest={null};
        int entry=scenario.getAsJsonArray("assertions").get(0).getAsJsonObject().get("checkpoint").getAsInt();int index=0,passes=0;JsonObject afterEntry=null;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");passes++;if(passes==2){resolveTop(game);passes=0;}}
            else {
                passes=0;JsonObject a=raw.getAsJsonObject();
                if(a.has("TapForMana")){Card land=cards.get(a.getAsJsonObject("TapForMana").get("source").getAsInt()-1);SpellAbility mana=land.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));}
                else if(a.has("OrderTriggers")){assertEquals(game.getStack().size(),a.getAsJsonObject("OrderTriggers").getAsJsonArray("abilities").size());}
                else if(!a.has("ChooseTriggerTarget")){
                    String kind=a.has("CastMode")?"CastMode":a.has("Cast")?"Cast":a.has("CastSpell")?"CastSpell":"CastCreature";JsonObject spec=a.getAsJsonObject(kind);Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(actor);SpellAbility stackTarget=game.getStack().isEmpty()?null:game.getStack().peekAbility();
                    assertTrue(spell.canPlay(), "Native cast legality: " + card.getName());
                    assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{
                        for(SpellAbility part=playing;part!=null;part=part.getSubAbility())if(part.usesTargeting()){
                            part.resetTargets();int id=spec.getAsJsonObject("target").get("Object").getAsInt();
                            if(card.getName().equals("Stifle"))part.getTargets().add(stackTarget);
                            else if(id<=cards.size())part.getTargets().add(cards.get(id-1));
                            else {Card drake=null;for(Card c:game.getCardsIn(ZoneType.Battlefield))if(c.getName().equals("Gilded Drake"))drake=c;assertNotNull(drake);part.getTargets().add(drake);}
                        }
                        assertTrue(game.getStack().hasLegalTargeting(playing));
                    }));
                }
            }
            index++;if(index==entry)afterEntry=projection(game,one,two);
        }
        assertNotNull(afterEntry);assertEquals(game.getStack().size(),0);JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_entry",afterEntry);result.add("nonempty_target_request",targetRequest[0]==null?JsonNull.INSTANCE:targetRequest[0]);result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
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
