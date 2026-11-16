package org.mage.test.magicai;
import com.google.gson.*;
import mage.cards.Card;
import mage.constants.*;
import mage.game.permanent.Permanent;
import mage.players.Player;
import mage.abilities.Ability;
import mage.target.Target;
import mage.game.stack.*;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;
/** Versioned derivative of MagicAiReplicateAdapterTest. The original raw-container
 * adapter remains unchanged. This projection uses the engine zone map and logs
 * every raw exile-container entry, including stale spell copies, for audit. */
@RunWith(Parameterized.class)
public class MagicAiReplicateZonesAdapterTest extends CardTestPlayerBase {
    private final Path input; private JsonObject afterCast,afterCopies,castTargets;private JsonArray copyRequests=new JsonArray();private int payments,copyIndex;private int paid=-1;
    private Map<UUID,String> labels=new HashMap<>();
    public MagicAiReplicateZonesAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}")public static Collection<Object[]> cases()throws Exception{try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).collect(Collectors.toList());}}

    private JsonObject scenario; private int times;
    private JsonObject castSpec(){for(JsonElement d:scenario.getAsJsonArray("decisions")){JsonElement a=d.getAsJsonObject().get("action");if(a.isJsonObject()&&a.getAsJsonObject().has("CastReplicate"))return a.getAsJsonObject().getAsJsonObject("CastReplicate");}throw new AssertionError();}
    private List<JsonElement> copyChoices(){List<JsonElement> r=new ArrayList<>();for(JsonElement d:scenario.getAsJsonArray("decisions")){JsonElement a=d.getAsJsonObject().get("action");if(a.isJsonObject()&&a.getAsJsonObject().has("Resolve")){JsonObject c=a.getAsJsonObject().getAsJsonObject("Resolve").getAsJsonObject("choice");if(c.has("CopyTarget"))r.add(c.getAsJsonObject("CopyTarget").get("target"));}}return r;}
    private String wanted(JsonElement target){int n=scenario.getAsJsonObject("setup").getAsJsonArray("objects").size();int id=target.getAsJsonObject().get("Object").getAsInt();if(id==n+1)return "Mishra's Bauble|Two|spell";if(id==n+2)return "Dragon's Rage Channeler|Two|trigger";if(id==n+4)return "Consign to Memory|One|trigger";throw new AssertionError("Unknown fixture target "+id);}
    private void read(Path input)throws Exception{scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();Map<String,String> hashes=new HashMap<>();
        hashes.put("consignCopyCountered","c614bc064605e955f69333cdf9727bd622a88126302535065fe14d7fc3dfb9b8");
        hashes.put("consignCopyKeep","fdfdd6c96751524aaafd777833e4c56a2790817063307adf41004904b94ca8ac");
        hashes.put("consignOriginalGone","7c9c272be34c8f01ef549aac6f2375ee83a24552e6a5222fa9297a8acbba61fc");
        hashes.put("consignResolvingTrigger","283005120e11677de4464b8c508b0c2a2efdec29b734671e7d6478d3da8454e8");
        hashes.put("consignRetarget","90b362eb752a72d70ae6290e83513fba21bf423ff83dac08693f2d183f575d70");
        hashes.put("consignTrigger","051904d0275372649eb183f242c44f6433fb43275272782b5e1ac27703dc7bb4");
        hashes.put("consignTwoCopies","92df75ff29e3b2bd5b46cd18887215d0d173ff196734db323b2cf2f96abbe173");
        hashes.put("consignZero","51c76eb514e9537da210d4a9e6e9073ad7fb84cae7dfb1c0824602aa8d375c71");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));if(!Objects.equals(hashes.get(scenario.get("name").getAsString()),digest.toString()))throw new AssertionError("Changed input");times=castSpec().get("times").getAsInt();}

    // Native player A takes the first turn; the scenario's active player is Two.
    private String actor(UUID id){return id.equals(playerB.getId())?"One":"Two";}
    private String label(StackObject item,mage.game.Game game){String card=item instanceof Spell?item.getName():game.getObject(item.getSourceId()).getName();String result=card+"|"+actor(item.getControllerId())+"|"+(item instanceof Spell?"spell":"trigger");labels.put(item.getId(),result);return result;}
    private void remember(mage.game.Game game){for(StackObject s:game.getStack())label(s,game);}
    private String label(UUID id,mage.game.Game game){remember(game);String r=labels.get(id);assertNotNull("Unobserved stack target "+id,r);return r;}
    private List<String> candidates(Target target,Ability source,mage.game.Game game){remember(game);return target.possibleTargets(source.getControllerId(),source,game).stream().map(id->label(id,game)).sorted().collect(Collectors.toList());}
    private List<String> freshCandidates(Target target,Ability source,mage.game.Game game){Target fresh=target.copy();fresh.clearChosen();return candidates(fresh,source,game);}
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiReplicateZonesAdapterTest trace;
        TracePlayer(String n,RangeOfInfluence r,MagicAiReplicateZonesAdapterTest t){super(new org.mage.test.player.TestComputerPlayer(n,r));trace=t;}
        TracePlayer(TracePlayer p){super(p);trace=p.trace;}
        @Override public org.mage.test.player.TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game){trace.capture(game);boolean r=super.priority(game);trace.capture(game);return r;}
        @Override public boolean chooseUse(Outcome outcome,String message,Ability source,mage.game.Game game){
            if(source.getSourceObject(game)!=null&&source.getSourceObject(game).getName().equals("Consign to Memory")){
                if(message.startsWith("Pay ")&&message.contains("Replicate"))return trace.payments++<trace.times;
                if(message.startsWith("Change this ")){
                    Target target=source.getTargets().get(0);JsonElement chosen=trace.copyChoices().get(trace.copyIndex++);JsonObject request=new JsonObject();request.addProperty("actor",trace.actor(getId()));request.add("targets",new Gson().toJsonTree(trace.freshCandidates(target,source,game)));request.addProperty("original_target",trace.label(target.getFirstTarget(),game));request.add("selected",chosen.isJsonNull()?JsonNull.INSTANCE:new JsonPrimitive(trace.wanted(chosen)));trace.copyRequests.add(request);return !chosen.isJsonNull();
                }
            }
            return super.chooseUse(outcome,message,source,game);
        }
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,mage.game.Game game){
            String name=source.getSourceObject(game).getName();
            if(name.equals("Consign to Memory")){
                JsonElement selected=trace.castTargets==null?trace.castSpec().get("target"):trace.copyChoices().get(trace.copyIndex-1);String wanted=trace.wanted(selected);
                if(trace.castTargets==null){trace.castTargets=new JsonObject();trace.castTargets.addProperty("actor",trace.actor(getId()));trace.castTargets.add("candidates",new Gson().toJsonTree(trace.candidates(target,source,game)));trace.castTargets.addProperty("selected",wanted);}
                UUID id=target.possibleTargets(getId(),source,game).stream().filter(i->trace.label(i,game).equals(wanted)).findFirst().orElseThrow(()->new AssertionError("Missing original target "+wanted));target.addTarget(id,source,game);return true;
            }
            if(name.equals("Force of Negation")){
                boolean copy=trace.scenario.get("name").getAsString().equals("consignCopyCountered");
                UUID id=target.possibleTargets(getId(),source,game).stream().filter(i->{StackObject s=game.getStack().getStackObject(i);return s instanceof Spell&&s.getName().equals("Consign to Memory")&&s.isCopy()==copy;}).findFirst().orElseThrow(()->new AssertionError("Missing Force target"));target.addTarget(id,source,game);return true;
            }
            return super.chooseTarget(outcome,target,source,game);
        }
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String n,RangeOfInfluence r){return new TracePlayer(n,r,this);}
    private void capture(mage.game.Game game){
        if(scenario==null)return;remember(game);int copies=0;Spell original=null;boolean trigger=false;
        for(StackObject s:game.getStack()){if(s instanceof Spell&&s.getName().equals("Consign to Memory")){if(s.isCopy())copies++;else original=(Spell)s;}if(!(s instanceof Spell)&&label(s,game).equals("Consign to Memory|One|trigger"))trigger=true;}
        if(afterCast==null&&original!=null&&(times==0||trigger)){
            afterCast=projection(game);paid=0;for(Map.Entry<String,Object> entry:original.getSpellAbility().getCostsTagMap().entrySet())if(entry.getKey().startsWith("replicateActivation|"))paid+=(Integer)entry.getValue();assertEquals(times,paid);
        }
        if(afterCopies==null&&times>0&&copies==times&&!trigger&&copyIndex==times){afterCopies=projection(game);List<JsonObject> selected=new ArrayList<>();for(StackObject s:game.getStack())if(s instanceof Spell&&s.isCopy()&&s.getName().equals("Consign to Memory")){JsonObject row=new JsonObject();row.addProperty("controller",actor(s.getControllerId()));row.addProperty("target",label(((Spell)s).getSpellAbility().getFirstTarget(),game));selected.add(row);}Collections.reverse(selected);afterCopies.add("copies",new Gson().toJsonTree(selected));}
    }
    private JsonObject projection(mage.game.Game game){JsonObject r=new JsonObject();JsonArray p=new JsonArray();Player one=game.getPlayer(playerB.getId()),two=game.getPlayer(playerA.getId());p.add(normalize(one,game));p.add(normalize(two,game));r.add("players",p);JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());r.add("library_sizes",sizes);r.addProperty("stack_size",game.getStack().size());return r;}
    @Test public void runScenario()throws Exception{
        read(input);removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase()),o.get("owner").getAsString().equals("One")?playerB:playerA,o.get("card").getAsString());}
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Mishra's Bauble");
        for(String color:Arrays.asList("U","R","G"))activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerB,"{T}: Add {"+color+"}");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Consign to Memory",org.mage.test.player.TestPlayer.NO_TARGET,"Mishra's Bauble",StackClause.WHILE_ON_STACK);
        String name=scenario.get("name").getAsString();if(name.equals("consignOriginalGone")||name.equals("consignCopyCountered")){
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Force of Negation",org.mage.test.player.TestPlayer.NO_TARGET,"Consign to Memory",name.equals("consignCopyCountered")?StackClause.WHILE_COPY_ON_STACK:StackClause.WHILE_ON_STACK);setChoice(playerB,"Cast with alternative cost:");setChoice(playerB,"Hydroblast");
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();assertNotNull(afterCast);assertNotNull(castTargets);assertEquals(times,copyRequests.size());if(times>0)assertNotNull(afterCopies);
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_cast",afterCast);result.add("after_copies",afterCopies==null?JsonNull.INSTANCE:afterCopies);result.addProperty("replicate_paid",paid);result.add("cast_targets",castTargets);result.add("copy_requests",copyRequests);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player,mage.game.Game game) {
        JsonObject result=new JsonObject();
        result.addProperty("life",player.getLife());
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getHand().getCards(game))hand.add(card.getName());
        for(Card card:player.getGraveyard().getCards(game))graveyard.add(card.getName());
        for(Permanent permanent:game.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName()+"|"+permanent.isTapped());
            if(permanent.isCreature(game))creatures.add(permanent.getName()+"|"+permanent.getPower().getValue()+"|"+permanent.getToughness().getValue()+"|"+permanent.getDamage());
        }
        List<String> exile=new ArrayList<>();
        for(Card card:game.getExile().getCardsOwned(game,player.getId())) {
            Zone zone=game.getState().getZone(card.getId());
            JsonObject raw=new JsonObject();
            raw.addProperty("scenario",scenario.get("name").getAsString());
            raw.addProperty("owner",actor(player.getId()));
            raw.addProperty("id",card.getId().toString());
            raw.addProperty("name",card.getName());
            raw.addProperty("copy",card.isCopy());
            raw.addProperty("zone",zone==null?"null":zone.name());
            raw.addProperty("included",zone==Zone.EXILED);
            System.out.println("EXILE_ZONE "+raw);
            if(zone==Zone.EXILED) {
                // Keep real exile entries, including multiple physical namesakes.
                // Never deduplicate by name or discard every copied card.
                exile.add(card.getName());
            } else {
                // Fail if the pinned anomaly changes or occurs in another case.
                assertEquals("consignOriginalGone",scenario.get("name").getAsString());
                assertTrue("Unexpected non-copy stale exile entry",card.isCopy());
                assertTrue("Unexpected stale copy zone",zone==Zone.STACK||zone==Zone.OUTSIDE);
            }
        }
        Collections.sort(exile);result.add("exile",new Gson().toJsonTree(exile));
        Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        return result;
    }

}
