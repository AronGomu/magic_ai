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
public class MagicAiDauthiReplacementAdapterTest extends CardTestPlayerBase {
    private final Path input;private JsonObject scenario,finished,initialState;private String name;
    private TestPlayer one,two;private final Map<Integer,UUID> initial=new HashMap<>();
    private final JsonArray casts=new JsonArray(),activations=new JsonArray(),resolutions=new JsonArray(),targets=new JsonArray(),choices=new JsonArray(),choiceRanges=new JsonArray();
    private final List<JsonObject> plannedTargets=new ArrayList<>();private int targetCalls,expectedCasts,expectedActivations;
    private final List<JsonObject> plannedReplacements=new ArrayList<>();private final JsonArray replacements=new JsonArray();private int replacementCalls;private int emptyChoices;private final JsonArray anchors=new JsonArray();private final Set<String> anchored=new HashSet<>();
    private Set<UUID> previous=new HashSet<>();
    public MagicAiDauthiReplacementAdapterTest(Path input){this.input=input;}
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
            Collection<? extends Card> cards=o.get("zone").getAsString().equals("Hand")?owner.getHand().getCards(game):o.get("zone").getAsString().equals("Library")?owner.getLibrary().getCards(game):game.getBattlefield().getAllActivePermanents(owner.getId());
            Card c=cards.stream().filter(card->card.getName().equals(o.get("card").getAsString())&&!used.contains(card.getId())).findFirst().orElseThrow(()->new AssertionError("missing setup card"));initial.put(++i,c.getId());used.add(c.getId());
        }
        assertEquals(0,game.getPlayer(one.getId()).getLibrary().size());assertEquals(0,game.getPlayer(two.getId()).getLibrary().size());
    }
    private UUID selectedTarget(JsonObject target,String source,Game game){
        if(target.has("Player"))return target.get("Player").getAsString().equals("One")?one.getId():two.getId();
        int id=target.get("Object").getAsInt();if(initial.containsKey(id))return initial.get(id);
        if(source.equals("Stifle")){for(mage.game.stack.StackObject item:game.getStack())if(!(item instanceof mage.game.stack.Spell))return item.getId();}
        if(source.equals("Swords to Plowshares")){for(Permanent p:game.getBattlefield().getAllActivePermanents())if(p.getName().equals("Balduvian Bears"))return p.getId();}
        throw new AssertionError("missing dynamic target "+source);

    }
    private static class Scripted extends TestPlayer {
        private final MagicAiDauthiReplacementAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiDauthiReplacementAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){trace.capture(game);return super.priority(game);}
        @Override public int chooseReplacementEffect(Map<String,String> effects,Map<String,MageObject> objects,Game game){
            assertEquals(2,effects.size());JsonObject d=trace.plannedReplacements.get(trace.replacementCalls++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));
            UUID wanted=trace.initial.get(d.getAsJsonObject("action").getAsJsonObject("ChooseReplacement").getAsJsonObject("effect").get("source").getAsInt());List<String> candidates=new ArrayList<>();int selected=-1,index=0;
            for(String key:effects.keySet()){MageObject obj=objects.get(key);assertNotNull(obj);assertTrue(Arrays.asList("Dauthi Voidwalker","Rest in Peace","Leyline of the Void").contains(obj.getName()));candidates.add(trace.label(obj.getId(),game));if(obj.getId().equals(wanted))selected=index;index++;}
            assertTrue(selected>=0);Collections.sort(candidates);JsonObject r=new JsonObject();r.addProperty("actor",trace.seat(getId()));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",trace.label(wanted,game));trace.replacements.add(r);return selected;
        }
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            JsonObject d=trace.plannedTargets.get(trace.targetCalls++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));String card=source.getSourceObject(game).getName();
            UUID selected=trace.selectedTarget(d.getAsJsonObject("action").getAsJsonObject("Cast").getAsJsonObject("target"),card,game);
            List<String> candidates=target.possibleTargets(getId(),source,game).stream().map(id->trace.label(id,game)).sorted().collect(Collectors.toList());assertTrue(target.canTarget(getId(),selected,source,game));
            JsonObject row=new JsonObject();row.addProperty("actor",trace.seat(getId()));row.addProperty("source",card);row.add("candidates",new Gson().toJsonTree(candidates));row.addProperty("selected",trace.label(selected,game));trace.targets.add(row);target.addTarget(selected,source,game);return true;
        }
        @Override public boolean choose(Outcome outcome,Target target,Ability source,Game game,Map<String,java.io.Serializable> options){
            if(source==null||!"Dauthi Voidwalker".equals(source.getSourceObject(game).getName()))return super.choose(outcome,target,source,game,options);
            List<String> candidates=target.possibleTargets(getId(),source,game).stream().map(id->trace.label(id,game)).sorted().collect(Collectors.toList());
            if(candidates.isEmpty()) {trace.emptyChoices++;assertFalse(super.choose(outcome,target,source,game,options));assertTrue(target.getTargets().isEmpty());return false;}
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
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getTurnNum());turn.addProperty("active",seat(game.getActivePlayerId()));turn.addProperty("step",step(game));r.add("turn",turn);return r;
    }


    private String step(Game game){PhaseStep p=game.getTurnStepType();return p==PhaseStep.POSTCOMBAT_MAIN?"PostcombatMain":p==PhaseStep.UPKEEP?"Upkeep":p==PhaseStep.END_TURN?"End":p==PhaseStep.PRECOMBAT_MAIN?"PrecombatMain":p.toString();}
    private void capture(Game game){
        if(name==null||finished!=null)return;
        if(initialState==null&&!(game.getTurnNum()==1&&game.getTurnStepType()==PhaseStep.PRECOMBAT_MAIN))return;
        String phase=step(game);if(!Arrays.asList("PrecombatMain","PostcombatMain","End","Upkeep").contains(phase))return;
        mapObjects(game);if(initialState==null)initialState=projection(game);
        if(anchored.add(game.getTurnNum()+"|"+phase))anchors.add(projection(game));
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject item:game.getStack())now.add(item.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        for(mage.game.stack.StackObject item:game.getStack())if(!previous.contains(item.getId())){if(item instanceof mage.game.stack.Spell)casts.add(projection(game));else activations.add(projection(game));}
        previous=now;
        boolean finalPhase=name.equals("dauthiReplaceCombat")?game.getTurnNum()==1&&game.getTurnStepType()==PhaseStep.POSTCOMBAT_MAIN:game.getTurnNum()==1&&game.getTurnStepType()==PhaseStep.PRECOMBAT_MAIN;
        if(finalPhase&&casts.size()==expectedCasts&&activations.size()==expectedActivations&&now.isEmpty())finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("dauthiReplaceCombat","e57e8f32c06caf521005f7c007e5fa8478763589f6b07a270956a11868ab455e");
        hashes.put("dauthiReplaceLeylineDauthi","30bc2dbf8bf689216f06d2528a66fa7865bed9183c78b7da7bea56f2da3dda3c");
        hashes.put("dauthiReplaceLeylineOther","f245f6634f53f846e1e2a72efd2090b17c41de1396499a0f460d327e4d03c1a5");
        hashes.put("dauthiReplaceRipDauthi","dffb35f9338344546b39b242bea2c45b980aa438d7ec5a4bda8c584c0c8100fb");
        hashes.put("dauthiReplaceRipOther","d2fcc3f62d2254e32c5cc05577cf41dbd03ea07fe720ba3f5ab975f356c99a22");
        hashes.put("dauthiReplaceSourceExiled","1eb48a16f55d92948bb1e6b8d50c75a540a5b2dc64ed0e717bd1719a112f954e");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        for(JsonElement raw:scenario.getAsJsonArray("decisions")){JsonObject d=raw.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("Cast"))plannedTargets.add(d);}
        for(JsonElement raw:scenario.getAsJsonArray("decisions")){JsonObject d=raw.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("ChooseReplacement"))plannedReplacements.add(d);}
        PhaseStep main=PhaseStep.PRECOMBAT_MAIN;expectedActivations=0;expectedCasts=0;
        if(name.equals("dauthiReplaceCombat")){
            attack(1,one,"Dauthi Voidwalker",two);block(1,two,"Dauthi Voidwalker","Dauthi Voidwalker");
        }else{
            activateManaAbility(1,main,one,"{T}: Add {R}");castSpell(1,main,one,"Lightning Bolt");waitStackResolved(1,main,true);expectedCasts=1;
            if(name.equals("dauthiReplaceSourceExiled")){
                activateAbility(1,main,one,"{T}, Sacrifice");setChoice(one,"Balduvian Bears");waitStackResolved(1,main,true);
                castSpell(1,main,one,"Balduvian Bears");waitStackResolved(1,main,true);expectedCasts=2;expectedActivations=1;
            }
        }
        setStrictChooseMode(true);setStopAt(1,name.equals("dauthiReplaceCombat")?PhaseStep.END_TURN:PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("missing final priority state",finished);assertEquals(expectedCasts,casts.size());assertEquals(expectedActivations,activations.size());assertEquals(plannedTargets.size(),targetCalls);assertEquals(plannedReplacements.size(),replacementCalls);assertEquals(expectedActivations,choices.size());
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("initial",initialState);result.add("phase_anchors",anchors);result.add("casts",casts);result.add("activations",activations);result.add("resolutions",resolutions);result.add("targets",targets);result.add("choices",choices);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("choice_ranges",choiceRanges);assertEquals(0,emptyChoices);diagnostics.add("replacement_calls",replacements);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
