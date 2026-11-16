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

/** Project-owned decisions; native card effects, replacement, activation and casting. */
public class MagicAiDauthiBoundaryAdapterTest extends AITest {
    private int emptyChoices;private String name;private Player one,two;private Game game;private Card chosenCard;
    private final JsonArray anchors=new JsonArray();private final Set<String> anchored=new HashSet<>();
    private final List<Card> initial=new ArrayList<>();
    private final JsonArray targets=new JsonArray(),choices=new JsonArray(),choiceRanges=new JsonArray();
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.getFileName().toString().startsWith("dauthi")&&f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).toArray(Object[][]::new);}
    }
    private String seat(Player p){assertTrue(p==one||p==two);return p==one?"One":"Two";}
    private String label(GameEntity e){return e instanceof Player?"Player:"+seat((Player)e):((Card)e).getName()+"|"+seat(((Card)e).getOwner());}
    private String label(SpellAbility s){return s.getHostCard().getName()+"|"+seat(s.getActivatingPlayer())+"|"+(s.isSpell()?"spell":"ability");}
    private List<SpellAbility> stack(){List<SpellAbility> r=new ArrayList<>();for(forge.game.spellability.SpellAbilityStackInstance s:game.getStack())r.add(s.getSpellAbility());return r;}
    private Card object(int id){assertTrue(id>0&&id<=initial.size());return initial.get(id-1);}
    private void settle(){game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
    private void advance(){
        PhaseType next;switch(game.getPhaseHandler().getPhase()){
            case MAIN1:next=PhaseType.COMBAT_BEGIN;break;
            case COMBAT_BEGIN:next=PhaseType.COMBAT_DECLARE_ATTACKERS;break;
            case COMBAT_DECLARE_ATTACKERS:next=PhaseType.COMBAT_END;break;
            case COMBAT_END:next=PhaseType.MAIN2;break;
            case MAIN2:next=PhaseType.END_OF_TURN;break;
            case END_OF_TURN:assertTrue(game.getPhaseHandler().devAdvanceThroughTurnEnd(PhaseType.UPKEEP,()->assertTrue(game.getStack().isEmpty())));settle();return;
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
        List<String> owners=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))owners.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));
        List<String> tokens=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))if(c.isToken()){assertEquals(c.getName(),"Goblin Token");assertTrue(c.getColor().isMonoColor()&&c.getColor().hasRed());assertTrue(c.getType().hasCreatureType("Goblin"));assertEquals(c.getNetPower(),1);assertEquals(c.getNetToughness(),1);tokens.add(label(c));}Collections.sort(tokens);r.add("tokens",new Gson().toJsonTree(tokens));
        List<String> counters=new ArrayList<>(),permissions=new ArrayList<>(),stackOwners=new ArrayList<>();
        for(Card c:game.getCardsInGame()) {int count=c.getCounters(CounterType.getType("VOID"));if(count>0)counters.add(label(c)+"|"+c.getZone().getZoneType().name()+"|"+count);}
        for(Card c:game.getCardsIn(ZoneType.Exile))for(Player actor:Arrays.asList(one,two))for(CardPlayOption option:c.mayPlay(actor)) {
            assertEquals(option.getPayManaCost(),CardPlayOption.PayManaCost.NO);permissions.add(label(c)+"|"+seat(actor));
        }
        for(SpellAbility item:stack())if(item.isSpell())stackOwners.add(item.getHostCard().getName()+"|"+seat(item.getHostCard().getOwner())+"|"+seat(item.getActivatingPlayer()));
        Collections.sort(counters);Collections.sort(permissions);Collections.sort(stackOwners);
        r.add("void_counters",new Gson().toJsonTree(counters));r.add("permissions",new Gson().toJsonTree(permissions));r.add("spell_owners",new Gson().toJsonTree(stackOwners));
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getPhaseHandler().getTurn());turn.addProperty("active",seat(game.getPhaseHandler().getPlayerTurn()));turn.addProperty("step",step());r.add("turn",turn);return r;
    }


    private String step(){PhaseType p=game.getPhaseHandler().getPhase();return p==PhaseType.MAIN2?"PostcombatMain":p==PhaseType.UPKEEP?"Upkeep":p==PhaseType.END_OF_TURN?"End":p==PhaseType.MAIN1?"PrecombatMain":p.toString();}
    private void anchor(){String phase=step();if(Arrays.asList("PrecombatMain","PostcombatMain","End","Upkeep").contains(phase)&&anchored.add(game.getPhaseHandler().getTurn()+"|"+phase))anchors.add(projection());}
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("dauthiBoundaryEmpty","d7dbdb547613a3b03f8f4c19412231c1974c76bfb00676e1aaef285976aa4a00");
        hashes.put("dauthiBoundaryExpires","312c53d6ab3f105bee6aeb74adb0991f783522d59a25a0100422d495df904fd8");
        hashes.put("dauthiBoundaryReexiled","de21dbc6bd155270d60487505b79f6eae99dc360c70f20da9b806b211153bfdb");
        hashes.put("dauthiBoundaryStifled","24b04513d30b8525563c0b4a6ffe6a3a2c404495efbbd7cdbf5c31e971f992a3");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        initial.clear();chosenCard=null;emptyChoices=0;anchored.clear();while(anchors.size()>0)anchors.remove(0);while(targets.size()>0)targets.remove(0);while(choices.size()>0)choices.remove(0);while(choiceRanges.size()>0)choiceRanges.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();initial.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        // Setup permanents predate the fixture turn; later entries retain native sickness.
        for(Card card:initial)if(card.isInZone(ZoneType.Battlefield))card.setSickness(false);
        assertEquals(one.getCardsIn(ZoneType.Library).size(),name.equals("dauthiBoundaryExpires")?1:0);assertEquals(two.getCardsIn(ZoneType.Library).size(),name.equals("dauthiBoundaryExpires")?1:0);
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public void declareAttackers(Player attacker,forge.game.combat.Combat combat){assertTrue(combat.getAttackers().isEmpty());}
            @Override public CardCollectionView chooseCardsForEffect(CardCollectionView candidates,SpellAbility sa,String title,int min,int max,boolean optional,Map<String,Object> params){
                assertEquals(sa.getHostCard().getName(),"Dauthi Voidwalker");assertFalse(sa.usesTargeting());
                List<String> names=new ArrayList<>();for(Card c:candidates)names.add(label(c));Collections.sort(names);
                CardCollectionView selected=super.chooseCardsForEffect(candidates,sa,title,min,max,optional,params);if(candidates.isEmpty()){emptyChoices++;assertTrue(selected.isEmpty());assertEquals(min,1);assertEquals(max,1);assertFalse(optional);return selected;}assertEquals(selected.size(),1);chosenCard=selected.getFirst();assertTrue(candidates.contains(chosenCard));
                JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.add("candidates",new Gson().toJsonTree(names));row.addProperty("selected",label(chosenCard));choices.add(row);
                JsonObject range=new JsonObject();range.addProperty("minimum",min);range.addProperty("maximum",max);range.addProperty("optional",optional);choiceRanges.add(range);return selected;
            }
        });
        anchor();JsonObject initialState=projection();JsonArray casts=new JsonArray(),resolutions=new JsonArray(),activations=new JsonArray();int passes=0;
        for(JsonElement raw:scenario.getAsJsonArray("decisions")) {
            JsonObject d=raw.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement action=d.get("action");
            if(action.isJsonPrimitive()){assertEquals(action.getAsString(),"Pass");if(++passes==2){if(game.getStack().isEmpty()){advance();anchor();}else{game.getStack().resolveStack();settle();resolutions.add(projection());}passes=0;}continue;}
            passes=0;JsonObject a=action.getAsJsonObject();
            if(a.has("DeclareAttackers")){assertEquals(a.getAsJsonObject("DeclareAttackers").getAsJsonArray("attackers").size(),0);assertTrue(game.getPhaseHandler().is(PhaseType.COMBAT_DECLARE_ATTACKERS));continue;}
            if(a.has("Resolve")){assertTrue(a.getAsJsonObject("Resolve").getAsJsonObject("choice").has("ExilePlayPermission"));assertNotNull(chosenCard);continue;}
            if(a.has("TapLand")){Card card=object(a.getAsJsonObject("TapLand").get("source").getAsInt());SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));settle();continue;}
            if(a.has("ActivateSacrifice")){
                JsonObject spec=a.getAsJsonObject("ActivateSacrifice");assertEquals(spec.get("source"),spec.get("sacrifice"));Card source=object(spec.get("source").getAsInt());
                SpellAbility sa=source.getSpellAbilities().stream().filter(s->!s.isSpell()&&!s.isTrigger()&&!s.isManaAbility()&&s.getPayCosts()!=null&&s.getPayCosts().getCostParts().stream().anyMatch(c->c instanceof forge.game.cost.CostSacrifice)).findFirst().orElseThrow();
                sa.setActivatingPlayer(actor);assertFalse(sa.usesTargeting());assertTrue(sa.canPlay(),"source activation is legal");assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{}),"native activation costs paid");settle();activations.add(projection());continue;
            }
            String kind=a.has("Cast")?"Cast":a.has("CastCreature")?"CastCreature":"CastSpell";JsonObject spec=a.getAsJsonObject(kind);int id=spec.get("spell").getAsInt();
            Card card=id<=initial.size()?object(id):chosenCard;assertNotNull(card);SpellAbility base=card.getFirstSpellAbility();base.setActivatingPlayer(actor);
            SpellAbility sa=base;
            if(card.isInZone(ZoneType.Exile)){
                List<SpellAbility> options=forge.game.GameActionUtil.getAlternativeCosts(base,actor,false).stream().filter(s->s.getMayPlayOption()!=null&&s.getMayPlayOption().getPayManaCost()==CardPlayOption.PayManaCost.NO).collect(java.util.stream.Collectors.toList());
                assertEquals(options.size(),1);sa=options.get(0);
            }
            assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
            final GameEntity target;final SpellAbility stackTarget;
            if(!spec.has("target")){target=null;stackTarget=null;}
            else {JsonObject t=spec.getAsJsonObject("target");if(t.has("Player")){target=t.get("Player").getAsString().equals("One")?one:two;stackTarget=null;}
                else if(t.get("Object").getAsInt()<=initial.size()){target=object(t.get("Object").getAsInt());stackTarget=null;}
                else if(card.getName().equals("Swords to Plowshares")){target=game.getCardsIn(ZoneType.Battlefield).stream().filter(c->c.getName().equals("Balduvian Bears")).findFirst().orElseThrow();stackTarget=null;}else {assertEquals(card.getName(),"Stifle");target=null;stackTarget=stack().stream().filter(s->!s.isSpell()).findFirst().orElseThrow();}}
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{
                if(target!=null||stackTarget!=null){List<String> candidates=new ArrayList<>();
                    if(stackTarget!=null){for(SpellAbility option:stack())if(playing.canTargetSpellAbility(option))candidates.add(label(option));}
                    else for(GameEntity option:playing.getTargetRestrictions().getAllCandidates(playing))candidates.add(label(option));
                    Collections.sort(candidates);JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.addProperty("source",card.getName());row.add("candidates",new Gson().toJsonTree(candidates));row.addProperty("selected",stackTarget!=null?label(stackTarget):label(target));targets.add(row);
                    playing.resetTargets();if(stackTarget!=null)playing.getTargets().add(stackTarget);else playing.getTargets().add(target);assertTrue(game.getStack().hasLegalTargeting(playing));
                }
            }));settle();casts.add(projection());
        }
        assertTrue(game.getStack().isEmpty());assertEquals(choices.size(),name.equals("dauthiBoundaryExpires")||name.equals("dauthiBoundaryReexiled")?1:0);
        JsonObject result=projection();result.addProperty("scenario",name);result.add("initial",initialState);result.add("phase_anchors",anchors);result.add("casts",casts);result.add("activations",activations);result.add("resolutions",resolutions);result.add("targets",targets);result.add("choices",choices);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("choice_ranges",choiceRanges);diagnostics.addProperty("empty_choice_callbacks",emptyChoices);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
