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

/** Project-owned decisions; native card effects, replacement, activation and casting. */
@RunWith(Parameterized.class)
public class MagicAiR01DauthiStandardAdapterTest extends CardTestPlayerBase {
    private final Path input;private JsonObject scenario,finished,initialState;private String name;
    private TestPlayer one,two;private final Map<Integer,UUID> initial=new HashMap<>();
    private final JsonArray casts=new JsonArray(),activations=new JsonArray(),resolutions=new JsonArray(),targets=new JsonArray(),choices=new JsonArray(),choiceRanges=new JsonArray();
    private final List<JsonObject> plannedTargets=new ArrayList<>();private int targetCalls,expectedCasts,expectedActivations;
    private Set<UUID> previous=new HashSet<>();
    public MagicAiR01DauthiStandardAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.getFileName().toString().startsWith("dauthi")&&f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).collect(Collectors.toList());}
    }
    private String seat(UUID id){assertTrue(id.equals(one.getId())||id.equals(two.getId()));return id.equals(one.getId())?"One":"Two";}
    private String zone(Zone z){switch(z){case EXILED:return "Exile";case BATTLEFIELD:return "Battlefield";case HAND:return "Hand";case GRAVEYARD:return "Graveyard";case STACK:return "Stack";case LIBRARY:return "Library";default:throw new AssertionError(z);}}
    private String label(UUID id,Game game){
        if(id.equals(one.getId())||id.equals(two.getId()))return "Player:"+seat(id);
        for(mage.game.stack.StackObject item:game.getStack())if(item.getId().equals(id))return (item instanceof mage.game.stack.Spell?item.getName():game.getObject(item.getSourceId()).getName())+"|"+seat(item.getControllerId())+"|"+(item instanceof mage.game.stack.Spell?"spell":"ability");
        Card c=game.getPermanent(id);if(c==null)c=game.getCard(id);assertNotNull(c);return c.getName()+"|"+seat(c.getOwnerId());
    }
    private void mapObjects(Game game){
        if(!initial.isEmpty())return;Set<UUID> used=new HashSet<>();int i=0;
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=raw.getAsJsonObject();Player owner=game.getPlayer(o.get("owner").getAsString().equals("One")?one.getId():two.getId());
            Collection<? extends Card> cards=o.get("zone").getAsString().equals("Hand")?owner.getHand().getCards(game):game.getBattlefield().getAllActivePermanents(owner.getId());
            Card c=cards.stream().filter(card->card.getName().equals(o.get("card").getAsString())&&!used.contains(card.getId())).findFirst().orElseThrow(()->new AssertionError("missing setup card"));initial.put(++i,c.getId());used.add(c.getId());
        }
        assertEquals(0,game.getPlayer(one.getId()).getLibrary().size());assertEquals(0,game.getPlayer(two.getId()).getLibrary().size());
    }
    private UUID selectedTarget(JsonObject target,String source,Game game){
        if(target.has("Player"))return target.get("Player").getAsString().equals("One")?one.getId():two.getId();
        int id=target.get("Object").getAsInt();if(initial.containsKey(id))return initial.get(id);
        assertEquals("Cancel",source);for(mage.game.stack.StackObject item:game.getStack())if(item.getName().equals("Lightning Bolt"))return item.getId();throw new AssertionError("missing Bolt");
    }
    private static class Scripted extends TestPlayer {
        private final MagicAiR01DauthiStandardAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiR01DauthiStandardAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){trace.capture(game);if("dauthiStack".equals(trace.name)&&getId().equals(trace.one.getId())&&trace.targetCalls==0&&game.getTurnStepType()==PhaseStep.PRECOMBAT_MAIN){pass(game);return false;}return super.priority(game);}
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            JsonObject d=trace.plannedTargets.get(trace.targetCalls++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));String card=source.getSourceObject(game).getName();
            UUID selected=trace.selectedTarget(d.getAsJsonObject("action").getAsJsonObject("Cast").getAsJsonObject("target"),card,game);
            List<String> candidates=target.possibleTargets(getId(),source,game).stream().map(id->trace.label(id,game)).sorted().collect(Collectors.toList());assertTrue(target.canTarget(getId(),selected,source,game));
            JsonObject row=new JsonObject();row.addProperty("actor",trace.seat(getId()));row.addProperty("source",card);row.add("candidates",new Gson().toJsonTree(candidates));row.addProperty("selected",trace.label(selected,game));trace.targets.add(row);target.addTarget(selected,source,game);return true;
        }
        @Override public boolean choose(Outcome outcome,Target target,Ability source,Game game,Map<String,java.io.Serializable> options){
            if(source==null||!"Dauthi Voidwalker".equals(source.getSourceObject(game).getName()))return super.choose(outcome,target,source,game,options);
            List<String> candidates=target.possibleTargets(getId(),source,game).stream().map(id->trace.label(id,game)).sorted().collect(Collectors.toList());
            JsonObject range=new JsonObject();range.addProperty("minimum",target.getMinNumberOfTargets());range.addProperty("maximum",target.getMaxNumberOfTargets());trace.choiceRanges.add(range);
            boolean result=super.choose(outcome,target,source,game,options);assertTrue(result);assertEquals(1,target.getTargets().size());
            JsonObject row=new JsonObject();row.addProperty("actor",trace.seat(getId()));row.add("candidates",new Gson().toJsonTree(candidates));row.addProperty("selected",trace.label(target.getFirstTarget(),game));trace.choices.add(row);return result;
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
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+seat(p.getOwnerId())+"|"+seat(p.getControllerId()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));
        List<String> tokens=new ArrayList<>();for(Permanent c:game.getBattlefield().getAllActivePermanents())if(c.isToken()){assertEquals("Goblin Token",c.getName());assertTrue(c.getColor(game).isRed());assertEquals(1,c.getColor(game).getColorCount());assertTrue(c.hasSubtype(SubType.GOBLIN,game));assertEquals(1,c.getPower().getValue());assertEquals(1,c.getToughness().getValue());tokens.add(label(c.getId(),game));}Collections.sort(tokens);r.add("tokens",new Gson().toJsonTree(tokens));
        List<String> counters=new ArrayList<>(),permissions=new ArrayList<>(),stackOwners=new ArrayList<>();
        for(UUID id:initial.values()){Card c=game.getPermanent(id);if(c==null)c=game.getCard(id);int count=c.getCounters(game).getCount(mage.counters.CounterType.VOID);if(count>0)counters.add(c.getName()+"|"+seat(c.getOwnerId())+"|"+zone(game.getState().getZone(id))+"|"+count);}
        // Query permissions on a copy: asThough may cache a free-cast approval.
        Game probe=game.copy();
        for(UUID player:Arrays.asList(one.getId(),two.getId()))for(Card c:game.getExile().getCardsOwned(game,player))for(UUID actor:Arrays.asList(one.getId(),two.getId())){
            Card card=probe.getCard(c.getId());Ability ability=card.getSpellAbility();
            if(ability!=null&&!probe.getContinuousEffects().asThough(card.getId(),AsThoughEffectType.PLAY_FROM_NOT_OWN_HAND_ZONE,ability,actor,probe).isEmpty())permissions.add(c.getName()+"|"+seat(c.getOwnerId())+"|"+seat(actor));
        }
        for(mage.game.stack.StackObject item:game.getStack())if(item instanceof mage.game.stack.Spell){Card c=game.getCard(item.getSourceId());stackOwners.add(c.getName()+"|"+seat(c.getOwnerId())+"|"+seat(item.getControllerId()));}
        Collections.sort(counters);Collections.sort(permissions);Collections.sort(stackOwners);
        r.add("void_counters",new Gson().toJsonTree(counters));r.add("permissions",new Gson().toJsonTree(permissions));r.add("spell_owners",new Gson().toJsonTree(stackOwners));
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getTurnNum());turn.addProperty("active",seat(game.getActivePlayerId()));turn.addProperty("step",game.getTurnStepType()==PhaseStep.POSTCOMBAT_MAIN?"PostcombatMain":"PrecombatMain");r.add("turn",turn);return r;
    }


    private void capture(Game game){
        if(name==null||finished!=null||!(game.getTurnStepType()==PhaseStep.PRECOMBAT_MAIN||game.getTurnStepType()==PhaseStep.POSTCOMBAT_MAIN))return;
        mapObjects(game);if(initialState==null)initialState=projection(game);
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject item:game.getStack())now.add(item.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        for(mage.game.stack.StackObject item:game.getStack())if(!previous.contains(item.getId())){if(item instanceof mage.game.stack.Spell)casts.add(projection(game));else activations.add(projection(game));}
        previous=now;
        if(casts.size()==expectedCasts&&activations.size()==expectedActivations&&now.isEmpty())finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("dauthiBattlefield","32dca1b886f5c453b7a21acf84d25cab5512cdf98de46658b50b5bdd24cdd1ea");
        hashes.put("dauthiStack","86d16ec3cb7eb299bfc027404586474a19c91bdf3febc62fe52cfea97f40abc7");
        hashes.put("dauthiWrongZone","f06460278dfd04757d2a7761a68e99dbe3424fc64be052ff7a9b9356f3f14812");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        for(JsonElement raw:scenario.getAsJsonArray("decisions")){JsonObject d=raw.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("Cast"))plannedTargets.add(d);}
        PhaseStep main=PhaseStep.PRECOMBAT_MAIN;
        if(name.equals("dauthiStack")){
            activateManaAbility(1,main,two,"{T}: Add {R}");castSpell(1,main,two,"Lightning Bolt");
            activateManaAbility(1,main,one,"{T}: Add {U}",3);castSpell(1,main,one,"Cancel",TestPlayer.NO_TARGET,"Lightning Bolt");waitStackResolved(1,main,true);
            activateAbility(1,PhaseStep.POSTCOMBAT_MAIN,one,"{T}, Sacrifice");setChoice(one,"Lightning Bolt");waitStackResolved(1,PhaseStep.POSTCOMBAT_MAIN,true);
            castSpell(1,PhaseStep.POSTCOMBAT_MAIN,one,"Lightning Bolt");waitStackResolved(1,PhaseStep.POSTCOMBAT_MAIN,true);expectedCasts=3;expectedActivations=1;
        }else{
            activateManaAbility(1,main,one,"{T}: Add {R}");castSpell(1,main,one,"Lightning Bolt");waitStackResolved(1,main,true);
            expectedCasts=1;expectedActivations=0;
            if(name.equals("dauthiBattlefield")){activateAbility(1,main,one,"{T}, Sacrifice");setChoice(one,"Balduvian Bears");waitStackResolved(1,main,true);castSpell(1,main,one,"Balduvian Bears");waitStackResolved(1,main,true);expectedCasts=2;expectedActivations=1;}
        }
        setStrictChooseMode(true);setStopAt(1,name.equals("dauthiStack")?PhaseStep.END_TURN:PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("missing final priority state",finished);assertEquals(expectedCasts,casts.size());assertEquals(expectedActivations,activations.size());assertEquals(plannedTargets.size(),targetCalls);assertEquals(expectedActivations,choices.size());
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("initial",initialState);result.add("casts",casts);result.add("activations",activations);result.add("resolutions",resolutions);result.add("targets",targets);result.add("choices",choices);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("choice_ranges",choiceRanges);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
