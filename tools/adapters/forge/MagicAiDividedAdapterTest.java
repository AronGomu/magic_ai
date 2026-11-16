package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import forge.game.spellability.SpellAbility;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;
/** Original divided-damage card execution with original alternative costs. */
public class MagicAiDividedAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private JsonObject projection(Game game,Player one,Player two){JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));r.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());r.add("library_sizes",sizes);r.addProperty("stack_size",game.getStack().size());return r;}
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("pyroAllGone","e98e153ac9c86529b64d559dfa767f4dacc8b87ed3f857aca724b177582fcb75");
        hashes.put("pyroCountered","cbb43f87fcb77ff6a1f071f5d8ecdd9b320db4fa637e274f45bebd3e91ae69e5");
        hashes.put("pyroFour","e3383bcaae4cf5331c06a870a8d625bcbe4c8f9ba0cff00fbded969f5fa92293");
        hashes.put("pyroFriendly","96b1b3db3c54b9e8e006e3084f3bfc6a16568e9d238466694e6dfb735da8a181");
        hashes.put("pyroMana","62384a95add4debd69618d86a394f1755edd675f81ddb0e619dad584592f2ec9");
        hashes.put("pyroNoCandidates","fc1ab806d5c98d5eeaa186990f13f05ae7c92625831c007a3a7237e497478db6");
        hashes.put("pyroOneTarget","7d17cd29e66755c215e5153d32314865b67977823ba87d11f4ced142cfcc153d");
        hashes.put("pyroOpponentTurn","b758a7365b9cedd98cb3272630aca85b45ee2b8652c7c05970c94a754692c67c");
        hashes.put("pyroPartialGone","0cd1a8cd6864aada4c593106433478f6ea8234df326ff6ad41121d5ffa59b8e8");
        hashes.put("pyroSplit","fe8984be34125aa8426d381ee2896dda49b8a062c6a3881f261b66e14e54dea1");
        hashes.put("pyroZeroTargets","a58edf03aa9ec7b4ef11c470a0859b09f56f326a294e48984c337dad3a424fc4");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();Card c=addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString()));c.setSickness(false);cards.add(c);}
        JsonObject afterCast=null;final JsonObject[] request={null};JsonArray allocations=null;int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("TapForMana")){Card land=cards.get(a.getAsJsonObject("TapForMana").get("source").getAsInt()-1);SpellAbility mana=land.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));continue;}
            boolean divided=a.has("CastDividedDamage");String kind=divided?"CastDividedDamage":a.has("CastAlternative")?"CastAlternative":"Cast";JsonObject spec=a.getAsJsonObject(kind);Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();
            if(kind.equals("CastAlternative")||(divided&&spec.getAsJsonObject("payment").has("Alternative"))){List<SpellAbility> alternatives=forge.game.GameActionUtil.getAlternativeCosts(spell,actor,true);assertEquals(alternatives.size(),1);spell=alternatives.get(0);}
            spell.setActivatingPlayer(actor);SpellAbility stackTarget=game.getStack().isEmpty()?null:game.getStack().peekAbility();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{
                playing.clearTargets();
                if(divided){
                    assertEquals(playing.getMinTargets(),0);assertEquals(playing.getMaxTargets(),4);assertTrue(playing.isDividedAsYouChoose());
                    List<forge.game.GameEntity> options=playing.getTargetRestrictions().getAllCandidates(playing);List<String> names=new ArrayList<>();for(forge.game.GameEntity option:options){Card c=(Card)option;names.add(c.getName()+"|"+(c.getController()==one?"One":"Two"));}Collections.sort(names);
                    if(!names.isEmpty()){request[0]=new JsonObject();request[0].addProperty("actor",actor==one?"One":"Two");request[0].addProperty("minimum",playing.getMinTargets());request[0].addProperty("maximum",playing.getMaxTargets());request[0].addProperty("total",playing.getDividedValue());request[0].add("candidates",new Gson().toJsonTree(names));}
                    for(JsonElement part:spec.getAsJsonArray("assignments")){JsonObject portion=part.getAsJsonObject();Card target=cards.get(portion.get("target").getAsInt()-1);assertTrue(playing.canTarget(target));playing.getTargets().add(target);playing.addDividedAllocation(target,portion.get("amount").getAsInt());}
                }else if(card.getName().equals("Force of Negation")){assertNotNull(stackTarget);playing.getTargets().add(stackTarget);}
                else playing.getTargets().add(cards.get(spec.getAsJsonObject("target").get("Object").getAsInt()-1));
                assertTrue(game.getStack().hasLegalTargeting(playing));
            }));
            if(divided){afterCast=projection(game,one,two);SpellAbility committed=game.getStack().peekAbility();List<String> selected=new ArrayList<>();for(Card target:committed.getTargets().getTargetCards())selected.add(target.getName()+"|"+(target.getController()==one?"One":"Two")+"|"+committed.getDividedValue(target));Collections.sort(selected);allocations=new Gson().toJsonTree(selected).getAsJsonArray();}
        }
        assertNotNull(afterCast);assertNotNull(allocations);JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_cast",afterCast);result.add("allocations",allocations);result.add("target_request",request[0]==null?JsonNull.INSTANCE:request[0]);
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
