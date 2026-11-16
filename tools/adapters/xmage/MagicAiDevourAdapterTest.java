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

/** Native devour and death effects. Only setup and player choices come from the shared fixture. */
@RunWith(Parameterized.class)
public class MagicAiDevourAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject scenario,initialState;
    private TestPlayer one,two;private final Map<Integer,UUID> initial=new HashMap<>();
    private final JsonArray casts=new JsonArray(),resolutions=new JsonArray(),choices=new JsonArray(),initialLibraries=new JsonArray(),replacements=new JsonArray();
    private final List<JsonObject> plannedChoices=new ArrayList<>(),plannedReplacements=new ArrayList<>(),plannedTargets=new ArrayList<>();
    private final JsonArray targets=new JsonArray();private int choiceIndex,replacementIndex,targetIndex;private JsonObject pendingDevour;
    private List<String> candidateLabels(Target target,Ability source,Game game){return target.possibleTargets(source.getControllerId(),source,game).stream().map(id->label(id,game)).sorted().collect(Collectors.toList());}
    private Set<UUID> previous=new HashSet<>(),seen=new HashSet<>();private int expectedChoices;
    public MagicAiDevourAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).collect(Collectors.toList());}
    }
    private String seat(UUID id){return id.equals(one.getId())?"One":"Two";}
    private String label(UUID id,Game game){
        if(id.equals(one.getId())||id.equals(two.getId()))return "Player:"+seat(id);
        mage.game.stack.StackObject stack=null;for(mage.game.stack.StackObject item:game.getStack())if(item.getId().equals(id)){stack=item;break;}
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

    private static class Scripted extends TestPlayer {
        private final MagicAiDevourAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiDevourAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}
        @Override public boolean chooseUse(Outcome outcome,String message,Ability source,Game game){
            assertNotNull(source);assertEquals("Gluttonous Slime",source.getSourceObject(game).getName());assertTrue(message.startsWith("Devour"));
            JsonObject d=trace.plannedChoices.get(trace.choiceIndex++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));
            JsonArray selected=d.getAsJsonObject("action").getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("Devour").getAsJsonArray("creatures");
            // DevourEffect's native sacrifice target is only passed to chooseTarget
            // after accepting. Query that same native target/filter for declines.
            mage.filter.FilterPermanent filter=new mage.filter.common.FilterControlledCreaturePermanent("creature");filter.add(mage.filter.predicate.mageobject.AnotherPredicate.instance);
            Target legal=new mage.target.common.TargetSacrifice(1,Integer.MAX_VALUE,filter);assertTrue(legal.isNotTarget());
            List<String> candidates=trace.candidateLabels(legal,source,game),chosen=new ArrayList<>();
            for(JsonElement e:selected){UUID id=trace.initial.get(e.getAsInt());assertTrue(legal.canTarget(getId(),id,source,game));chosen.add(trace.label(id,game));}Collections.sort(chosen);
            JsonObject row=new JsonObject();row.addProperty("actor",trace.seat(getId()));row.addProperty("source","Gluttonous Slime");row.addProperty("targeting",false);row.add("candidates",new Gson().toJsonTree(candidates));row.add("selected",new Gson().toJsonTree(chosen));trace.choices.add(row);trace.pendingDevour=d;
            return selected.size()>0;
        }
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            String card=source.getSourceObject(game).getName();
            if(card.equals("Gluttonous Slime")){
                assertTrue(target.isNotTarget());assertNotNull(trace.pendingDevour);
                JsonObject row=trace.choices.get(trace.choices.size()-1).getAsJsonObject();assertEquals(row.get("candidates"),new Gson().toJsonTree(trace.candidateLabels(target,source,game)));
                for(JsonElement e:trace.pendingDevour.getAsJsonObject("action").getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("Devour").getAsJsonArray("creatures")){
                    UUID id=trace.initial.get(e.getAsInt());assertTrue(target.canTarget(getId(),id,source,game));target.addTarget(id,source,game);
                }trace.pendingDevour=null;return true;
            }
            assertEquals("Lightning Bolt",card);JsonObject d=trace.plannedTargets.get(trace.targetIndex++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));UUID id=trace.initial.get(d.getAsJsonObject("action").getAsJsonObject("Cast").getAsJsonObject("target").get("Object").getAsInt());
            assertTrue(target.canTarget(getId(),id,source,game));JsonObject row=new JsonObject();row.addProperty("actor",trace.seat(getId()));row.addProperty("source",card);row.add("candidates",new Gson().toJsonTree(trace.candidateLabels(target,source,game)));row.addProperty("selected",trace.label(id,game));trace.targets.add(row);target.addTarget(id,source,game);return true;
        }
        @Override public int chooseReplacementEffect(Map<String,String> effects,Map<String,MageObject> objects,Game game){
            assertEquals(2,effects.size());JsonObject d=trace.plannedReplacements.get(trace.replacementIndex++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));
            UUID wanted=trace.initial.get(d.getAsJsonObject("action").getAsJsonObject("ChooseReplacement").getAsJsonObject("effect").get("source").getAsInt());List<String> candidates=new ArrayList<>();int selected=-1,index=0;
            for(String key:effects.keySet()){MageObject obj=objects.get(key);assertNotNull(obj);assertTrue(Arrays.asList("Rest in Peace","Leyline of the Void").contains(obj.getName()));candidates.add(trace.label(obj.getId(),game));if(obj.getId().equals(wanted))selected=index;index++;}
            assertTrue(selected>=0);Collections.sort(candidates);JsonObject row=new JsonObject();row.addProperty("actor",trace.seat(getId()));row.add("candidates",new Gson().toJsonTree(candidates));row.addProperty("selected",trace.label(wanted,game));trace.replacements.add(row);return selected;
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
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+seat(p.getOwnerId())+"|"+seat(p.getControllerId()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));List<String> counters=new ArrayList<>();
        for(Permanent c:game.getBattlefield().getAllActivePermanents()){int n=c.getCounters(game).getCount(mage.counters.CounterType.P1P1);if(n>0)counters.add(c.getName()+"|"+seat(c.getOwnerId())+"|"+n);}Collections.sort(counters);r.add("plus_one_counters",new Gson().toJsonTree(counters));
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getTurnNum());turn.addProperty("active",seat(game.getActivePlayerId()));turn.addProperty("step",game.getTurnStepType()==PhaseStep.BEGIN_COMBAT?"BeginningCombat":"PrecombatMain");r.add("turn",turn);return r;
    }


    private void capture(Game game){
        if(name==null||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;
        if(initialState==null){
            assertEquals(1,game.getTurnNum());
            // Setup only: the fixture begins in main phase, after any earlier upkeep.

            assertEquals(20,game.getPlayer(one.getId()).getLife());assertEquals(20,game.getPlayer(two.getId()).getLife());
        }
        mapObjects(game);if(initialState==null)initialState=projection(game);
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject s:game.getStack())now.add(s.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell&&seen.add(game.getStack().peek().getId()))casts.add(projection(game));
        previous=now;
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("devourDecline","4533ae006d512e6ca93d252a5b23885cc4aefac0b796df727e68dfb69b0a9138");
        hashes.put("devourExiled","ff13dd0d88c1a96914760bb000fe9b2954187d8ae2019b18c2a8bd2e564220ce");
        hashes.put("devourFlash","b1d75523b0a1ae966037e6b3ca1e3e611ab25812bab73721a92f46e491c51617");
        hashes.put("devourNoGain","6b21530c8ada49add8e0550f8b5aadc69af10bda7d618bfdf17a1c4e59fd8968");
        hashes.put("devourOverlap","d9d28898bb3c646b563185a77dc397ca39a62f6e5de7aa209bb599ef81633d58");
        hashes.put("devourPartial","857655ab4f99fc96ca386e320e6bffebbf0eff867167008d62e12d44a014d1ed");
        hashes.put("zulaportDevoured","c98f4fd82fe7cc728d1af54badb47a3a5e19c12e3bc05679717bf62b2be0195f");
        hashes.put("zulaportDies","09e466c766ae8cf218f39f7f72b0745c6a3d5ded379052ce2b35f6bd9c838b27");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        List<JsonObject> library=new ArrayList<>();
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")){library.add(o);continue;}addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        Collections.reverse(library);for(JsonObject o:library)addCard(Zone.LIBRARY,o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        for(JsonElement raw:scenario.getAsJsonArray("decisions")){
            JsonObject d=raw.getAsJsonObject();if(!d.get("action").isJsonObject())continue;JsonObject a=d.getAsJsonObject("action");TestPlayer actor=d.get("actor").getAsString().equals("One")?one:two;
            if(a.has("Resolve"))plannedChoices.add(d);
            else if(a.has("ChooseReplacement"))plannedReplacements.add(d);
            else if(a.has("OrderTriggers")){assertEquals(2,a.getAsJsonObject("OrderTriggers").getAsJsonArray("abilities").size());setChoice(actor,"Whenever");}
            else if(a.has("TapLand")){String mana=a.getAsJsonObject("TapLand").get("mana").getAsString();activateManaAbility(1,PhaseStep.PRECOMBAT_MAIN,actor,"{T}: Add {"+(mana.equals("Green")?"G":"R")+"}");}
            else {
                String kind=a.has("Cast")?"Cast":"CastCreature";assertTrue(a.has(kind));if(kind.equals("Cast"))plannedTargets.add(d);
                String card=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(a.getAsJsonObject(kind).get("spell").getAsInt()-1).getAsJsonObject().get("card").getAsString();castSpell(1,PhaseStep.PRECOMBAT_MAIN,actor,card);
            }
        }
        waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,true);setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull(initialState);assertEquals(1,casts.size());assertEquals(plannedChoices.size(),choiceIndex);assertEquals(plannedReplacements.size(),replacementIndex);assertEquals(plannedTargets.size(),targetIndex);assertTrue(currentGame.getStack().isEmpty());
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("initial",initialState);result.add("casts",casts);result.add("resolutions",resolutions);result.add("choices",choices);result.add("targets",targets);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("initial_libraries",initialLibraries);diagnostics.add("replacement_calls",replacements);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
