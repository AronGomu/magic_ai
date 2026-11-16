package org.mage.test.magicai;
import com.google.gson.*;
import mage.MageObject;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.*;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.players.Player;
import mage.target.Target;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;

/** Project-authored choices only; all replacement, costs and effects are native. */
@RunWith(Parameterized.class)
public class MagicAiSupplierControlAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject scenario,finished;
    private TestPlayer one,two;private int expectedCasts,targetCalls,replacementCalls;
    private final Map<Integer,UUID> initial=new HashMap<>();
    private final List<JsonObject> plannedTargets=new ArrayList<>(),plannedReplacements=new ArrayList<>();
    private final JsonArray casts=new JsonArray(),resolutions=new JsonArray(),targets=new JsonArray(),replacements=new JsonArray(),discards=new JsonArray(),initialLibraries=new JsonArray();
    private Set<UUID> previous=new HashSet<>(),seen=new HashSet<>();
    public MagicAiSupplierControlAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).collect(Collectors.toList());}
    }
    private String seat(UUID id){return id.equals(one.getId())?"One":"Two";}
    private String label(UUID id,Game game){
        if(id.equals(one.getId())||id.equals(two.getId()))return "Player:"+seat(id);
        mage.game.stack.StackObject stack=game.getStack().getStackObject(id);
        if(stack!=null)return (stack instanceof mage.game.stack.Spell?stack.getName():game.getObject(stack.getSourceId()).getName())+"|"+seat(stack.getControllerId())+"|"+(stack instanceof mage.game.stack.Spell?"spell":"trigger");
        Card c=game.getPermanent(id);if(c==null)c=game.getCard(id);assertNotNull(c);return c.getName()+"|"+seat(c.getOwnerId());
    }
    private void mapObjects(Game game){
        if(!initial.isEmpty())return;
        for(TestPlayer player:Arrays.asList(one,two)){
            List<String> expected=new ArrayList<>();for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")&&o.get("owner").getAsString().equals(seat(player.getId())))expected.add(o.get("card").getAsString());}
            Player actual=game.getPlayer(player.getId());List<String> library=actual.getLibrary().getCardList().stream().map(id->game.getCard(id).getName()).collect(Collectors.toList());assertEquals(expected,library);initialLibraries.add(new Gson().toJsonTree(library));
        }
        Set<UUID> used=new HashSet<>();int i=0;
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=raw.getAsJsonObject();Player owner=game.getPlayer(o.get("owner").getAsString().equals("One")?one.getId():two.getId());Collection<? extends Card> cards;
            switch(o.get("zone").getAsString()){
                case "Hand":cards=owner.getHand().getCards(game);break;
                case "Graveyard":cards=owner.getGraveyard().getCards(game);break;
                case "Library":cards=owner.getLibrary().getCards(game);break;
                case "Battlefield":cards=game.getBattlefield().getAllActivePermanents(owner.getId());break;
                default:throw new AssertionError("Unsupported setup zone");
            }
            Card card=cards.stream().filter(c->c.getName().equals(o.get("card").getAsString())&&!used.contains(c.getId())).findFirst().orElseThrow(()->new AssertionError("Missing setup card "+o));initial.put(++i,card.getId());used.add(card.getId());
        }
    }
    private UUID chosen(JsonObject target,String source,Game game){
        if(target.has("Player"))return target.get("Player").getAsString().equals("One")?one.getId():two.getId();
        int id=target.get("Object").getAsInt();if(initial.containsKey(id))return initial.get(id);
        if(source.equals("Lightning Bolt")){return game.getBattlefield().getAllActivePermanents(one.getId()).stream().filter(c->c.getName().equals("Stitcher's Supplier")).findFirst().get().getId();}
        String wanted=source.equals("Counterspell")?"Stitcher's Supplier|One|spell":"Stitcher's Supplier|One|trigger";
        for(mage.game.stack.StackObject s:game.getStack())if(label(s.getId(),game).equals(wanted))return s.getId();throw new AssertionError("Missing stack target "+wanted);
    }
    private static class Scripted extends TestPlayer {
        private final MagicAiSupplierControlAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiSupplierControlAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){
            trace.capture(game);
            boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public boolean chooseUse(Outcome outcome,String message,Ability source,Game game){
            if(source.getSourceObject(game)!=null&&source.getSourceObject(game).getName().equals("Consign to Memory")&&message.startsWith("Pay ")&&message.contains("Replicate"))return false;
            return super.chooseUse(outcome,message,source,game);
        }
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            String card=source.getSourceObject(game).getName();
            assertTrue(trace.targetCalls<trace.plannedTargets.size());JsonObject d=trace.plannedTargets.get(trace.targetCalls++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));
            JsonObject a=d.getAsJsonObject("action");String kind=a.has("ChooseTriggerTarget")?"ChooseTriggerTarget":a.has("CastReplicate")?"CastReplicate":"Cast";if(kind.equals("ChooseTriggerTarget")){assertEquals("Gilded Drake",card);assertEquals(0,target.getMinNumberOfTargets());assertEquals(1,target.getMaxNumberOfTargets());}UUID selected=trace.chosen(a.getAsJsonObject(kind).getAsJsonObject("target"),card,game);
            List<String> candidates=target.possibleTargets(getId(),source,game).stream().map(id->trace.label(id,game)).sorted().collect(Collectors.toList());assertTrue(target.canTarget(getId(),selected,source,game));
            JsonObject r=new JsonObject();r.addProperty("actor",trace.seat(getId()));r.addProperty("source",card);r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",trace.label(selected,game));if(kind.equals("ChooseTriggerTarget"))r.addProperty("minimum",target.getMinNumberOfTargets());trace.targets.add(r);target.addTarget(selected,source,game);return true;
        }
        @Override public int chooseReplacementEffect(Map<String,String> effects,Map<String,MageObject> objects,Game game){
            assertEquals(2,effects.size());JsonObject d=trace.plannedReplacements.get(trace.replacementCalls++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));
            UUID wanted=trace.initial.get(d.getAsJsonObject("action").getAsJsonObject("ChooseReplacement").getAsJsonObject("effect").get("source").getAsInt());List<String> candidates=new ArrayList<>();int selected=-1,index=0;
            for(String key:effects.keySet()){MageObject obj=objects.get(key);assertNotNull(obj);assertTrue(obj.getName().equals("Rest in Peace")||obj.getName().equals("Leyline of the Void"));candidates.add(trace.label(obj.getId(),game));if(obj.getId().equals(wanted))selected=index;index++;}
            assertTrue(selected>=0);Collections.sort(candidates);JsonObject r=new JsonObject();r.addProperty("actor",trace.seat(getId()));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",trace.label(wanted,game));trace.replacements.add(r);return selected;
        }

    }
    @Override protected TestPlayer createNewPlayer(String name,RangeOfInfluence range){return new Scripted(name,range,this);}
    private JsonObject projection(Game game){
        JsonObject r=new JsonObject();JsonArray players=new JsonArray(),mana=new JsonArray();
        for(UUID id:Arrays.asList(one.getId(),two.getId())){
            Player p=game.getPlayer(id);JsonObject v=new JsonObject();v.addProperty("life",p.getLife());
            List<String> hand=p.getHand().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
            List<String> graveyard=p.getGraveyard().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
            List<String> exile=game.getExile().getCardsOwned(game,id).stream().map(Card::getName).sorted().collect(Collectors.toList());
            v.add("hand",new Gson().toJsonTree(hand));v.add("graveyard",new Gson().toJsonTree(graveyard));v.add("exile",new Gson().toJsonTree(exile));
            List<String> battlefield=new ArrayList<>(),creatures=new ArrayList<>();
            for(Permanent c:game.getBattlefield().getAllActivePermanents(id)){
                battlefield.add(c.getName()+"|"+c.isTapped());if(c.isCreature(game))creatures.add(c.getName()+"|"+c.getPower().getValue()+"|"+c.getToughness().getValue()+"|"+c.getDamage());
            }
            Collections.sort(battlefield);Collections.sort(creatures);v.add("battlefield",new Gson().toJsonTree(battlefield));v.add("creatures",new Gson().toJsonTree(creatures));players.add(v);
            mage.players.ManaPool pool=p.getManaPool();mana.add(new Gson().toJsonTree(new int[]{pool.getWhite(),pool.getBlue(),pool.getBlack(),pool.getRed(),pool.getGreen(),pool.getColorless()}));
        }
        r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{game.getPlayer(one.getId()).getLibrary().size(),game.getPlayer(two.getId()).getLibrary().size()}));r.addProperty("stack_size",game.getStack().size());List<String> stack=new ArrayList<>();for(mage.game.stack.StackObject item:game.getStack())stack.add(label(item.getId(),game));r.add("stack",new Gson().toJsonTree(stack));
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+seat(p.getOwnerId())+"|"+seat(p.getControllerId()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));return r;
    }

    private void capture(Game game){
        if(name==null||finished!=null||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;mapObjects(game);Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject s:game.getStack())now.add(s.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell&&seen.add(game.getStack().peek().getId()))casts.add(projection(game));
        previous=now;
        boolean manaDone=!name.contains("Mana")||game.getBattlefield().getAllActivePermanents().stream().noneMatch(p->p.getName().equals("Lotus Petal"));
        if(casts.size()==expectedCasts&&now.isEmpty()&&manaDone)finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("supplierNewController","498e94cfef3f4995ce53fc4e1f75ba2e69efc5efaa1ec014b9420512aa064974");
        hashes.put("supplierNewControllerLeylineController","9a3f14755a24748621f20d380f876df57a82551a31a187a4fe9b1d1cd636e014");
        hashes.put("supplierNewControllerLeylineOwner","0fb2211948bc885a6cc37ab794de9b99b5e78e7448ee241b463884d3407ea752");
        hashes.put("supplierNewControllerRip","deed290d582b5c8372c25bb4d152b7ba35554894b60f91ac38298ada5328d05b");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        List<JsonObject> library=new ArrayList<>();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")){library.add(o);continue;}addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        Collections.reverse(library);for(JsonObject o:library)addCard(Zone.LIBRARY,o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        PhaseStep phase=PhaseStep.PRECOMBAT_MAIN;int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();TestPlayer actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){if(++passes==2){waitStackResolved(1,phase,true);passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("ChooseReplacement")){plannedReplacements.add(d);continue;}
            if(a.has("Resolve"))continue;
            if(a.has("ChooseTriggerTarget")){plannedTargets.add(d);continue;}
            if(a.has("Cast")||a.has("CastReplicate"))plannedTargets.add(d);
            if(a.has("TapLand")){
                JsonObject spec=a.getAsJsonObject("TapLand");String card=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(spec.get("source").getAsInt()-1).getAsJsonObject().get("card").getAsString();
                if(card.equals("Lotus Petal")){activateAbility(1,phase,actor,"{T}, Sacrifice");setChoice(actor,"Blue");}
                else {String mana=spec.get("mana").getAsString();String symbol=mana.equals("White")?"W":mana.equals("Blue")?"U":mana.equals("Black")?"B":"R";activateAbility(1,phase,actor,"{T}: Add {"+symbol+"}");}
            }else{
                String kind=a.has("CastReplicate")?"CastReplicate":a.has("Cast")?"Cast":a.has("CastCreature")?"CastCreature":"CastSpell";String card=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(a.getAsJsonObject(kind).get("spell").getAsInt()-1).getAsJsonObject().get("card").getAsString();castSpell(1,phase,actor,card);expectedCasts++;
            }
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();assertNotNull("Missing final priority state",finished);assertEquals(expectedCasts,casts.size());assertEquals(plannedTargets.size(),targetCalls);assertEquals(plannedReplacements.size(),replacementCalls);
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("discard_calls",discards);diagnostics.add("initial_libraries",initialLibraries);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
