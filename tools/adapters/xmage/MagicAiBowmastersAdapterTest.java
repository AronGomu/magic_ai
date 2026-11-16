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
public class MagicAiBowmastersAdapterTest extends CardTestPlayerBase {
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
    public MagicAiBowmastersAdapterTest(Path input){this.input=input;}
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
        private final MagicAiBowmastersAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiBowmastersAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){
            trace.capture(game);
            // The native harness has separate player action queues. Keep the
            // active player passing until the scripted opponent's flash Bowmasters
            // and its trigger finish, before that player's Gilded Drake cast.
            if("bowMultipleArmies".equals(trace.name)&&game.getTurnStepType()==PhaseStep.PRECOMBAT_MAIN
                    &&getId().equals(trace.one.getId())&&trace.casts.size()>=1&&trace.tokens.size()<2){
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
        r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{game.getPlayer(one.getId()).getLibrary().size(),game.getPlayer(two.getId()).getLibrary().size()}));r.addProperty("stack_size",game.getStack().size());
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
    private void capture(Game game){
        if(name==null||finished!=null||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;mapObjects(game);
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject obj:game.getStack())now.add(obj.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell){
            mage.game.stack.StackObject spell=game.getStack().peek();if(seen.add(spell.getId()))casts.add(projection(game));
        }
        previous=now;if(casts.size()==expectedCasts&&now.isEmpty())finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("bowDamagedArmy","ce4852c3ab6d93266d4ab6dfd54d2eceedc1767dc06d32866743efbe5aab954e");
        hashes.put("bowEntry","569b57f54566fc6bc8ce6732b11c31124c0987837700b9674e29eff94983289e");
        hashes.put("bowMultipleArmies","06fd11598123b2d0e27eec995e1b8c3832fb922621713333279bcb4d184e53c5");
        hashes.put("bowOrbDraws","6d617790a2e81842324309d1df9a888082b5f6b676a9b2608be74ab3ffda2e97");
        hashes.put("bowOrbEntry","10aa3abb1383e4410da683801b7995c5c459962b83decadfd091f53ba68e54e7");
        hashes.put("bowOwnDraws","c553ab2e543018886cfe7fcf8a8f1b114b427d145ccd1035faec6fc1a647f327");
        hashes.put("bowSourceGoneAfterDraw","2ac84d0088f53920a4657b357581c31329a9aacbb2bfa38249521e68f2165d12");
        hashes.put("bowSourceGoneBeforeDraw","a70968941e3ce231e45d1f76924109477383245076190ab3b74f9cbe7f692e31");
        hashes.put("bowTargetGone","2c3692373f6407807d660e89652b47614173d2e156a1945ffe530d502945eab6");
        hashes.put("bowThreeDraws","bae364212a5361e818051ea0e47377bdd8d3f2cb35733373728f75cef9acd3d2");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        boolean activeOne=scenario.getAsJsonObject("setup").get("active").getAsString().equals("One");one=activeOne?playerA:playerB;two=activeOne?playerB:playerA;
        removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();setLife(one,20);setLife(two,20);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        }
        PhaseStep phase=PhaseStep.PRECOMBAT_MAIN;int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();TestPlayer actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){if(++passes==2){waitStackResolved(1,phase,true);passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("ChooseTriggerTarget")||a.has("Cast"))plannedTargets.add(d);
            if(a.has("TapLand")){
                String mana=a.getAsJsonObject("TapLand").get("mana").getAsString();String symbol=mana.equals("Blue")?"U":mana.equals("Black")?"B":"R";activateAbility(1,phase,actor,"{T}: Add {"+symbol+"}");
            }else if(a.has("Cast")||a.has("CastSpell")||a.has("CastCreature")){
                String kind=a.has("Cast")?"Cast":a.has("CastSpell")?"CastSpell":"CastCreature";int id=a.getAsJsonObject(kind).get("spell").getAsInt();String card=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(id-1).getAsJsonObject().get("card").getAsString();
                castSpell(1,phase,actor,card);expectedCasts++;
            }else assertTrue(a.has("ChooseTriggerTarget")||a.has("Resolve")||a.has("OrderTriggers"));
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("Final priority checkpoint missing",finished);assertEquals(expectedCasts,casts.size());assertEquals(plannedTargets.size(),targetCalls);assertEquals(name.contains("Draw")?2:0,returnCalls);
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("amass_calls",amass);diagnostics.add("brainstorm_returns",returns);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
