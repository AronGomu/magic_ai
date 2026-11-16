package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.*;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import forge.game.spellability.SpellAbility;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;
/** Native costs/copy effect/resolution, with scripted controller copy decisions. */
public class MagicAiReplicateAdapterTest extends AITest {
    @DataProvider(name="cases")public Object[][] cases()throws Exception{try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).toArray(Object[][]::new);}}

    private JsonObject scenario; private int times;
    private JsonObject castSpec(){for(JsonElement d:scenario.getAsJsonArray("decisions")){JsonElement a=d.getAsJsonObject().get("action");if(a.isJsonObject()&&a.getAsJsonObject().has("CastReplicate"))return a.getAsJsonObject().getAsJsonObject("CastReplicate");}throw new AssertionError();}
    private List<JsonElement> copyChoices(){List<JsonElement> r=new ArrayList<>();for(JsonElement d:scenario.getAsJsonArray("decisions")){JsonElement a=d.getAsJsonObject().get("action");if(a.isJsonObject()&&a.getAsJsonObject().has("Resolve")){JsonObject c=a.getAsJsonObject().getAsJsonObject("Resolve").getAsJsonObject("choice");if(c.has("CopyTarget"))r.add(c.getAsJsonObject("CopyTarget").get("target"));}}return r;}
    private String wanted(JsonElement target){int n=scenario.getAsJsonObject("setup").getAsJsonArray("objects").size();int id=target.getAsJsonObject().get("Object").getAsInt();if(id==n+1)return "Mishra's Bauble|Two|spell";if(id==n+2)return "Dragon's Rage Channeler|Two|trigger";if(id==n+4)return "Consign to Memory|One|trigger";throw new AssertionError("Unknown fixture target "+id);}
    private void read(Path input)throws Exception{scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();Map<String,String> hashes=new HashMap<>();
        hashes.put("consignCopyCountered","c614bc064605e955f69333cdf9727bd622a88126302535065fe14d7fc3dfb9b8");
        hashes.put("consignCopyKeep","fdfdd6c96751524aaafd777833e4c56a2790817063307adf41004904b94ca8ac");
        hashes.put("consignOriginalGone","7c9c272be34c8f01ef549aac6f2375ee83a24552e6a5222fa9297a8acbba61fc");
        hashes.put("consignResolvingTrigger","283005120e11677de4464b8c508b0c2a2efdec29b734671e7d6478d3da8454e8");
        hashes.put("consignRetarget","90b362eb752a72d70ae6290e83513fba21bf423ff83dac08693f2d183f575d70");
        hashes.put("consignTrigger","051904d0275372649eb183f242c44f6433fb43275272782b5e1ac27703dc7bb4");
        hashes.put("consignTwoCopies","92df75ff29e3b2bd5b46cd18887215d0d173ff196734db323b2cf2f96abbe173");
        hashes.put("consignZero","51c76eb514e9537da210d4a9e6e9073ad7fb84cae7dfb1c0824602aa8d375c71");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));if(!Objects.equals(hashes.get(scenario.get("name").getAsString()),digest.toString()))throw new AssertionError("Changed input");times=castSpec().get("times").getAsInt();}

    private Map<Integer,String> labels;private Player one,two;private Game game;private JsonArray requests;private int copyIndex;
    private String label(SpellAbility sa){String r=sa.getHostCard().getName()+"|"+(sa.getActivatingPlayer()==one?"One":"Two")+"|"+(sa.isSpell()?"spell":"trigger");labels.put(sa.getId(),r);return r;}
    private String remembered(SpellAbility sa){return labels.computeIfAbsent(sa.getId(),id->sa.getHostCard().getName()+"|"+(sa.getActivatingPlayer()==one?"One":"Two")+"|"+(sa.isSpell()?"spell":"trigger"));}
    private List<SpellAbility> stack(){List<SpellAbility> r=new ArrayList<>();for(forge.game.spellability.SpellAbilityStackInstance s:game.getStack()){r.add(s.getSpellAbility());label(s.getSpellAbility());}return r;}
    private List<String> targets(SpellAbility sa){List<String> r=new ArrayList<>();for(SpellAbility other:stack())if(sa.canTargetSpellAbility(other))r.add(label(other));Collections.sort(r);return r;}
    private SpellAbility find(String wanted){return stack().stream().filter(s->label(s).equals(wanted)).findFirst().orElseThrow(()->new AssertionError("No stack target "+wanted));}
    private JsonObject projection(){JsonObject r=new JsonObject();JsonArray p=new JsonArray();p.add(normalize(one));p.add(normalize(two));r.add("players",p);JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());r.add("library_sizes",sizes);r.addProperty("stack_size",game.getStack().size());return r;}
    @Test(dataProvider="cases")public void runScenario(Path input)throws Exception{
        read(input);labels=new HashMap<>();requests=new JsonArray();copyIndex=0;game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,two);
        one.dangerouslySetController(new PlayerControllerAi(game,one,one.getLobbyPlayer()){
            @Override public int chooseNumberForKeywordCost(SpellAbility sa,forge.game.cost.Cost cost,forge.game.keyword.KeywordInterface keyword,String prompt,int maximum){assertEquals(keyword.getKeyword(),forge.game.keyword.Keyword.REPLICATE);assertEquals(cost.toSimpleString(),"{1}");assertTrue(times<=maximum);return times;}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){
                if(abilities.isEmpty()||!abilities.get(0).isCopied()){super.orderAndPlaySimultaneousSa(abilities);return;}
                // Each original copy reaches the controller's ordering/target decision.
                // Keep the native placement path after making the scripted choice.
                for(SpellAbility copy:abilities){assertTrue(copy.isCopied());assertTrue(copy.isMayChooseNewTargets());JsonElement chosen=copyChoices().get(copyIndex++);JsonObject request=new JsonObject();request.addProperty("actor","One");request.add("targets",new Gson().toJsonTree(targets(copy)));request.addProperty("original_target",remembered(copy.getTargets().getTargetSpells().iterator().next()));request.add("selected",chosen.isJsonNull()?JsonNull.INSTANCE:new JsonPrimitive(wanted(chosen)));requests.add(request);
                    if(!chosen.isJsonNull()){SpellAbility target=find(wanted(chosen));assertTrue(copy.canTargetSpellAbility(target));copy.resetTargets();copy.getTargets().add(target);}
                    copy.setMayChooseNewTargets(false);super.orderAndPlaySimultaneousSa(Collections.singletonList(copy));
                }
            }
        });
        List<Card> cards=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();Card c=addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString()));c.setSickness(false);cards.add(c);}
        JsonObject afterCast=null,afterCopies=null,castTargets=null;int paid=-1,passes=0;boolean resolvingCopies=false;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){boolean replication=game.getStack().peekAbility().getHostCard().getName().equals("Consign to Memory")&&game.getStack().peekAbility().isTrigger();game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();passes=0;if(replication){resolvingCopies=true;afterCopies=projection();List<JsonObject> rows=new ArrayList<>();for(SpellAbility s:stack())if(s.isCopied()&&s.getHostCard().getName().equals("Consign to Memory")){JsonObject row=new JsonObject();row.addProperty("controller",s.getActivatingPlayer()==one?"One":"Two");row.addProperty("target",remembered(s.getTargets().getTargetSpells().iterator().next()));rows.add(row);}Collections.reverse(rows);afterCopies.add("copies",new Gson().toJsonTree(rows));}}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();if(a.has("Resolve")){assertTrue(resolvingCopies);continue;}
            if(a.has("TapForMana")){SpellAbility mana=cards.get(a.getAsJsonObject("TapForMana").get("source").getAsInt()-1).getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));continue;}
            String kind=a.has("CastReplicate")?"CastReplicate":a.has("CastAlternative")?"CastAlternative":"CastSpell";JsonObject spec=a.getAsJsonObject(kind);Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();if(kind.equals("CastAlternative")){List<SpellAbility> alternatives=forge.game.GameActionUtil.getAlternativeCosts(spell,actor,true);assertEquals(alternatives.size(),1);spell=alternatives.get(0);}spell.setActivatingPlayer(actor);
            final JsonObject[] request={null};assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{
                if(kind.equals("CastReplicate")){playing.clearTargets();request[0]=new JsonObject();request[0].addProperty("actor","One");request[0].add("candidates",new Gson().toJsonTree(targets(playing)));request[0].addProperty("selected",wanted(spec.get("target")));playing.getTargets().add(find(wanted(spec.get("target"))));assertTrue(game.getStack().hasLegalTargeting(playing));}
                if(kind.equals("CastAlternative")){boolean copied=scenario.get("name").getAsString().equals("consignCopyCountered");SpellAbility target=stack().stream().filter(s->s.isSpell()&&s.getHostCard().getName().equals("Consign to Memory")&&s.isCopied()==copied).findFirst().orElseThrow(()->new AssertionError("Missing counter target"));playing.clearTargets();playing.getTargets().add(target);assertTrue(game.getStack().hasLegalTargeting(playing));}
            }));game.getStack().addAllTriggeredAbilitiesToStack();
            if(kind.equals("CastReplicate")){afterCast=projection();castTargets=request[0];SpellAbility original=stack().stream().filter(s->s.isSpell()&&s.getHostCard().getName().equals("Consign to Memory")).findFirst().get();paid=original.getOptionalKeywordAmount(forge.game.keyword.Keyword.REPLICATE);assertEquals(paid,times);}
        }
        assertNotNull(afterCast);assertNotNull(castTargets);assertEquals(requests.size(),times);if(times>0)assertNotNull(afterCopies);JsonObject result=projection();result.addProperty("scenario",scenario.get("name").getAsString());result.add("after_cast",afterCast);result.add("after_copies",afterCopies==null?JsonNull.INSTANCE:afterCopies);result.addProperty("replicate_paid",paid);result.add("cast_targets",castTargets);result.add("copy_requests",requests);Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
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
