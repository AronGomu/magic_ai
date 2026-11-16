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

/** Native card definitions, resolution conditions, optional prompts and replacements. */
public class MagicAiRadiationAdapterTest extends AITest {
    private String name;private Player one,two;private Game game;
    private final List<Card> initial=new ArrayList<>();private final List<JsonObject> plannedChoices=new ArrayList<>();private int choiceIndex;private final JsonArray targets=new JsonArray(),triggers=new JsonArray(),anchors=new JsonArray();private final Set<Integer> seenTriggers=new HashSet<>();private final Set<String> anchored=new HashSet<>();
    private final JsonArray choices=new JsonArray(),replacements=new JsonArray();
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).toArray(Object[][]::new);}
    }
    private String seat(Player p){return p==one?"One":"Two";}
    private String label(GameEntity e){return e instanceof Player?"Player:"+seat((Player)e):((Card)e).getName()+"|"+seat(((Card)e).getOwner());}
    private String label(SpellAbility s){return s.getHostCard().getName()+"|"+seat(s.getActivatingPlayer())+"|"+(s.isSpell()?"spell":"trigger");}
    private List<SpellAbility> stack(){List<SpellAbility> result=new ArrayList<>();for(forge.game.spellability.SpellAbilityStackInstance i:game.getStack())result.add(i.getSpellAbility());return result;}
    private Card object(int id){return initial.get(id-1);}
    private List<String> names(Iterable<Card> cards){List<String> r=new ArrayList<>();for(Card c:cards)r.add(c.getName());Collections.sort(r);return r;}
    private void settle(){game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
    private void advance(){
        PhaseType next;switch(game.getPhaseHandler().getPhase()){
            case MAIN1:next=PhaseType.COMBAT_BEGIN;break;
            case COMBAT_BEGIN:next=PhaseType.COMBAT_DECLARE_ATTACKERS;break;
            case COMBAT_DECLARE_ATTACKERS:next=PhaseType.COMBAT_DECLARE_BLOCKERS;break;
            case COMBAT_DECLARE_BLOCKERS:next=PhaseType.COMBAT_DAMAGE;break;
            case COMBAT_DAMAGE:next=PhaseType.COMBAT_END;break;
            case COMBAT_END:next=PhaseType.MAIN2;break;
            case MAIN2:next=PhaseType.END_OF_TURN;break;
            case END_OF_TURN:assertTrue(game.getPhaseHandler().devAdvanceThroughTurnEnd(PhaseType.UPKEEP,()->assertTrue(game.getStack().isEmpty())));settle();return;
            case UPKEEP:next=PhaseType.DRAW;break;
            case DRAW:next=PhaseType.MAIN1;break;
            default:throw new AssertionError("unexpected phase");
        }assertTrue(game.getPhaseHandler().devAdvanceToPhase(next));settle();
    }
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
        List<String> owners=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))owners.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));List<String> counters=new ArrayList<>();for(Card c:game.getCardsInGame()){int n=c.getCounters(CounterType.getType("VOID"));if(n>0)counters.add(label(c)+"|"+c.getZone().getZoneType().name()+"|"+n);}Collections.sort(counters);r.add("void_counters",new Gson().toJsonTree(counters));
        r.add("rad_counters",new Gson().toJsonTree(new int[]{one.getCounters(CounterEnumType.RAD),two.getCounters(CounterEnumType.RAD)}));
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getPhaseHandler().getTurn());turn.addProperty("active",seat(game.getPhaseHandler().getPlayerTurn()));turn.addProperty("step",step());r.add("turn",turn);return r;
    }


    private String step(){switch(game.getPhaseHandler().getPhase()){
        case MAIN1:return "PrecombatMain";case COMBAT_BEGIN:return "BeginningCombat";case COMBAT_DECLARE_ATTACKERS:return "DeclareAttackers";case COMBAT_DECLARE_BLOCKERS:return "DeclareBlockers";case COMBAT_DAMAGE:return "CombatDamage";case COMBAT_END:return "EndCombat";case MAIN2:return "PostcombatMain";case END_OF_TURN:return "End";case UPKEEP:return "Upkeep";case DRAW:return "Draw";default:throw new AssertionError(game.getPhaseHandler().getPhase());
    }}
    private void capture(){
        String phase=step();if(Arrays.asList("PrecombatMain","BeginningCombat","EndCombat","End","Upkeep","Draw").contains(phase)&&anchored.add(game.getPhaseHandler().getTurn()+"|"+phase))anchors.add(projection());
        boolean fresh=false;for(SpellAbility item:stack())if(!item.isSpell()&&seenTriggers.add(item.getId()))fresh=true;
        if(fresh)triggers.add(projection());
    }
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("glowingRadiation","3c6df2846b5bddb0e13eba707563f71daf9429a10bb927e4614941555888b2cc");
        hashes.put("radiationEmptyLibrary","6f94e74b500775410b26c1c968dbea85b9457fd818532e2ffd47ba6939e0c705");
        hashes.put("radiationExiled","e801528eba3004ba96b4b14315178653b24d69a63b81f7deb0bf0e70fbb62f1c");
        hashes.put("radiationNoGain","2bf637202afedf9526898642661e9c93f14ebccec097734c4be389c04db15f12");
        hashes.put("radiationShortLibrary","2440b6c1d2cf000dde2ebf0c59d53e1e006f4fc96005ec014751094ecb856dbe");
        hashes.put("radiationStifled","e4019abbd825757118085dceae8badb7ae7126cad4f2200c52691a4ac292682d");
        hashes.put("radroachDamage","e65ab031cfe44e78f4163e61be1047bf859a8f64c93105831f642ed2fa870e8d");
        hashes.put("radroachRadiation","33f276c8eb9fa1d64177258079746da276abf328174a52af9e45b7cc587756ae");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        seenTriggers.clear();anchored.clear();for(JsonArray array:Arrays.asList(targets,triggers,anchors))while(array.size()>0)array.remove(0);initial.clear();plannedChoices.clear();choiceIndex=0;while(choices.size()>0)choices.remove(0);while(replacements.size()>0)replacements.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();initial.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        for(Card card:initial)if(card.isInZone(ZoneType.Battlefield))card.setSickness(false);
        JsonArray initialLibraries=new JsonArray();for(Player actor:Arrays.asList(one,two)){List<String> expected=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")&&o.get("owner").getAsString().equals(seat(actor)))expected.add(o.get("card").getAsString());}List<String> actual=new ArrayList<>();for(Card c:actor.getCardsIn(ZoneType.Library))actual.add(c.getName());assertEquals(actual,expected);initialLibraries.add(new Gson().toJsonTree(actual));}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("Resolve"))plannedChoices.add(d);}
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public void declareAttackers(Player attacker,forge.game.combat.Combat combat){assertEquals(attacker,one);assertEquals(actor,one);assertTrue(forge.game.combat.CombatUtil.canAttack(object(1),two));combat.addAttacker(object(1),two);}
            @Override public void declareBlockers(Player defender,forge.game.combat.Combat combat){assertEquals(defender,two);assertEquals(actor,two);assertEquals(combat.getAttackers().size(),1);}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){
                for(SpellAbility sa:abilities)assertTrue(Arrays.asList("Glowing One","Infesting Radroach","Radiation","Witch Hunt").contains(sa.getHostCard().getName()));
                super.orderAndPlaySimultaneousSa(abilities);
            }
            @Override public boolean confirmTrigger(forge.game.trigger.WrappedAbility wrapper){assertTrue(wrapper.isMandatory());return super.confirmTrigger(wrapper);}
            @Override public forge.game.replacement.ReplacementEffect chooseSingleReplacementEffect(List<forge.game.replacement.ReplacementEffect> options){
                assertEquals(options.size(),1);forge.game.replacement.ReplacementEffect selected=options.get(0);assertTrue(Arrays.asList("Dauthi Voidwalker","Leyline of the Void").contains(selected.getHostCard().getName()));
                JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.add("candidates",new Gson().toJsonTree(Collections.singletonList(label(selected.getHostCard()))));row.addProperty("selected",label(selected.getHostCard()));replacements.add(row);return selected;
            }
        });
        capture();JsonObject initialState=projection();JsonArray casts=new JsonArray(),resolutions=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;game.getPhaseHandler().setPriority(actor);JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){if(game.getStack().isEmpty()){advance();capture();}else {game.getStack().resolveStack();settle();capture();resolutions.add(projection());}passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("OrderTriggers")||a.has("ChooseTriggerTarget"))continue;
            if(a.has("DeclareAttackers")){assertEquals(a.getAsJsonObject("DeclareAttackers").getAsJsonArray("attackers").size(),1);assertTrue(game.getPhaseHandler().is(PhaseType.COMBAT_DECLARE_ATTACKERS));assertEquals(game.getPhaseHandler().getCombat().getAttackers().size(),1);continue;}
            if(a.has("DeclareBlockers")){assertEquals(a.getAsJsonObject("DeclareBlockers").getAsJsonArray("blocks").size(),0);assertTrue(game.getPhaseHandler().is(PhaseType.COMBAT_DECLARE_BLOCKERS));continue;}
            if(a.has("AssignCombatDamage")){assertTrue(game.getPhaseHandler().is(PhaseType.COMBAT_DAMAGE));continue;}
            if(a.has("TapLand")){Card card=object(a.getAsJsonObject("TapLand").get("source").getAsInt());assertEquals(card.getName(),"Island");SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));settle();continue;}
            assertTrue(a.has("Cast"));Card card=object(a.getAsJsonObject("Cast").get("spell").getAsInt());assertEquals(card.getName(),"Stifle");SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
            final SpellAbility stackTarget=stack().stream().filter(item->label(item).equals("Radiation|Two|trigger")).findFirst().orElseThrow();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{
                List<String> candidates=new ArrayList<>();for(SpellAbility option:stack())if(playing.canTargetSpellAbility(option))candidates.add(label(option));Collections.sort(candidates);
                JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.addProperty("source",card.getName());row.add("candidates",new Gson().toJsonTree(candidates));row.addProperty("selected",label(stackTarget));targets.add(row);
                playing.resetTargets();playing.getTargets().add(stackTarget);assertTrue(game.getStack().hasLegalTargeting(playing));
            }));settle();capture();casts.add(projection());
        }
        assertTrue(game.getStack().isEmpty());assertEquals(casts.size(),name.equals("radiationStifled")?1:0);assertEquals(targets.size(),casts.size());assertEquals(choiceIndex,plannedChoices.size());
        JsonObject result=projection();result.addProperty("scenario",name);result.add("initial",initialState);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);result.add("triggers",triggers);result.add("phase_anchors",anchors);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("initial_libraries",initialLibraries);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
