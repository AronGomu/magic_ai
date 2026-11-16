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
public class MagicAiWitchPhaseAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject scenario,finished;
    private TestPlayer one,two;private int expectedCasts,expectedActivations,targetCalls,replacementCalls,sacrificeCalls;
    private final Map<Integer,UUID> initial=new HashMap<>();
    private final List<JsonObject> plannedTargets=new ArrayList<>(),plannedReplacements=new ArrayList<>(),plannedSacrifices=new ArrayList<>();
    private final JsonArray casts=new JsonArray(),resolutions=new JsonArray(),targets=new JsonArray(),replacements=new JsonArray(),discards=new JsonArray(),initialLibraries=new JsonArray();
    private final JsonArray activations=new JsonArray(),sacrifices=new JsonArray(),nameChoices=new JsonArray();
    private Set<UUID> previous=new HashSet<>(),seen=new HashSet<>();
    private final Set<UUID> seenTriggers=new HashSet<>();private final Set<String> anchored=new HashSet<>();
    private final JsonArray anchors=new JsonArray(),phaseTriggers=new JsonArray(),triggerTargets=new JsonArray();
    private final List<mage.game.PutToBattlefieldInfo> deferredHunt=new ArrayList<>();private TestPlayer huntOwner;
    private boolean started;private int finalTurn;private PhaseStep finalPhase;
    public MagicAiWitchPhaseAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.getFileName().toString().startsWith("witch")&&f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).collect(Collectors.toList());}
    }
    private String seat(UUID id){return id.equals(one.getId())?"One":"Two";}
    private String label(UUID id,Game game){
        if(id.equals(one.getId())||id.equals(two.getId()))return "Player:"+seat(id);
        mage.game.stack.StackObject stack=null;for(mage.game.stack.StackObject item:game.getStack())if(item.getId().equals(id)){stack=item;break;}
        if(stack!=null)return (stack instanceof mage.game.stack.Spell?stack.getName():game.getObject(stack.getSourceId()).getName())+"|"+seat(stack.getControllerId())+"|"+(stack instanceof mage.game.stack.Spell?"spell":((mage.game.stack.StackAbility)stack).isTriggeredAbility()?"trigger":"ability");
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
        if(source.equals("Lightning Bolt"))throw new AssertionError("Unexpected dynamic Bolt target");
        String wanted=source.equals("Counterspell")?"Fracturing Gust|One|spell":"Witch Hunt|One|trigger";
        for(mage.game.stack.StackObject s:game.getStack())if(label(s.getId(),game).equals(wanted))return s.getId();throw new AssertionError("Missing stack target "+wanted);
    }
    private static class Scripted extends TestPlayer {
        private final MagicAiWitchPhaseAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiWitchPhaseAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){
            trace.capture(game);
            boolean result=super.priority(game);trace.capture(game);return result;
        }

        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            String card=source.getSourceObject(game).getName();
            assertTrue(trace.targetCalls<trace.plannedTargets.size());JsonObject d=trace.plannedTargets.get(trace.targetCalls++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));
            JsonObject a=d.getAsJsonObject("action");String kind=a.has("ChooseTriggerTarget")?"ChooseTriggerTarget":"Cast";UUID selected=trace.chosen(a.getAsJsonObject(kind).getAsJsonObject("target"),card,game);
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
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getTurnNum());turn.addProperty("active",seat(game.getActivePlayerId()));turn.addProperty("step",step(game));r.add("turn",turn);
        JsonArray stackTargets=new JsonArray();for(mage.game.stack.StackObject item:game.getStack()){
            JsonObject entry=new JsonObject();entry.addProperty("object",label(item.getId(),game));List<String> selected=new ArrayList<>();
            for(Target t:item.getStackAbility().getTargets())for(UUID id:t.getTargets())selected.add(label(id,game));Collections.sort(selected);entry.add("targets",new Gson().toJsonTree(selected));stackTargets.add(entry);
        }r.add("stack_targets",stackTargets);
        r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{game.getPlayer(one.getId()).getLibrary().size(),game.getPlayer(two.getId()).getLibrary().size()}));r.addProperty("stack_size",game.getStack().size());List<String> stack=new ArrayList<>();for(mage.game.stack.StackObject item:game.getStack())stack.add(label(item.getId(),game));r.add("stack",new Gson().toJsonTree(stack));
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+seat(p.getOwnerId())+"|"+seat(p.getControllerId()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));
        List<String> tokens=new ArrayList<>();for(Permanent c:game.getBattlefield().getAllActivePermanents())if(c.isToken()){assertEquals("Goblin Token",c.getName());assertTrue(c.getColor(game).isRed());assertEquals(1,c.getColor(game).getColorCount());assertTrue(c.hasSubtype(SubType.GOBLIN,game));assertEquals(1,c.getPower().getValue());assertEquals(1,c.getToughness().getValue());tokens.add(label(c.getId(),game));}Collections.sort(tokens);r.add("tokens",new Gson().toJsonTree(tokens));return r;
    }

    private String step(Game game){PhaseStep p=game.getTurnStepType();return p==PhaseStep.PRECOMBAT_MAIN?"PrecombatMain":p==PhaseStep.UPKEEP?"Upkeep":p==PhaseStep.DRAW?"Draw":p==PhaseStep.END_TURN?"End":p.toString();}
    private void capture(Game game){
        if(name==null||finished!=null)return;
        if(!started){
            if(game.getTurnNum()!=1||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;
            // Match the fixture's main-phase initial condition, without an extra upkeep.
            game.cheat(huntOwner.getId(),Collections.emptyList(),Collections.emptyList(),deferredHunt,Collections.emptyList(),Collections.emptyList(),Collections.emptyList());
            started=true;assertEquals(20,game.getPlayer(one.getId()).getLife());assertEquals(20,game.getPlayer(two.getId()).getLife());
        }
        mapObjects(game);String phase=step(game);
        if(Arrays.asList("PrecombatMain","Upkeep","Draw","End").contains(phase)&&anchored.add(game.getTurnNum()+"|"+phase))anchors.add(projection(game));
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject item:game.getStack()){
            now.add(item.getId());
            if(item instanceof mage.game.stack.StackAbility&&((mage.game.stack.StackAbility)item).isTriggeredAbility()&&seenTriggers.add(item.getId())){
                assertEquals("Witch Hunt",game.getObject(item.getSourceId()).getName());phaseTriggers.add(projection(game));
                Ability a=item.getStackAbility();JsonObject choice=new JsonObject();choice.addProperty("controller",seat(item.getControllerId()));choice.add("turn",projection(game).get("turn"));
                List<String> candidates=new ArrayList<>(),selected=new ArrayList<>();boolean random=false;
                for(Target t:a.getTargets()){
                    assertTrue(t.isRandom());random=true;
                    Ability query=a.copy();query.getTargets().clearChosen();Target unchosen=query.getTargets().get(0);candidates.addAll(unchosen.possibleTargets(item.getControllerId(),query,game).stream().map(id->label(id,game)).collect(Collectors.toList()));
                    for(UUID id:t.getTargets())selected.add(label(id,game));
                    assertEquals(1,candidates.size());assertEquals(selected,candidates);
                }
                Collections.sort(candidates);Collections.sort(selected);choice.addProperty("random",random);choice.add("candidates",new Gson().toJsonTree(candidates));choice.add("selected",new Gson().toJsonTree(selected));triggerTargets.add(choice);
            }
        }
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell&&seen.add(game.getStack().peek().getId()))casts.add(projection(game));
        previous=now;
        if(casts.size()==expectedCasts&&now.isEmpty()&&game.getTurnNum()==finalTurn&&game.getTurnStepType()==finalPhase)finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("witchCycle","112b317890a22e0f0fd0e61ad8be2a144448ae1379d8efb06dd614345bbdd9f1");
        hashes.put("witchDestroyedEnd","8d146e7a6761e0073ec3773b211ae0478647beac7921ab060fc93cda35a6844a");
        hashes.put("witchDestroyedUpkeep","13205937d83303ac911e66d119d75e94ad22e70040c647d24426cf5a7164d30a");
        hashes.put("witchStifledEnd","e118ee33b6b764512427a69375a8610701258bc00a57876f432ec6468e4d9add");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        List<JsonObject> library=new ArrayList<>();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")){library.add(o);continue;}if(!o.get("card").getAsString().equals("Goblin Token"))addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        Collections.reverse(library);for(JsonObject o:library)addCard(Zone.LIBRARY,o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        huntOwner=name.equals("witchDestroyedUpkeep")?two:one;
        for(mage.game.PutToBattlefieldInfo info:new ArrayList<>(getBattlefieldCards(huntOwner)))if(info.getCard().getName().equals("Witch Hunt")){deferredHunt.add(info);getBattlefieldCards(huntOwner).remove(info);}
        assertEquals(1,deferredHunt.size());
        finalTurn=name.equals("witchCycle")?3:name.equals("witchDestroyedUpkeep")?2:1;
        finalPhase=finalTurn==1?PhaseStep.END_TURN:PhaseStep.UPKEEP;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();TestPlayer actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals("Pass",raw.getAsString());continue;}
            JsonObject a=raw.getAsJsonObject();
            if(a.has("DeclareAttackers")){assertEquals(0,a.getAsJsonObject("DeclareAttackers").getAsJsonArray("attackers").size());continue;}
            if(a.has("TapLand")){String mana=a.getAsJsonObject("TapLand").get("mana").getAsString();assertTrue(mana.equals("Blue")||mana.equals("Green"));activateAbility(finalTurn,finalPhase,actor,"{T}: Add {"+(mana.equals("Blue")?"U":"G")+"}");}
            else{
                String kind=a.has("Cast")?"Cast":"CastSpell";assertTrue(a.has(kind));if(kind.equals("Cast"))plannedTargets.add(d);
                String card=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(a.getAsJsonObject(kind).get("spell").getAsInt()-1).getAsJsonObject().get("card").getAsString();castSpell(finalTurn,finalPhase,actor,card);expectedCasts++;
            }
        }
        setStrictChooseMode(true);setStopAt(finalTurn,finalPhase==PhaseStep.UPKEEP?PhaseStep.DRAW:PhaseStep.CLEANUP);execute();
        assertNotNull("Missing final priority state",finished);assertEquals(expectedCasts,casts.size());assertEquals(plannedTargets.size(),targetCalls);assertEquals(0,replacementCalls);assertEquals(0,activations.size());
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("phase_anchors",anchors);result.add("phase_triggers",phaseTriggers);result.add("casts",casts);result.add("activations",activations);result.add("sacrifices",sacrifices);result.add("name_choices",nameChoices);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("discard_calls",discards);diagnostics.add("initial_libraries",initialLibraries);diagnostics.add("trigger_targets",triggerTargets);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
