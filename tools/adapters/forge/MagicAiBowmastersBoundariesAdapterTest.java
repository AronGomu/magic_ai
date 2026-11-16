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
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Frozen player decisions only; native card definitions, damage, draws, amass,
 * target legality, trigger creation, zone changes and counters remain untouched. */
public class MagicAiBowmastersBoundariesAdapterTest extends AITest {
    private static final String BOW="Orcish Bowmasters", ARMY="Orc Army Token";
    private String name; private Player one,two; private Game game;
    private final List<Card> initial=new ArrayList<>();
    private final List<Card> tokens=new ArrayList<>();
    private final List<JsonObject> plannedTargets=new ArrayList<>();
    private int targetCalls,returnCalls;
    private final JsonArray targets=new JsonArray(),amass=new JsonArray(),returns=new JsonArray(),anchors=new JsonArray();
    private final Set<String> anchored=new HashSet<>();
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    private String seat(Player p){return p==one?"One":"Two";}
    private String label(GameEntity e){return e instanceof Player?"Player:"+seat((Player)e):((Card)e).getName()+"|"+seat(((Card)e).getOwner());}
    private void mapTokens(){
        for(Card c:game.getCardsIn(ZoneType.Battlefield))if(c.isToken()&&c.getName().equals(ARMY)&&!tokens.contains(c))tokens.add(c);
    }
    private Card object(int id){
        if(id<=initial.size())return initial.get(id-1);
        mapTokens();
        // These are explicit generated-token references in the frozen fixture decisions.
        if(name.equals("bowDamagedArmy")&&id==10)return tokens.get(0);
        if(name.equals("bowMultipleArmies")&&id==20)return tokens.get(1);
        throw new AssertionError("Unmapped fixture identity "+id);
    }
    private GameEntity chosen(JsonObject target){return target.has("Player")?(target.get("Player").getAsString().equals("One")?one:two):object(target.get("Object").getAsInt());}
    private JsonObject targetRequest(SpellAbility sa,Player actor,GameEntity selected){
        List<String> candidates=new ArrayList<>();for(GameEntity e:sa.getTargetRestrictions().getAllCandidates(sa))candidates.add(label(e));Collections.sort(candidates);
        assertTrue(sa.canTarget(selected));JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("source",sa.getHostCard().getName());r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",label(selected));return r;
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
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getPhaseHandler().getTurn());turn.addProperty("active",seat(game.getPhaseHandler().getPlayerTurn()));turn.addProperty("step",step());
        if(game.getPhaseHandler().is(PhaseType.DRAW))turn.add("draws_this_draw_step",new Gson().toJsonTree(new int[]{one.numDrawnThisDrawStep(),two.numDrawnThisDrawStep()}));
        r.add("turn",turn);r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>(),armies=new ArrayList<>();
        for(Card c:game.getCardsIn(ZoneType.Battlefield)){
            owners.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController()));
            if(c.getType().hasCreatureType("Army")){
                List<String> types=new ArrayList<>();for(String t:c.getType().getCreatureTypes())types.add(t);Collections.sort(types);
                assertTrue(c.isToken());assertTrue(c.getColor().isMonoColor());assertTrue(c.getColor().hasBlack());
                armies.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController())+"|"+c.getCounters(CounterEnumType.P1P1)+"|"+String.join(",",types));
            }
        }
        Collections.sort(owners);Collections.sort(armies);r.add("permanent_owners",new Gson().toJsonTree(owners));r.add("armies",new Gson().toJsonTree(armies));return r;
    }
    private String step(){
        PhaseType p=game.getPhaseHandler().getPhase();
        return p==PhaseType.MAIN1?"PrecombatMain":p==PhaseType.UPKEEP?"Upkeep":p==PhaseType.DRAW?"Draw":p.toString();
    }
    private void anchor(){
        PhaseType p=game.getPhaseHandler().getPhase();
        if(p!=PhaseType.MAIN1&&p!=PhaseType.UPKEEP&&p!=PhaseType.DRAW)return;
        String key=game.getPhaseHandler().getTurn()+"|"+step();if(anchored.add(key))anchors.add(projection());
    }
    private void advance(){
        PhaseType next;
        switch(game.getPhaseHandler().getPhase()){
            case MAIN1:next=PhaseType.COMBAT_BEGIN;break;
            case COMBAT_BEGIN:next=PhaseType.COMBAT_DECLARE_ATTACKERS;break;
            case COMBAT_DECLARE_ATTACKERS:next=PhaseType.COMBAT_END;break;
            case COMBAT_END:next=PhaseType.MAIN2;break;
            case MAIN2:next=PhaseType.END_OF_TURN;break;
            case END_OF_TURN:
                assertTrue(game.getPhaseHandler().devAdvanceThroughTurnEnd(PhaseType.UPKEEP,()->assertTrue(game.getStack().isEmpty())));return;
            case UPKEEP:next=PhaseType.DRAW;break;
            case DRAW:next=PhaseType.MAIN1;break;
            default:throw new AssertionError("Unexpected phase "+game.getPhaseHandler().getPhase());
        }
        assertTrue(game.getPhaseHandler().devAdvanceToPhase(next));game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
    }
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        name=input.getFileName().toString().replace(".json","");initial.clear();tokens.clear();plannedTargets.clear();targetCalls=0;returnCalls=0;
        anchored.clear();while(anchors.size()>0)anchors.remove(0);
        while(targets.size()>0)targets.remove(0);while(amass.size()>0)amass.remove(0);while(returns.size()>0)returns.remove(0);
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();Map<String,String> hashes=new HashMap<>();
        hashes.put("bowEntryAfterFirstDraw","0943ccf0a25aa835d904da57dcf3fa8b4cc5e4b943eb1750115612faec242f5a");
        hashes.put("bowFirstDrawExempt","dae75da510e5ae823524cda57afbef6c80ba6ccf3796c99c362627d60fdb2ad8");
        hashes.put("bowForeignDrawStep","8bed367fc147f6690ed1d387dc2d4b52006f3278f8cfe32344b1353a1e4205b4");
        hashes.put("bowOwnDrawStep","be9544b61031ce87a818f384a5c17195b70129fea3879ecfc1ad258347a9db69");
        hashes.put("bowRetainsZombieArmy","2a6a1209deec7cb963350c549e5462323651b63684449b724aaea5b7598c834c");
        hashes.put("bowUpkeepThenFirstDraw","7d000d24d360d5570fad3f85a67d78796f4bcf9b5f6b8ad45a67e8c284d064ce");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,scenario.getAsJsonObject("setup").get("active").getAsString().equals("One")?one:two);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=e.getAsJsonObject();initial.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));
        }
        for(JsonElement d:scenario.getAsJsonArray("decisions")){JsonElement a=d.getAsJsonObject().get("action");if(a.isJsonObject()&&a.getAsJsonObject().has("ChooseTriggerTarget"))plannedTargets.add(d.getAsJsonObject());}
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public void declareAttackers(Player attacker,forge.game.combat.Combat combat){assertTrue(combat.getAttackers().isEmpty());}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){
                for(SpellAbility sa:abilities){
                    if(sa.getHostCard().getName().equals("Lazotep Reaver")){assertFalse(sa.usesTargeting());assertTrue(ComputerUtil.playStack(sa,actor,game));continue;}
                    assertTrue(sa.getHostCard().getName().equals(BOW)||sa.getHostCard().getName().equals("Gilded Drake"));
                    assertTrue(targetCalls<plannedTargets.size());JsonObject planned=plannedTargets.get(targetCalls++);assertEquals(planned.get("actor").getAsString(),seat(actor));
                    GameEntity selected=chosen(planned.getAsJsonObject("action").getAsJsonObject("ChooseTriggerTarget").getAsJsonObject("target"));
                    targets.add(targetRequest(sa,actor,selected));sa.resetTargets();sa.getTargets().add(selected);assertTrue(ComputerUtil.playStack(sa,actor,game));
                }
            }
            @Override public <T extends GameEntity> T chooseSingleEntityForEffect(FCollectionView<T> options,DelayedReveal reveal,SpellAbility sa,String title,boolean optional,Player related,Map<String,Object> params){
                assertTrue(sa.getHostCard().getName().equals(BOW)||sa.getHostCard().getName().equals("Lazotep Reaver"));assertEquals(sa.getApi(),forge.game.ability.ApiType.Amass);assertFalse(optional);
                List<String> candidates=new ArrayList<>();for(T option:options){assertTrue(option instanceof Card);assertSame(((Card)option).getController(),actor);assertTrue(((Card)option).getType().hasCreatureType("Army"));candidates.add(label(option));}Collections.sort(candidates);
                T selected=options.get(0);if(options.size()>1){assertEquals(name,"bowMultipleArmies");for(T option:options)if(((Card)option).getOwner()==two)selected=option;}
                JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("targeting",sa.usesTargeting());r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",label(selected));amass.add(r);return selected;
            }
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination,List<ZoneType> origin,SpellAbility sa,CardCollection options,DelayedReveal reveal,String prompt,boolean optional,Player decider){
                assertEquals(sa.getHostCard().getName(),"Brainstorm");assertSame(actor,two);assertSame(decider,actor);assertEquals(destination,ZoneType.Library);assertEquals(origin,Collections.singletonList(ZoneType.Hand));assertFalse(optional);
                List<String> candidates=new ArrayList<>();for(Card c:options){assertEquals(c.getName(),"Island");candidates.add(c.getName());}Collections.sort(candidates);
                Card selected=options.get(0);returnCalls++;JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",selected.getName());returns.add(r);return selected;
            }
            @Override public CardCollectionView orderMoveToZoneList(CardCollectionView cards,ZoneType zone,SpellAbility sa){assertEquals(sa.getHostCard().getName(),"Brainstorm");assertEquals(zone,ZoneType.Library);for(Card c:cards)assertEquals(c.getName(),"Island");return cards;}
        });
        JsonArray casts=new JsonArray(),resolutions=new JsonArray();int passes=0;anchor();
        for(JsonElement rawDecision:scenario.getAsJsonArray("decisions")){
            JsonObject d=rawDecision.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){
                assertEquals(raw.getAsString(),"Pass");if(++passes==2){
                    if(game.getStack().isEmpty()){advance();anchor();}
                    else {game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());mapTokens();game.getStack().addAllTriggeredAbilitiesToStack();resolutions.add(projection());}
                    passes=0;
                }continue;
            }
            passes=0;JsonObject action=raw.getAsJsonObject();
            if(action.has("DeclareAttackers")){assertEquals(action.getAsJsonObject("DeclareAttackers").getAsJsonArray("attackers").size(),0);assertTrue(game.getPhaseHandler().is(PhaseType.COMBAT_DECLARE_ATTACKERS));assertTrue(game.getPhaseHandler().getCombat().getAttackers().isEmpty());continue;}
            if(action.has("ChooseTriggerTarget")||action.has("OrderTriggers")||action.has("Resolve"))continue;
            if(action.has("TapLand")){
                JsonObject a=action.getAsJsonObject("TapLand");Card card=object(a.get("source").getAsInt());SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));continue;
            }
            String kind=action.has("CastCreature")?"CastCreature":action.has("CastSpell")?"CastSpell":"Cast";JsonObject a=action.getAsJsonObject(kind);Card card=object(a.get("spell").getAsInt());SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
            GameEntity target=a.has("target")?chosen(a.getAsJsonObject("target")):null;
            if(target!=null)targets.add(targetRequest(sa,actor,target));
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{if(target!=null){playing.resetTargets();playing.getTargets().add(target);}assertTrue(game.getStack().hasLegalTargeting(playing));}));
            game.getAction().checkStateEffects(false,new HashSet<>());casts.add(projection());
        }
        assertEquals(targetCalls,plannedTargets.size());assertTrue(game.getStack().isEmpty());assertEquals(returnCalls,name.equals("bowFirstDrawExempt")||name.equals("bowRetainsZombieArmy")?0:2);
        JsonObject result=projection();result.addProperty("scenario",name);result.add("phase_anchors",anchors);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("amass_calls",amass);diagnostics.add("brainstorm_returns",returns);
        JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
