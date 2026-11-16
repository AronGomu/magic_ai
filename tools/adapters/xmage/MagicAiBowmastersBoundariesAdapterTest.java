package org.mage.test.magicai;
import com.google.gson.*;
import mage.MageObject;
import mage.abilities.Ability;
import mage.abilities.TriggeredAbility;
import mage.cards.Card;
import mage.constants.*;
import mage.counters.CounterType;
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

/** Frozen decisions through native test-player callbacks. Native effects and
 * legality are unchanged. Observe completed resolutions at priority boundaries. */
@RunWith(Parameterized.class)
public class MagicAiBowmastersBoundariesAdapterTest extends CardTestPlayerBase {
    private static final String BOW="Orcish Bowmasters",ARMY="Orc Army Token";
    private final Path input;
    private String name;private JsonObject scenario,finished;
    private TestPlayer one,two;
    private final Map<Integer,UUID> initial=new HashMap<>();
    private final List<UUID> tokens=new ArrayList<>();
    private final List<JsonObject> plannedTargets=new ArrayList<>();
    private int targetCalls,returnCalls,expectedCasts;
    private final JsonArray targets=new JsonArray(),amass=new JsonArray(),returns=new JsonArray(),casts=new JsonArray(),resolutions=new JsonArray();
    private Set<UUID> previous=new HashSet<>(),seen=new HashSet<>();
    private final Set<String> anchored=new HashSet<>();private final JsonArray anchors=new JsonArray();private boolean started;private int finalTurn;
    public MagicAiBowmastersBoundariesAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private String seat(UUID id){return id.equals(one.getId())?"One":"Two";}
    private String label(UUID id,Game game){
        if(id.equals(one.getId())||id.equals(two.getId()))return "Player:"+seat(id);
        Card card=game.getPermanent(id);if(card==null)card=game.getCard(id);assertNotNull(card);return card.getName()+"|"+seat(card.getOwnerId());
    }
    private void mapObjects(Game game){
        if(initial.isEmpty()){
            Set<UUID> assigned=new HashSet<>();int index=0;
            for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
                JsonObject o=raw.getAsJsonObject();Player owner=game.getPlayer(o.get("owner").getAsString().equals("One")?one.getId():two.getId());Collection<? extends Card> cards;
                switch(o.get("zone").getAsString()){
                    case "Hand":cards=owner.getHand().getCards(game);break;
                    case "Library":cards=owner.getLibrary().getCards(game);break;
                    case "Battlefield":cards=game.getBattlefield().getAllActivePermanents(owner.getId());break;
                    default:throw new AssertionError("Unsupported setup zone");
                }
                Card card=cards.stream().filter(c->c.getName().equals(o.get("card").getAsString())&&!assigned.contains(c.getId())).findFirst().orElseThrow(()->new AssertionError("Missing setup card"));
                initial.put(++index,card.getId());assigned.add(card.getId());
            }
        }
        for(Permanent p:game.getBattlefield().getAllActivePermanents())if(p.isToken()&&p.getName().equals(ARMY)&&!tokens.contains(p.getId()))tokens.add(p.getId());
    }
    private UUID object(int id,Game game){
        if(initial.containsKey(id))return initial.get(id);mapObjects(game);
        if(name.equals("bowDamagedArmy")&&id==10)return tokens.get(0);
        if(name.equals("bowMultipleArmies")&&id==20)return tokens.get(1);
        throw new AssertionError("Unmapped fixture identity "+id);
    }
    private UUID chosen(JsonObject target,Game game){return target.has("Player")?(target.get("Player").getAsString().equals("One")?one.getId():two.getId()):object(target.get("Object").getAsInt(),game);}
    private JsonObject targetRequest(UUID actor,Target target,Ability source,UUID selected,Game game){
        List<String> candidates=target.possibleTargets(actor,source,game).stream().map(id->label(id,game)).sorted().collect(Collectors.toList());
        assertTrue(target.canTarget(actor,selected,source,game));JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("source",source.getSourceObject(game).getName());r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",label(selected,game));return r;
    }
    private static class Scripted extends TestPlayer{
        private final MagicAiBowmastersBoundariesAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiBowmastersBoundariesAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){
            trace.capture(game);
            // The active player passes until the opponent's flash entry and
            // damage/amass finish, then casts the scripted Brainstorm in this draw step.
            if("bowEntryAfterFirstDraw".equals(trace.name)&&game.getTurnNum()==2&&game.getTurnStepType()==PhaseStep.DRAW
                    &&getId().equals(trace.two.getId())&&trace.tokens.isEmpty()){
                pass(game);return false;
            }
            boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public TriggeredAbility chooseTriggeredAbility(List<TriggeredAbility> abilities,Game game){
            for(TriggeredAbility a:abilities)assertEquals(BOW,a.getSourceObject(game).getName());return abilities.get(0);
        }
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            MageObject obj=source==null?null:source.getSourceObject(game);String card=obj==null?"":obj.getName();
            if(card.equals(BOW)||card.equals("Gilded Drake")||card.equals("Lightning Bolt")){
                assertFalse(target.isNotTarget());assertTrue(trace.targetCalls<trace.plannedTargets.size());JsonObject planned=trace.plannedTargets.get(trace.targetCalls++);assertEquals(planned.get("actor").getAsString(),trace.seat(getId()));
                JsonObject action=planned.getAsJsonObject("action");String kind=action.has("Cast")?"Cast":"ChooseTriggerTarget";UUID id=trace.chosen(action.getAsJsonObject(kind).getAsJsonObject("target"),game);
                trace.targets.add(trace.targetRequest(getId(),target,source,id,game));target.addTarget(id,source,game);assertTrue(target.getTargets().contains(id));return true;
            }
            if(card.equals("Brainstorm")){
                assertEquals(trace.two.getId(),getId());List<String> candidates=getHand().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
                assertTrue(candidates.stream().allMatch("Island"::equals));UUID id=getHand().getCards(game).iterator().next().getId();assertTrue(target.canTarget(getId(),id,source,game));target.addTarget(id,source,game);
                JsonObject r=new JsonObject();r.addProperty("actor",trace.seat(getId()));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",game.getCard(id).getName());trace.returns.add(r);trace.returnCalls++;return true;
            }
            return super.chooseTarget(outcome,target,source,game);
        }
        @Override public boolean choose(Outcome outcome,Target target,Ability source,Game game){
            if(source!=null&&source.getSourceObject(game)!=null&&source.getSourceObject(game).getName().equals(BOW)&&target.isNotTarget()){
                assertEquals("bowMultipleArmies",trace.name);Set<UUID> options=target.possibleTargets(getId(),source,game);assertEquals(2,options.size());
                UUID selected=trace.object(20,game);assertTrue(options.contains(selected));assertTrue(target.canTarget(getId(),selected,source,game));
                JsonObject r=new JsonObject();r.addProperty("actor",trace.seat(getId()));r.addProperty("targeting",!target.isNotTarget());r.add("candidates",new Gson().toJsonTree(options.stream().map(id->trace.label(id,game)).sorted().collect(Collectors.toList())));r.addProperty("selected",trace.label(selected,game));trace.amass.add(r);
                target.addTarget(selected,source,game);assertTrue(target.getTargets().contains(selected));return true;
            }
            return super.choose(outcome,target,source,game);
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
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getTurnNum());turn.addProperty("active",seat(game.getActivePlayerId()));turn.addProperty("step",step(game));
        if(game.getTurnStepType()==PhaseStep.DRAW){
            mage.watchers.common.CardsDrawnDuringDrawStepWatcher watcher=game.getState().getWatcher(mage.watchers.common.CardsDrawnDuringDrawStepWatcher.class);assertNotNull(watcher);
            turn.add("draws_this_draw_step",new Gson().toJsonTree(new int[]{watcher.getAmountCardsDrawn(one.getId()),watcher.getAmountCardsDrawn(two.getId())}));
        }
        r.add("turn",turn);r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{game.getPlayer(one.getId()).getLibrary().size(),game.getPlayer(two.getId()).getLibrary().size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>(),armies=new ArrayList<>();
        for(Permanent p:game.getBattlefield().getAllActivePermanents()){
            owners.add(p.getName()+"|"+seat(p.getOwnerId())+"|"+seat(p.getControllerId()));
            if(p.hasSubtype(SubType.ARMY,game)){
                List<String> types=new ArrayList<>();for(SubType t:p.getSubtype(game))types.add(t.toString());Collections.sort(types);
                assertTrue(p.isToken());assertTrue(p.getColor(game).isBlack());assertEquals(1,p.getColor(game).getColorCount());
                armies.add(p.getName()+"|"+seat(p.getOwnerId())+"|"+seat(p.getControllerId())+"|"+p.getCounters(game).getCount(CounterType.P1P1)+"|"+String.join(",",types));
            }
        }
        Collections.sort(owners);Collections.sort(armies);r.add("permanent_owners",new Gson().toJsonTree(owners));r.add("armies",new Gson().toJsonTree(armies));return r;
    }
    private String step(Game game){
        PhaseStep p=game.getTurnStepType();return p==PhaseStep.PRECOMBAT_MAIN?"PrecombatMain":p==PhaseStep.UPKEEP?"Upkeep":p==PhaseStep.DRAW?"Draw":p.toString();
    }
    private void capture(Game game){
        if(name==null||finished!=null)return;
        if(!started){if(game.getTurnNum()!=1||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;started=true;}
        mapObjects(game);
        PhaseStep phase=game.getTurnStepType();
        if(phase==PhaseStep.PRECOMBAT_MAIN||phase==PhaseStep.UPKEEP||phase==PhaseStep.DRAW){
            String key=game.getTurnNum()+"|"+step(game);if(anchored.add(key))anchors.add(projection(game));
        }
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject obj:game.getStack())now.add(obj.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell){
            mage.game.stack.StackObject spell=game.getStack().peek();if(seen.add(spell.getId()))casts.add(projection(game));
        }
        previous=now;if(casts.size()==expectedCasts&&now.isEmpty()&&game.getTurnNum()==finalTurn&&phase==PhaseStep.PRECOMBAT_MAIN)finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("bowEntryAfterFirstDraw","0943ccf0a25aa835d904da57dcf3fa8b4cc5e4b943eb1750115612faec242f5a");
        hashes.put("bowFirstDrawExempt","dae75da510e5ae823524cda57afbef6c80ba6ccf3796c99c362627d60fdb2ad8");
        hashes.put("bowForeignDrawStep","8bed367fc147f6690ed1d387dc2d4b52006f3278f8cfe32344b1353a1e4205b4");
        hashes.put("bowOwnDrawStep","be9544b61031ce87a818f384a5c17195b70129fea3879ecfc1ad258347a9db69");
        hashes.put("bowRetainsZombieArmy","2a6a1209deec7cb963350c549e5462323651b63684449b724aaea5b7598c834c");
        hashes.put("bowUpkeepThenFirstDraw","7d000d24d360d5570fad3f85a67d78796f4bcf9b5f6b8ad45a67e8c284d064ce");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        boolean activeOne=scenario.getAsJsonObject("setup").get("active").getAsString().equals("One");one=activeOne?playerA:playerB;two=activeOne?playerB:playerA;
        removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();setLife(one,20);setLife(two,20);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        }
        finalTurn=name.equals("bowForeignDrawStep")?3:name.equals("bowRetainsZombieArmy")?1:2;
        PhaseStep phase=name.equals("bowRetainsZombieArmy")?PhaseStep.PRECOMBAT_MAIN:name.equals("bowUpkeepThenFirstDraw")?PhaseStep.UPKEEP:PhaseStep.DRAW;
        int actionTurn=finalTurn;int passes=0;boolean workStarted=false;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();TestPlayer actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){if(workStarted&&++passes==2){waitStackResolved(actionTurn,phase,true);passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("ChooseTriggerTarget")||a.has("Cast"))plannedTargets.add(d);
            if(a.has("DeclareAttackers")){assertEquals(0,a.getAsJsonObject("DeclareAttackers").getAsJsonArray("attackers").size());continue;}
            if(a.has("TapLand")){workStarted=true;
                String mana=a.getAsJsonObject("TapLand").get("mana").getAsString();String symbol=mana.equals("Blue")?"U":mana.equals("Black")?"B":"R";activateAbility(actionTurn,phase,actor,"{T}: Add {"+symbol+"}");
            }else if(a.has("Cast")||a.has("CastSpell")||a.has("CastCreature")){
                String kind=a.has("Cast")?"Cast":a.has("CastSpell")?"CastSpell":"CastCreature";int id=a.getAsJsonObject(kind).get("spell").getAsInt();String card=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(id-1).getAsJsonObject().get("card").getAsString();
                castSpell(actionTurn,phase,actor,card);expectedCasts++;
            }else assertTrue(a.has("ChooseTriggerTarget")||a.has("Resolve")||a.has("OrderTriggers"));
        }
        setStrictChooseMode(true);setStopAt(finalTurn,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("Final priority checkpoint missing",finished);assertEquals(expectedCasts,casts.size());assertEquals(plannedTargets.size(),targetCalls);assertEquals(name.equals("bowFirstDrawExempt")||name.equals("bowRetainsZombieArmy")?0:2,returnCalls);
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("phase_anchors",anchors);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("amass_calls",amass);diagnostics.add("brainstorm_returns",returns);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
