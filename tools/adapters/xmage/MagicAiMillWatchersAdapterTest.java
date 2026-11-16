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
public class MagicAiMillWatchersAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject scenario,initialState;
    private TestPlayer one,two;private final Map<Integer,UUID> initial=new HashMap<>();
    private final JsonArray casts=new JsonArray(),resolutions=new JsonArray(),choices=new JsonArray(),initialLibraries=new JsonArray(),replacements=new JsonArray();
    private final List<mage.game.PutToBattlefieldInfo> deferredHunt=new ArrayList<>();
    private Set<UUID> previous=new HashSet<>(),seen=new HashSet<>();private int expectedChoices;
    public MagicAiMillWatchersAdapterTest(Path input){this.input=input;}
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
        private final MagicAiMillWatchersAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiMillWatchersAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}
        @Override public boolean chooseUse(Outcome outcome,String message,Ability source,Game game){
            assertNotNull(source);assertEquals("Infesting Radroach",source.getSourceObject(game).getName());
            assertEquals(Zone.GRAVEYARD,game.getState().getZone(source.getSourceId()));
            boolean selected=super.chooseUse(outcome,message,source,game);
            JsonObject row=new JsonObject();row.addProperty("actor",trace.seat(getId()));row.addProperty("source",trace.label(source.getSourceId(),game));row.addProperty("source_zone","Graveyard");row.addProperty("return_card",selected);trace.choices.add(row);return selected;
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
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getTurnNum());turn.addProperty("active",seat(game.getActivePlayerId()));turn.addProperty("step",game.getTurnStepType()==PhaseStep.BEGIN_COMBAT?"BeginningCombat":"PrecombatMain");r.add("turn",turn);return r;
    }


    private void capture(Game game){
        if(name==null||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;
        if(initialState==null){
            assertEquals(1,game.getTurnNum());
            // Setup only: the fixture begins in main phase, after any earlier upkeep.
            if(!deferredHunt.isEmpty())game.cheat(one.getId(),Collections.emptyList(),Collections.emptyList(),deferredHunt,Collections.emptyList(),Collections.emptyList(),Collections.emptyList());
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
        hashes.put("glowingMillNoGain","75b31e2a7798d315fa76c658e3078056a5795ba976eb6a3a57c8d44d09ea8ac7");
        hashes.put("glowingMillOpponent","7c9d232d35e20b65f70ede7af5efa7284e538b1ec0b273ef51d1fcfb9e111c90");
        hashes.put("glowingMillSelf","9d86d5ee08aa90e04069df1c844081e49fcfa35b812b0779ca01c14acb64daad");
        hashes.put("glowingMillVoid","b150e5ba7b8a06ae8c1c90019c2aa4ead6b95b7738c7b4e1230915478597c2dc");
        hashes.put("radroachMillDecline","3d7bebeaa800e954a18aa8c6f34ec09d3d37e9a080510b75af42f8a6a16fb0d0");
        hashes.put("radroachMillExiled","ffb554530ed1dea22e6a8feebc32931521b47f03137b5079314176f8e88fc857");
        hashes.put("radroachMillOpponent","41f02bd5cb536a458b3185edf6378c55f9916e39cf4436abad07f800d9fb05ed");
        hashes.put("radroachMillSelf","8e6096f5362262493e829af393c4a662d7b8ba5dfcbf2b67bc3c640ef2f31c64");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        List<JsonObject> library=new ArrayList<>();
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")){library.add(o);continue;}addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        Collections.reverse(library);for(JsonObject o:library)addCard(Zone.LIBRARY,o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        for(mage.game.PutToBattlefieldInfo info:new ArrayList<>(getBattlefieldCards(one)))if(info.getCard().getName().equals("Witch Hunt")){deferredHunt.add(info);getBattlefieldCards(one).remove(info);}
        assertEquals(name.equals("glowingMillNoGain")?1:0,deferredHunt.size());
        boolean opponent=library.stream().anyMatch(o->o.get("card").getAsString().equals("Stitcher's Supplier"));int turn=opponent?2:1;TestPlayer caster=opponent?two:one;
        activateManaAbility(turn,PhaseStep.PRECOMBAT_MAIN,caster,"{T}: Add {B}");castSpell(turn,PhaseStep.PRECOMBAT_MAIN,caster,"Stitcher's Supplier");waitStackResolved(turn,PhaseStep.PRECOMBAT_MAIN,true);
        for(JsonElement raw:scenario.getAsJsonArray("decisions")){JsonObject d=raw.getAsJsonObject();if(!d.get("action").isJsonObject())continue;JsonObject a=d.getAsJsonObject("action");TestPlayer actor=d.get("actor").getAsString().equals("One")?one:two;
            if(a.has("OrderTriggers")){assertEquals(2,a.getAsJsonObject("OrderTriggers").getAsJsonArray("abilities").size());setChoice(actor,"Whenever");}
            if(a.has("Resolve")){boolean selected=a.getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("ReturnSourceToHand").get("return_card").getAsBoolean();setChoice(actor,selected);expectedChoices++;}
        }
        setStrictChooseMode(true);setStopAt(turn,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull(initialState);assertEquals(1,casts.size());assertEquals(expectedChoices,choices.size());assertTrue(currentGame.getStack().isEmpty());
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("initial",initialState);result.add("casts",casts);result.add("resolutions",resolutions);result.add("choices",choices);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("initial_libraries",initialLibraries);diagnostics.add("deferred_setup_cards",new Gson().toJsonTree(deferredHunt.isEmpty()?Collections.emptyList():Collections.singletonList("Witch Hunt|One")));diagnostics.add("replacement_calls",replacements);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
