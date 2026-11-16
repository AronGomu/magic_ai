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

/** Native mill effects and optional choices; no effects or game state are supplied by Rust. */
@RunWith(Parameterized.class)
public class MagicAiRadiationAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject scenario,initialState;
    private TestPlayer one,two;private final Map<Integer,UUID> initial=new HashMap<>();
    private final JsonArray casts=new JsonArray(),resolutions=new JsonArray(),choices=new JsonArray(),initialLibraries=new JsonArray(),replacements=new JsonArray();
    private final List<mage.game.PutToBattlefieldInfo> deferredHunt=new ArrayList<>();
    private Set<UUID> previous=new HashSet<>(),seen=new HashSet<>();private final JsonArray targets=new JsonArray(),triggers=new JsonArray(),anchors=new JsonArray();private final Set<UUID> seenTriggers=new HashSet<>();private final Set<String> anchored=new HashSet<>();
    public MagicAiRadiationAdapterTest(Path input){this.input=input;}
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
        private final MagicAiRadiationAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiRadiationAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            String card=source.getSourceObject(game).getName();assertEquals("Stifle",card);assertEquals("radiationStifled",trace.name);
            List<UUID> options=new ArrayList<>(target.possibleTargets(getId(),source,game));assertEquals(1,options.size());UUID selected=options.get(0);
            assertEquals("Radiation|Two|trigger",trace.label(selected,game));assertTrue(target.canTarget(getId(),selected,source,game));
            JsonObject row=new JsonObject();row.addProperty("actor",trace.seat(getId()));row.addProperty("source",card);row.add("candidates",new Gson().toJsonTree(Collections.singletonList(trace.label(selected,game))));row.addProperty("selected",trace.label(selected,game));trace.targets.add(row);target.addTarget(selected,source,game);return true;
        }
        @Override public int chooseReplacementEffect(Map<String,String> effects,Map<String,MageObject> objects,Game game){throw new AssertionError("unexpected overlapping replacement");}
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
        for(UUID id:initial.values()){Card c=game.getPermanent(id);if(c==null)c=game.getCard(id);int n=c.getCounters(game).getCount(mage.counters.CounterType.VOID);if(n>0)counters.add(c.getName()+"|"+seat(c.getOwnerId())+"|"+(game.getState().getZone(id)==Zone.EXILED?"Exile":game.getState().getZone(id).toString())+"|"+n);}
        Collections.sort(counters);r.add("void_counters",new Gson().toJsonTree(counters));
        r.add("rad_counters",new Gson().toJsonTree(new int[]{game.getPlayer(one.getId()).getCountersCount(mage.counters.CounterType.RAD),game.getPlayer(two.getId()).getCountersCount(mage.counters.CounterType.RAD)}));
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getTurnNum());turn.addProperty("active",seat(game.getActivePlayerId()));turn.addProperty("step",step(game));r.add("turn",turn);return r;
    }


    private String step(Game game){switch(game.getTurnStepType()){
        case PRECOMBAT_MAIN:return "PrecombatMain";case BEGIN_COMBAT:return "BeginningCombat";case DECLARE_ATTACKERS:return "DeclareAttackers";case DECLARE_BLOCKERS:return "DeclareBlockers";case COMBAT_DAMAGE:return "CombatDamage";case END_COMBAT:return "EndCombat";case POSTCOMBAT_MAIN:return "PostcombatMain";case END_TURN:return "End";case UPKEEP:return "Upkeep";case DRAW:return "Draw";default:throw new AssertionError(game.getTurnStepType());
    }}
    private void capture(Game game){
        if(name==null)return;
        if(initialState==null&&(game.getTurnNum()!=1||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN))return;
        if(initialState==null){
            assertEquals(1,game.getTurnNum());
            // Setup only: the fixture begins in main phase, after any earlier upkeep.
            if(!deferredHunt.isEmpty())game.cheat(one.getId(),Collections.emptyList(),Collections.emptyList(),deferredHunt,Collections.emptyList(),Collections.emptyList(),Collections.emptyList());
            assertEquals(20,game.getPlayer(one.getId()).getLife());assertEquals(20,game.getPlayer(two.getId()).getLife());
        }
        mapObjects(game);if(initialState==null)initialState=projection(game);
        String phase=step(game);if(Arrays.asList("PrecombatMain","BeginningCombat","EndCombat","End","Upkeep","Draw").contains(phase)&&anchored.add(game.getTurnNum()+"|"+phase))anchors.add(projection(game));
        boolean fresh=false;for(mage.game.stack.StackObject item:game.getStack())if(!(item instanceof mage.game.stack.Spell)&&seenTriggers.add(item.getId()))fresh=true;
        if(fresh)triggers.add(projection(game));
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject s:game.getStack())now.add(s.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell&&seen.add(game.getStack().peek().getId()))casts.add(projection(game));
        previous=now;
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("glowingRadiation","3c6df2846b5bddb0e13eba707563f71daf9429a10bb927e4614941555888b2cc");
        hashes.put("radiationEmptyLibrary","6f94e74b500775410b26c1c968dbea85b9457fd818532e2ffd47ba6939e0c705");
        hashes.put("radiationExiled","e801528eba3004ba96b4b14315178653b24d69a63b81f7deb0bf0e70fbb62f1c");
        hashes.put("radiationNoGain","2bf637202afedf9526898642661e9c93f14ebccec097734c4be389c04db15f12");
        hashes.put("radiationShortLibrary","2440b6c1d2cf000dde2ebf0c59d53e1e006f4fc96005ec014751094ecb856dbe");
        hashes.put("radiationStifled","e4019abbd825757118085dceae8badb7ae7126cad4f2200c52691a4ac292682d");
        hashes.put("radroachDamage","e65ab031cfe44e78f4163e61be1047bf859a8f64c93105831f642ed2fa870e8d");
        hashes.put("radroachRadiation","33f276c8eb9fa1d64177258079746da276abf328174a52af9e45b7cc587756ae");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        List<JsonObject> library=new ArrayList<>();
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")){library.add(o);continue;}addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        Collections.reverse(library);for(JsonObject o:library)addCard(Zone.LIBRARY,o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        for(mage.game.PutToBattlefieldInfo info:new ArrayList<>(getBattlefieldCards(one)))if(info.getCard().getName().equals("Witch Hunt")){deferredHunt.add(info);getBattlefieldCards(one).remove(info);}
        assertEquals(name.equals("radiationNoGain")?1:0,deferredHunt.size());
        attack(1,one,name.equals("radroachDamage")||name.equals("radroachRadiation")||name.equals("radiationEmptyLibrary")||name.equals("radiationStifled")?"Infesting Radroach":"Glowing One",two);
        if(name.equals("radiationStifled")){activateManaAbility(2,PhaseStep.PRECOMBAT_MAIN,one,"{T}: Add {U}");castSpell(2,PhaseStep.PRECOMBAT_MAIN,one,"Stifle");}
        for(JsonElement raw:scenario.getAsJsonArray("decisions")){JsonObject d=raw.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("OrderTriggers")){assertEquals(2,d.getAsJsonObject("action").getAsJsonObject("OrderTriggers").getAsJsonArray("abilities").size());setChoice(one,"Whenever");}}
        setStrictChooseMode(true);setStopAt(name.equals("radroachDamage")?1:2,name.equals("radroachDamage")?PhaseStep.END_COMBAT:PhaseStep.BEGIN_COMBAT);execute();capture(currentGame);
        assertNotNull(initialState);assertEquals(name.equals("radiationStifled")?1:0,casts.size());assertEquals(casts.size(),targets.size());assertTrue(currentGame.getStack().isEmpty());
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("initial",initialState);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);result.add("triggers",triggers);result.add("phase_anchors",anchors);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("initial_libraries",initialLibraries);diagnostics.add("deferred_setup_cards",new Gson().toJsonTree(deferredHunt.isEmpty()?Collections.emptyList():Collections.singletonList("Witch Hunt|One")));diagnostics.add("replacement_calls",replacements);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
