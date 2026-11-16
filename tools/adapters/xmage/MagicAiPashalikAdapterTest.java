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
public class MagicAiPashalikAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject scenario,finished;
    private TestPlayer one,two;private int expectedCasts,expectedActivations,targetCalls,replacementCalls,sacrificeCalls;
    private final Map<Integer,UUID> initial=new HashMap<>();
    private final List<JsonObject> plannedTargets=new ArrayList<>(),plannedReplacements=new ArrayList<>(),plannedSacrifices=new ArrayList<>();
    private final JsonArray casts=new JsonArray(),resolutions=new JsonArray(),targets=new JsonArray(),replacements=new JsonArray(),discards=new JsonArray(),initialLibraries=new JsonArray();
    private final JsonArray activations=new JsonArray(),sacrifices=new JsonArray(),nameChoices=new JsonArray();
    private Set<UUID> previous=new HashSet<>(),seen=new HashSet<>();
    public MagicAiPashalikAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).collect(Collectors.toList());}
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
        // The shared fixture starts with an existing native Goblin token.
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();if(o.get("card").getAsString().equals("Goblin Token")){
            assertEquals("Battlefield",o.get("zone").getAsString());UUID owner=o.get("owner").getAsString().equals("One")?one.getId():two.getId();
            assertTrue(new mage.game.permanent.token.GoblinToken().putOntoBattlefield(1,game,null,owner));
        }}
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
        String wanted="Pashalik Mons|One|"+(name.equals("pashalikCounterActivation")?"ability":"trigger");
        for(mage.game.stack.StackObject s:game.getStack())if(label(s.getId(),game).equals(wanted))return s.getId();throw new AssertionError("Missing stack target "+wanted);
    }
    private static class Scripted extends TestPlayer {
        private final MagicAiPashalikAdapterTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiPashalikAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean priority(Game game){
            trace.capture(game);
            return super.priority(game);
        }
        @Override public boolean chooseUse(Outcome outcome,String message,Ability source,Game game){
            if(source.getSourceObject(game)!=null&&source.getSourceObject(game).getName().equals("Consign to Memory")&&message.startsWith("Pay ")&&message.contains("Replicate"))return false;
            return super.chooseUse(outcome,message,source,game);
        }
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            String card=source.getSourceObject(game).getName();
            assertTrue(trace.targetCalls<trace.plannedTargets.size());JsonObject d=trace.plannedTargets.get(trace.targetCalls++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));
            JsonObject a=d.getAsJsonObject("action");String kind=a.has("ChooseTriggerTarget")?"ChooseTriggerTarget":"Cast";UUID selected=trace.chosen(a.getAsJsonObject(kind).getAsJsonObject("target"),card,game);
            List<String> candidates=target.possibleTargets(getId(),source,game).stream().map(id->trace.label(id,game)).sorted().collect(Collectors.toList());assertTrue(target.canTarget(getId(),selected,source,game));
            JsonObject r=new JsonObject();r.addProperty("actor",trace.seat(getId()));r.addProperty("source",card);r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",trace.label(selected,game));if(kind.equals("ChooseTriggerTarget"))r.addProperty("minimum",target.getMinNumberOfTargets());trace.targets.add(r);target.addTarget(selected,source,game);return true;
        }
        @Override public boolean choose(Outcome outcome,Target target,Ability source,Game game){
            if(target instanceof mage.target.common.TargetSacrifice){
                assertTrue(target.isNotTarget());assertEquals("Pashalik Mons",source.getSourceObject(game).getName());
                JsonObject d=trace.plannedSacrifices.get(trace.sacrificeCalls++);assertEquals(d.get("actor").getAsString(),trace.seat(getId()));int victim=d.getAsJsonObject("action").getAsJsonObject("ActivateSacrifice").get("sacrifice").getAsInt();
                UUID selected=trace.initial.get(victim);if(selected==null){assertEquals("pashalikCastThenSacrifice",trace.name);selected=game.getBattlefield().getAllActivePermanents(getId()).stream().filter(c->c.getName().equals("Pashalik Mons")).findFirst().get().getId();}Set<UUID> options=target.possibleTargets(getId(),source,game);assertTrue(options.contains(selected));assertTrue(target.canTarget(getId(),selected,source,game));
                JsonObject r=new JsonObject();r.addProperty("actor",trace.seat(getId()));r.addProperty("source","Pashalik Mons");r.addProperty("targeting",!target.isNotTarget());r.add("candidates",new Gson().toJsonTree(options.stream().map(id->trace.label(id,game)).sorted().collect(Collectors.toList())));r.addProperty("selected",trace.label(selected,game));trace.sacrifices.add(r);target.addTarget(selected,source,game);return true;
            }return super.choose(outcome,target,source,game);
        }
        @Override public boolean choose(Outcome outcome,mage.choices.Choice choice,Game game){
            boolean result=super.choose(outcome,choice,game);
            if(choice.getHintType()==mage.choices.ChoiceHintType.CARD&&choice.getMessage().equals("Choose a card name")){
                assertTrue(choice.isRequired());assertEquals("Pashalik Mons",choice.getChoice());assertTrue(choice.getChoices().contains(choice.getChoice()));JsonObject r=new JsonObject();r.addProperty("actor",trace.seat(getId()));r.addProperty("selected",choice.getChoice());r.addProperty("admitted",true);trace.nameChoices.add(r);
            }return result;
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
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+seat(p.getOwnerId())+"|"+seat(p.getControllerId()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));
        List<String> tokens=new ArrayList<>();for(Permanent c:game.getBattlefield().getAllActivePermanents())if(c.isToken()){assertEquals("Goblin Token",c.getName());assertTrue(c.getColor(game).isRed());assertEquals(1,c.getColor(game).getColorCount());assertTrue(c.hasSubtype(SubType.GOBLIN,game));assertEquals(1,c.getPower().getValue());assertEquals(1,c.getToughness().getValue());tokens.add(label(c.getId(),game));}Collections.sort(tokens);r.add("tokens",new Gson().toJsonTree(tokens));return r;
    }

    private void capture(Game game){
        if(name==null||finished!=null||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;mapObjects(game);Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject s:game.getStack())now.add(s.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell&&seen.add(game.getStack().peek().getId()))casts.add(projection(game));
        for(mage.game.stack.StackObject item:game.getStack())if(item instanceof mage.game.stack.StackAbility&&!((mage.game.stack.StackAbility)item).isTriggeredAbility()&&seen.add(item.getId()))activations.add(projection(game));
        previous=now;
        boolean manaDone=!name.contains("Mana")||game.getBattlefield().getAllActivePermanents().stream().noneMatch(p->p.getName().equals("Lotus Petal"));
        if(casts.size()==expectedCasts&&activations.size()==expectedActivations&&now.isEmpty()&&manaDone)finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("pashalikCastThenSacrifice","73dc0779487fbb353d06b31ca844bebed7fd51e488dbba59bca51c26bba3bd9c");
        hashes.put("pashalikCounterActivation","814ef0b9a586d14e0c366f9346185b52de102dfb1b5522459832f1af10155fd8");
        hashes.put("pashalikCounterDeath","b1f2a59a4a1566ba3980b3d242b4b678ef3ca598135088758b91d2b73539ca8b");
        hashes.put("pashalikNamedActivationDisabled","6cf3d7033fa14306feb37fa4fed556b44147bccdcc1c81421a56eeda88d6a94a");
        hashes.put("pashalikNonGoblinDies","7c640fae3164dc0eb066a9152cac67186dd0d60cc46946c0d6bac961a51b47cb");
        hashes.put("pashalikOpponentGoblinDies","32334d91b740ed51c21f6f79937d1526aaf0386ae1cb29e9f76c3be9b3d02874");
        hashes.put("pashalikOverlap","3154b398a02a15405e6357d2127983fb2f45df0ffb093c3a803f5b3e5a918764");
        hashes.put("pashalikSelf","18302a29461e36cf932a8875fae827a7f5aee98c1f693d42ba8762f0d2cab5fe");
        hashes.put("pashalikSelfLeyline","02542cba6899b13298d48cb52d03b95218c9d5294851fc171ea2cdf5c5988787");
        hashes.put("pashalikSelfRip","e129f5ac3bbf17f8c7b3afa7f5771b931f0fab6c07f98b5bb70fd453f7248984");
        hashes.put("pashalikSourceDies","577e1753198039ca47e580843ff3f0423ddd54310689caf2bbcf1bed802fa6b5");
        hashes.put("pashalikToken","2092e46aecba3e7d408895e5548a1a9f5b0990e5826163d8c4dc0464db44132c");
        hashes.put("pashalikTokenLeyline","f0a8f6f1e1a1b78d28766713469bfaa6329ac10be86ca64761dad9f4661d0af4");
        hashes.put("pashalikTokenRip","617cf8c3aad93acf6ef1c3dc7beb7ca45bd616af8224c79b6901bc4ebc73e54c");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        List<JsonObject> library=new ArrayList<>();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")){library.add(o);continue;}if(!o.get("card").getAsString().equals("Goblin Token"))addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        Collections.reverse(library);for(JsonObject o:library)addCard(Zone.LIBRARY,o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        PhaseStep phase=PhaseStep.PRECOMBAT_MAIN;int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();TestPlayer actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){if(++passes==2){waitStackResolved(1,phase,true);passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("ChooseReplacement")){plannedReplacements.add(d);continue;}
            if(a.has("Resolve")){setChoice(actor,a.getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("NameCard").get("name").getAsString());continue;}
            if(a.has("ChooseTriggerTarget")){plannedTargets.add(d);continue;}
            if(a.has("ActivateSacrifice")){plannedSacrifices.add(d);activateAbility(1,phase,actor,"{3}{R}, Sacrifice a Goblin:");expectedActivations++;continue;}
            if(a.has("Cast")||a.has("CastReplicate"))plannedTargets.add(d);
            if(a.has("TapLand")){
                JsonObject spec=a.getAsJsonObject("TapLand");String card=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(spec.get("source").getAsInt()-1).getAsJsonObject().get("card").getAsString();
                if(card.equals("Lotus Petal")){activateAbility(1,phase,actor,"{T}, Sacrifice");setChoice(actor,"Blue");}
                else {String mana=spec.get("mana").getAsString();String symbol=mana.equals("White")?"W":mana.equals("Blue")?"U":mana.equals("Black")?"B":"R";activateAbility(1,phase,actor,"{T}: Add {"+symbol+"}");}
            }else{
                String kind=a.has("CastReplicate")?"CastReplicate":a.has("Cast")?"Cast":a.has("CastCreature")?"CastCreature":"CastSpell";String card=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(a.getAsJsonObject(kind).get("spell").getAsInt()-1).getAsJsonObject().get("card").getAsString();castSpell(1,phase,actor,card);expectedCasts++;
            }
        }
        if(name.equals("pashalikNamedActivationDisabled"))checkPlayableAbility("Flute stops Pashalik activation",1,phase,one,"{3}{R}, Sacrifice a Goblin:",false);
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();assertNotNull("Missing final priority state",finished);assertEquals(expectedCasts,casts.size());assertEquals(plannedTargets.size(),targetCalls);assertEquals(plannedReplacements.size(),replacementCalls);assertEquals(plannedSacrifices.size(),sacrificeCalls);assertEquals(expectedActivations,activations.size());assertEquals(name.equals("pashalikNamedActivationDisabled")?1:0,nameChoices.size());
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("casts",casts);result.add("activations",activations);result.add("sacrifices",sacrifices);result.add("name_choices",nameChoices);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",currentGame.hasEnded()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("discard_calls",discards);diagnostics.add("initial_libraries",initialLibraries);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
