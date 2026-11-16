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
public class MagicAiWitchPhaseAdapterTest extends AITest {
    private String name;private Player one,two;private Game game;
    private final List<Card> initial=new ArrayList<>();
    private final Set<String> anchored=new HashSet<>();
    private final Set<Integer> seenTriggers=new HashSet<>();
    private final JsonArray anchors=new JsonArray(),phaseTriggers=new JsonArray(),triggerTargets=new JsonArray();
    private final List<JsonObject> plannedReplacements=new ArrayList<>();
    private final JsonArray targets=new JsonArray(),replacements=new JsonArray(),discards=new JsonArray();
    private int replacementCalls,triggerCalls;
    private final List<JsonObject> plannedTriggers=new ArrayList<>();
    private final JsonArray sacrifices=new JsonArray(),nameChoices=new JsonArray();


    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.getFileName().toString().startsWith("witch")&&f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).toArray(Object[][]::new);}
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
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getPhaseHandler().getTurn());turn.addProperty("active",seat(game.getPhaseHandler().getPlayerTurn()));turn.addProperty("step",step());r.add("turn",turn);
        JsonArray stackTargets=new JsonArray();for(SpellAbility sa:stack()){
            JsonObject entry=new JsonObject();entry.addProperty("object",label(sa));List<String> selected=new ArrayList<>();
            for(GameEntity e:sa.getTargets().getTargetEntities())selected.add(label(e));for(SpellAbility t:sa.getTargets().getTargetSpells())selected.add(label(t));Collections.sort(selected);entry.add("targets",new Gson().toJsonTree(selected));stackTargets.add(entry);
        }r.add("stack_targets",stackTargets);
        r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());List<String> stackLabels=new ArrayList<>();for(SpellAbility sa:stack())stackLabels.add(label(sa));r.add("stack",new Gson().toJsonTree(stackLabels));
        List<String> owners=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))owners.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));
        List<String> tokens=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))if(c.isToken()){assertEquals(c.getName(),"Goblin Token");assertTrue(c.getColor().isMonoColor()&&c.getColor().hasRed());assertTrue(c.getType().hasCreatureType("Goblin"));assertEquals(c.getNetPower(),1);assertEquals(c.getNetToughness(),1);tokens.add(label(c));}Collections.sort(tokens);r.add("tokens",new Gson().toJsonTree(tokens));return r;
    }

    private String step(){
        PhaseType p=game.getPhaseHandler().getPhase();return p==PhaseType.MAIN1?"PrecombatMain":p==PhaseType.UPKEEP?"Upkeep":p==PhaseType.DRAW?"Draw":p==PhaseType.END_OF_TURN?"End":p.toString();
    }
    private void capture(){
        String phase=step();if(Arrays.asList("PrecombatMain","Upkeep","Draw","End").contains(phase)&&anchored.add(game.getPhaseHandler().getTurn()+"|"+phase))anchors.add(projection());
        for(SpellAbility sa:stack())if(sa.isTrigger()&&seenTriggers.add(sa.getId())){
            assertEquals(sa.getHostCard().getName(),"Witch Hunt");phaseTriggers.add(projection());
            JsonObject choice=new JsonObject();choice.addProperty("controller",seat(sa.getActivatingPlayer()));choice.add("turn",projection().get("turn"));
            List<String> candidates=new ArrayList<>(),selected=new ArrayList<>();boolean random=false;
            if(sa.usesTargeting()){
                random=sa.getTargetRestrictions().isRandomTarget();assertTrue(random);
                for(GameEntity e:sa.getTargetRestrictions().getAllCandidates(sa))candidates.add(label(e));
                for(GameEntity e:sa.getTargets().getTargetEntities())selected.add(label(e));
                assertEquals(candidates.size(),1);assertEquals(selected,candidates);assertTrue(game.getStack().hasLegalTargeting(sa));
            }
            Collections.sort(candidates);Collections.sort(selected);choice.addProperty("random",random);choice.add("candidates",new Gson().toJsonTree(candidates));choice.add("selected",new Gson().toJsonTree(selected));triggerTargets.add(choice);
        }
    }
    private void advance(){
        PhaseType next;
        switch(game.getPhaseHandler().getPhase()){
            case MAIN1:next=PhaseType.COMBAT_BEGIN;break;
            case COMBAT_BEGIN:next=PhaseType.COMBAT_DECLARE_ATTACKERS;break;
            case COMBAT_DECLARE_ATTACKERS:next=PhaseType.COMBAT_END;break;
            case COMBAT_END:next=PhaseType.MAIN2;break;
            case MAIN2:next=PhaseType.END_OF_TURN;break;
            case END_OF_TURN:assertTrue(game.getPhaseHandler().devAdvanceThroughTurnEnd(PhaseType.UPKEEP,()->assertTrue(game.getStack().isEmpty())));game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();return;
            case UPKEEP:next=PhaseType.DRAW;break;
            case DRAW:next=PhaseType.MAIN1;break;
            default:throw new AssertionError("Unexpected phase "+game.getPhaseHandler().getPhase());
        }
        assertTrue(game.getPhaseHandler().devAdvanceToPhase(next));game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
    }
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("witchCycle","112b317890a22e0f0fd0e61ad8be2a144448ae1379d8efb06dd614345bbdd9f1");
        hashes.put("witchDestroyedEnd","8d146e7a6761e0073ec3773b211ae0478647beac7921ab060fc93cda35a6844a");
        hashes.put("witchDestroyedUpkeep","13205937d83303ac911e66d119d75e94ad22e70040c647d24426cf5a7164d30a");
        hashes.put("witchStifledEnd","e118ee33b6b764512427a69375a8610701258bc00a57876f432ec6468e4d9add");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        initial.clear();plannedReplacements.clear();plannedTriggers.clear();replacementCalls=0;triggerCalls=0;while(sacrifices.size()>0)sacrifices.remove(0);while(nameChoices.size()>0)nameChoices.remove(0);while(targets.size()>0)targets.remove(0);while(replacements.size()>0)replacements.remove(0);while(discards.size()>0)discards.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();initial.add(o.get("card").getAsString().equals("Goblin Token")?addToken("r_1_1_goblin",o.get("owner").getAsString().equals("One")?one:two):addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        JsonArray initialLibraries=new JsonArray();for(Player actor:Arrays.asList(one,two)){List<String> expected=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")&&o.get("owner").getAsString().equals(seat(actor)))expected.add(o.get("card").getAsString());}List<String> actual=new ArrayList<>();for(Card c:actor.getCardsIn(ZoneType.Library))actual.add(c.getName());assertEquals(actual,expected);initialLibraries.add(new Gson().toJsonTree(actual));}
        anchored.clear();seenTriggers.clear();while(anchors.size()>0)anchors.remove(0);while(phaseTriggers.size()>0)phaseTriggers.remove(0);while(triggerTargets.size()>0)triggerTargets.remove(0);
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public void declareAttackers(Player attacker,forge.game.combat.Combat combat){assertTrue(combat.getAttackers().isEmpty());}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){
                for(SpellAbility sa:abilities)assertEquals(sa.getHostCard().getName(),"Witch Hunt");
                // Native mandatory-trigger preparation chooses its random opponent.
                super.orderAndPlaySimultaneousSa(abilities);
            }
        });
        capture();
        JsonArray casts=new JsonArray(),resolutions=new JsonArray(),activations=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){if(game.getStack().isEmpty()){advance();capture();}else{game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();capture();resolutions.add(projection());}passes=0;}continue;}
            passes=0;JsonObject action=raw.getAsJsonObject();if(action.has("DeclareAttackers")){assertEquals(action.getAsJsonObject("DeclareAttackers").getAsJsonArray("attackers").size(),0);assertTrue(game.getPhaseHandler().is(PhaseType.COMBAT_DECLARE_ATTACKERS));assertTrue(game.getPhaseHandler().getCombat().getAttackers().isEmpty());continue;}if(action.has("ChooseReplacement")||action.has("Resolve")||action.has("ChooseTriggerTarget"))continue;
            if(action.has("TapLand")){Card card=object(action.getAsJsonObject("TapLand").get("source").getAsInt());SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));game.getAction().checkStateEffects(false,new HashSet<>());continue;}
            String kind=action.has("CastReplicate")?"CastReplicate":action.has("Cast")?"Cast":action.has("CastCreature")?"CastCreature":"CastSpell";JsonObject spec=action.getAsJsonObject(kind);Card card=object(spec.get("spell").getAsInt());SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
            final GameEntity target;final SpellAbility stackTarget;
            if(!spec.has("target")){target=null;stackTarget=null;}
            else {JsonObject t=spec.getAsJsonObject("target");if(t.has("Player")){target=t.get("Player").getAsString().equals("One")?one:two;stackTarget=null;}
                else if(t.get("Object").getAsInt()<=initial.size()){target=object(t.get("Object").getAsInt());stackTarget=null;}
                else if(card.getName().equals("Lightning Bolt")){throw new AssertionError("Unexpected dynamic Bolt target");}
                else {target=null;String wanted=card.getName().equals("Counterspell")?"Fracturing Gust|One|spell":"Witch Hunt|One|trigger";stackTarget=stack().stream().filter(s->label(s).equals(wanted)).findFirst().orElseThrow();}}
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
        JsonObject result=projection();result.addProperty("scenario",name);result.add("phase_anchors",anchors);result.add("phase_triggers",phaseTriggers);result.add("casts",casts);result.add("activations",activations);result.add("sacrifices",sacrifices);result.add("name_choices",nameChoices);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("discard_calls",discards);diagnostics.add("initial_libraries",initialLibraries);diagnostics.add("trigger_targets",triggerTargets);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
