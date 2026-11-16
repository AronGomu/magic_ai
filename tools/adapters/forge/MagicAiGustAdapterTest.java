package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.card.*;
import forge.game.phase.PhaseType;
import forge.game.player.*;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Scripted decisions only. Native card definitions and replacement handling are unchanged. */
public class MagicAiGustAdapterTest extends AITest {
    private String name;private Player one,two;private Game game;
    private final List<Card> initial=new ArrayList<>();
    private final List<JsonObject> plannedReplacements=new ArrayList<>();
    private final JsonArray targets=new JsonArray(),replacements=new JsonArray(),discards=new JsonArray();
    private int replacementCalls,triggerCalls;
    private final List<JsonObject> plannedTriggers=new ArrayList<>();
    private final JsonArray sacrifices=new JsonArray(),nameChoices=new JsonArray();


    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.getFileName().toString().startsWith("gust")&&f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).toArray(Object[][]::new);}
    }
    private String seat(Player p){return p==one?"One":"Two";}
    private String label(GameEntity e){return e instanceof Player?"Player:"+seat((Player)e):((Card)e).getName()+"|"+seat(((Card)e).getOwner());}
    private String label(SpellAbility s){return s.getHostCard().getName()+"|"+seat(s.getActivatingPlayer())+"|"+(s.isSpell()?"spell":s.isTrigger()?"trigger":"ability");}
    private List<SpellAbility> stack(){List<SpellAbility> result=new ArrayList<>();for(forge.game.spellability.SpellAbilityStackInstance i:game.getStack())result.add(i.getSpellAbility());return result;}
    private Card object(int id){assertTrue(id>0&&id<=initial.size(),"Unknown fixture object "+id);return initial.get(id-1); }
    private List<String> names(Iterable<Card> cards){List<String> r=new ArrayList<>();for(Card c:cards)r.add(c.getName());Collections.sort(r);return r;}
    private JsonObject projection(){
        JsonObject r=new JsonObject();JsonArray players=new JsonArray(),mana=new JsonArray();
        for(Player p:Arrays.asList(one,two)){
            JsonObject v=new JsonObject();v.addProperty("life",p.getLife());
            for(ZoneType zone:Arrays.asList(ZoneType.Hand,ZoneType.Graveyard,ZoneType.Exile)){
                List<String> names=new ArrayList<>();for(Card c:p.getCardsIn(zone))names.add(c.getName());Collections.sort(names);v.add(zone.name().toLowerCase(Locale.ROOT),new Gson().toJsonTree(names));
            }
            List<String> battlefield=new ArrayList<>(),creatures=new ArrayList<>();
            for(Card c:p.getCardsIn(ZoneType.Battlefield)){battlefield.add(c.getName()+"|"+c.isTapped());if(c.isCreature())creatures.add(c.getName()+"|"+c.getNetPower()+"|"+c.getNetToughness()+"|"+c.getDamage());}
            Collections.sort(battlefield);Collections.sort(creatures);v.add("battlefield",new Gson().toJsonTree(battlefield));v.add("creatures",new Gson().toJsonTree(creatures));players.add(v);
            int[] pool=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;pool[i]++;}mana.add(new Gson().toJsonTree(pool));
        }
        r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());List<String> stackLabels=new ArrayList<>();for(SpellAbility sa:stack())stackLabels.add(label(sa));r.add("stack",new Gson().toJsonTree(stackLabels));
        List<String> owners=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))owners.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));
        List<String> tokens=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))if(c.isToken()){assertEquals(c.getName(),"Goblin Token");assertTrue(c.getColor().isMonoColor()&&c.getColor().hasRed());assertTrue(c.getType().hasCreatureType("Goblin"));assertEquals(c.getNetPower(),1);assertEquals(c.getNetToughness(),1);tokens.add(label(c));}Collections.sort(tokens);r.add("tokens",new Gson().toJsonTree(tokens));return r;
    }

    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("gustCountered","05302a2463618f34c5dd9b8b9357948f557fddf6e2f47651195c2be37d92e8ba");
        hashes.put("gustCreatureLeaves","998496c436ffff392adb7702cf8bddee585b35a6778153a16ed9edf66cbd3dd4");
        hashes.put("gustDeath","10df87116314326f54ddf0c33e8ebfd82d6b82fd82fd30fb40423dc9c27a22b0");
        hashes.put("gustEmpty","0fa758b9928ef0068e0a85a1aeaddb8ca5427a2e821910ad073e1fe98c0931ca");
        hashes.put("gustGreenWhite","0fe3db64466acdc83f30d585c2376f03098623b99c5e1d1279576a03eb8467d4");
        hashes.put("gustIndestructible","c651713cc6650e34c111219df2d5dbe7c90dc1dee8e9080276b02eb0655a0dfd");
        hashes.put("gustMixed","37887deba51b42635458ce0f0ebb1e69aa5510e36509382cb862b69f1ea109da");
        hashes.put("gustOpposingGuardian","aa8137d2b6c4f0ebb39bff5029bea3ca00f31a706085402f5ad81fc0ec6d47e4");
        hashes.put("gustOverlap","d938d11f52abce26cb72940ca37817677de619a7dacf2c337a237d21631cdeeb");
        hashes.put("gustRip","0e9916e31067ca7592ffe7d530739f05c098bc3f1e1c7aa1204b92e2abab4d4e");
        hashes.put("gustStatic","4ddc1149a7260aba21a67a37e8bd1063d0dc66443048c126ddbd51b3c8d6c987");
        hashes.put("gustStifledDeath","d8a11d7439a65464fb776771972a414d3d90553b11a36f6952f672f095e7adf3");
        hashes.put("gustTwoGuardians","ff479bf75a120266dff2c51027c586291aed628e4ad3db49938bffe317f1690f");
        hashes.put("gustWhite","0a7a49e6cc5f040b316e192a4679e04dd14168dbde59f2714077aca8e9ba5d63");
        hashes.put("gustWhiteGreen","4fb1b271f658a77ae89c2985ab6c9832edfc3d6e9ed3981757a4a326f6f2547b");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        initial.clear();plannedReplacements.clear();plannedTriggers.clear();replacementCalls=0;triggerCalls=0;while(sacrifices.size()>0)sacrifices.remove(0);while(nameChoices.size()>0)nameChoices.remove(0);while(targets.size()>0)targets.remove(0);while(replacements.size()>0)replacements.remove(0);while(discards.size()>0)discards.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();initial.add(o.get("card").getAsString().equals("Goblin Token")?addToken("r_1_1_goblin",o.get("owner").getAsString().equals("One")?one:two):addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        JsonArray initialLibraries=new JsonArray();for(Player actor:Arrays.asList(one,two)){List<String> expected=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")&&o.get("owner").getAsString().equals(seat(actor)))expected.add(o.get("card").getAsString());}List<String> actual=new ArrayList<>();for(Card c:actor.getCardsIn(ZoneType.Library))actual.add(c.getName());assertEquals(actual,expected);initialLibraries.add(new Gson().toJsonTree(actual));}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("ChooseReplacement"))plannedReplacements.add(d);if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("ChooseTriggerTarget"))plannedTriggers.add(d);}
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){


            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){for(SpellAbility sa:abilities){
                assertEquals(sa.getHostCard().getName(),"Guardian Automaton");assertFalse(sa.usesTargeting());
                assertTrue(ComputerUtil.playStack(sa,actor,game));
            }}

            @Override public forge.game.replacement.ReplacementEffect chooseSingleReplacementEffect(List<forge.game.replacement.ReplacementEffect> options){
                List<String> candidates=new ArrayList<>();for(forge.game.replacement.ReplacementEffect effect:options){assertTrue(effect.getHostCard().getName().equals("Rest in Peace")||effect.getHostCard().getName().equals("Leyline of the Void")||effect.getHostCard().getName().equals("Disruptor Flute"));candidates.add(label(effect.getHostCard()));}Collections.sort(candidates);
                forge.game.replacement.ReplacementEffect selected=options.get(0);
                if(options.size()>1){assertEquals(options.size(),2);JsonObject d=plannedReplacements.get(replacementCalls++);assertEquals(d.get("actor").getAsString(),seat(actor));Card wanted=object(d.getAsJsonObject("action").getAsJsonObject("ChooseReplacement").getAsJsonObject("effect").get("source").getAsInt());selected=options.stream().filter(e->e.getHostCard().equals(wanted)).findFirst().orElseThrow();}
                JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",label(selected.getHostCard()));replacements.add(r);return selected;
            }

        });
        JsonArray casts=new JsonArray(),resolutions=new JsonArray(),activations=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){assertFalse(game.getStack().isEmpty());game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();resolutions.add(projection());passes=0;}continue;}
            passes=0;JsonObject action=raw.getAsJsonObject();if(action.has("ChooseReplacement")||action.has("Resolve")||action.has("ChooseTriggerTarget"))continue;
            if(action.has("TapLand")){Card card=object(action.getAsJsonObject("TapLand").get("source").getAsInt());SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));game.getAction().checkStateEffects(false,new HashSet<>());continue;}
            String kind=action.has("CastReplicate")?"CastReplicate":action.has("Cast")?"Cast":action.has("CastCreature")?"CastCreature":"CastSpell";JsonObject spec=action.getAsJsonObject(kind);Card card=object(spec.get("spell").getAsInt());SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
            final GameEntity target;final SpellAbility stackTarget;
            if(!spec.has("target")){target=null;stackTarget=null;}
            else {JsonObject t=spec.getAsJsonObject("target");if(t.has("Player")){target=t.get("Player").getAsString().equals("One")?one:two;stackTarget=null;}
                else if(t.get("Object").getAsInt()<=initial.size()){target=object(t.get("Object").getAsInt());stackTarget=null;}
                else if(card.getName().equals("Lightning Bolt")){throw new AssertionError("Unexpected dynamic Bolt target");}
                else {target=null;String wanted=card.getName().equals("Counterspell")?"Fracturing Gust|One|spell":"Guardian Automaton|One|trigger";stackTarget=stack().stream().filter(s->label(s).equals(wanted)).findFirst().orElseThrow();}}
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{
                if(target!=null||stackTarget!=null){List<String> candidates=new ArrayList<>();
                    if(stackTarget!=null){for(SpellAbility option:stack())if(playing.canTargetSpellAbility(option))candidates.add(label(option));}
                    else {for(GameEntity option:playing.getTargetRestrictions().getAllCandidates(playing))candidates.add(label(option));}
                    Collections.sort(candidates);JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("source",card.getName());r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",stackTarget!=null?label(stackTarget):label(target));targets.add(r);
                    playing.resetTargets();if(stackTarget!=null)playing.getTargets().add(stackTarget);else playing.getTargets().add(target);assertTrue(game.getStack().hasLegalTargeting(playing));
                }
            }));game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();casts.add(projection());
        }
        assertEquals(replacementCalls,plannedReplacements.size());assertEquals(triggerCalls,plannedTriggers.size());assertTrue(game.getStack().isEmpty());
        assertEquals(nameChoices.size(),0);
        JsonObject result=projection();result.addProperty("scenario",name);result.add("casts",casts);result.add("activations",activations);result.add("sacrifices",sacrifices);result.add("name_choices",nameChoices);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("discard_calls",discards);diagnostics.add("initial_libraries",initialLibraries);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
