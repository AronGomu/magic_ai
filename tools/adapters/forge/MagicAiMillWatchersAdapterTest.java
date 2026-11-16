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
public class MagicAiMillWatchersAdapterTest extends AITest {
    private String name;private Player one,two;private Game game;
    private final List<Card> initial=new ArrayList<>();private final List<JsonObject> plannedChoices=new ArrayList<>();private int choiceIndex;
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
            case COMBAT_DECLARE_ATTACKERS:next=PhaseType.COMBAT_END;break;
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
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getPhaseHandler().getTurn());turn.addProperty("active",seat(game.getPhaseHandler().getPlayerTurn()));turn.addProperty("step",game.getPhaseHandler().getPhase()==PhaseType.COMBAT_BEGIN?"BeginningCombat":"PrecombatMain");r.add("turn",turn);return r;
    }


    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("glowingMillNoGain","75b31e2a7798d315fa76c658e3078056a5795ba976eb6a3a57c8d44d09ea8ac7");
        hashes.put("glowingMillOpponent","7c9d232d35e20b65f70ede7af5efa7284e538b1ec0b273ef51d1fcfb9e111c90");
        hashes.put("glowingMillSelf","9d86d5ee08aa90e04069df1c844081e49fcfa35b812b0779ca01c14acb64daad");
        hashes.put("glowingMillVoid","b150e5ba7b8a06ae8c1c90019c2aa4ead6b95b7738c7b4e1230915478597c2dc");
        hashes.put("radroachMillDecline","3d7bebeaa800e954a18aa8c6f34ec09d3d37e9a080510b75af42f8a6a16fb0d0");
        hashes.put("radroachMillExiled","ffb554530ed1dea22e6a8feebc32931521b47f03137b5079314176f8e88fc857");
        hashes.put("radroachMillOpponent","41f02bd5cb536a458b3185edf6378c55f9916e39cf4436abad07f800d9fb05ed");
        hashes.put("radroachMillSelf","8e6096f5362262493e829af393c4a662d7b8ba5dfcbf2b67bc3c640ef2f31c64");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        initial.clear();plannedChoices.clear();choiceIndex=0;while(choices.size()>0)choices.remove(0);while(replacements.size()>0)replacements.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();initial.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        JsonArray initialLibraries=new JsonArray();for(Player actor:Arrays.asList(one,two)){List<String> expected=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")&&o.get("owner").getAsString().equals(seat(actor)))expected.add(o.get("card").getAsString());}List<String> actual=new ArrayList<>();for(Card c:actor.getCardsIn(ZoneType.Library))actual.add(c.getName());assertEquals(actual,expected);initialLibraries.add(new Gson().toJsonTree(actual));}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("Resolve"))plannedChoices.add(d);}
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public void declareAttackers(Player attacker,forge.game.combat.Combat combat){assertEquals(attacker,actor);}
            @Override public void declareBlockers(Player defender,forge.game.combat.Combat combat){assertEquals(defender,actor);}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){for(SpellAbility sa:abilities){assertTrue(Arrays.asList("Stitcher's Supplier","Glowing One","Infesting Radroach").contains(sa.getHostCard().getName()));assertFalse(sa.usesTargeting());assertTrue(ComputerUtil.playStack(sa,actor,game));}}
            @Override public boolean confirmTrigger(forge.game.trigger.WrappedAbility wrapper){
                assertFalse(wrapper.isMandatory());Card card=wrapper.getHostCard();assertEquals(card.getName(),"Infesting Radroach");assertTrue(card.isInZone(ZoneType.Graveyard));
                JsonObject d=plannedChoices.get(choiceIndex++);assertEquals(d.get("actor").getAsString(),seat(actor));boolean selected=d.getAsJsonObject("action").getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("ReturnSourceToHand").get("return_card").getAsBoolean();
                JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.addProperty("source",label(card));row.addProperty("source_zone","Graveyard");row.addProperty("return_card",selected);choices.add(row);return selected;
            }
            @Override public forge.game.replacement.ReplacementEffect chooseSingleReplacementEffect(List<forge.game.replacement.ReplacementEffect> options){
                assertEquals(options.size(),1);forge.game.replacement.ReplacementEffect selected=options.get(0);assertTrue(Arrays.asList("Dauthi Voidwalker","Leyline of the Void").contains(selected.getHostCard().getName()));
                JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.add("candidates",new Gson().toJsonTree(Collections.singletonList(label(selected.getHostCard()))));row.addProperty("selected",label(selected.getHostCard()));replacements.add(row);return selected;
            }
        });
        JsonObject initialState=projection();JsonArray casts=new JsonArray(),resolutions=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;game.getPhaseHandler().setPriority(actor);JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){if(game.getStack().isEmpty())advance();else {game.getStack().resolveStack();settle();resolutions.add(projection());}passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("Resolve")||a.has("OrderTriggers"))continue;
            if(a.has("DeclareAttackers")){assertEquals(a.getAsJsonObject("DeclareAttackers").getAsJsonArray("attackers").size(),0);continue;}
            if(a.has("TapLand")){Card card=object(a.getAsJsonObject("TapLand").get("source").getAsInt());assertEquals(card.getName(),"Swamp");SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));settle();continue;}
            assertTrue(a.has("CastCreature"));Card card=actor.getCardsIn(ZoneType.Hand).stream().filter(c->c.getName().equals("Stitcher's Supplier")).findFirst().orElseThrow();SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{}));settle();casts.add(projection());
        }
        assertTrue(game.getStack().isEmpty());assertEquals(casts.size(),1);assertEquals(choiceIndex,plannedChoices.size());
        JsonObject result=projection();result.addProperty("scenario",name);result.add("initial",initialState);result.add("casts",casts);result.add("resolutions",resolutions);result.add("choices",choices);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("initial_libraries",initialLibraries);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
