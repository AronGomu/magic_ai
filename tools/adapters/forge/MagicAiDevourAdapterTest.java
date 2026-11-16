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
public class MagicAiDevourAdapterTest extends AITest {
    private String name;private Player one,two;private Game game;
    private final List<Card> initial=new ArrayList<>();private final List<JsonObject> plannedChoices=new ArrayList<>();private int choiceIndex,replacementIndex;private final List<JsonObject> plannedReplacements=new ArrayList<>();private final JsonArray targets=new JsonArray(),entryReplacements=new JsonArray();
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
    private void advance(){assertEquals(game.getPhaseHandler().getPhase(),PhaseType.MAIN1);assertTrue(game.getPhaseHandler().devAdvanceToPhase(PhaseType.COMBAT_BEGIN));settle();}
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
        List<String> owners=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))owners.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));List<String> counters=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield)){int n=c.getCounters(CounterType.getType("P1P1"));if(n>0)counters.add(label(c)+"|"+n);}Collections.sort(counters);r.add("plus_one_counters",new Gson().toJsonTree(counters));
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getPhaseHandler().getTurn());turn.addProperty("active",seat(game.getPhaseHandler().getPlayerTurn()));turn.addProperty("step",game.getPhaseHandler().getPhase()==PhaseType.COMBAT_BEGIN?"BeginningCombat":"PrecombatMain");r.add("turn",turn);return r;
    }


    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("devourDecline","4533ae006d512e6ca93d252a5b23885cc4aefac0b796df727e68dfb69b0a9138");
        hashes.put("devourExiled","ff13dd0d88c1a96914760bb000fe9b2954187d8ae2019b18c2a8bd2e564220ce");
        hashes.put("devourFlash","b1d75523b0a1ae966037e6b3ca1e3e611ab25812bab73721a92f46e491c51617");
        hashes.put("devourNoGain","6b21530c8ada49add8e0550f8b5aadc69af10bda7d618bfdf17a1c4e59fd8968");
        hashes.put("devourOverlap","d9d28898bb3c646b563185a77dc397ca39a62f6e5de7aa209bb599ef81633d58");
        hashes.put("devourPartial","857655ab4f99fc96ca386e320e6bffebbf0eff867167008d62e12d44a014d1ed");
        hashes.put("zulaportDevoured","c98f4fd82fe7cc728d1af54badb47a3a5e19c12e3bc05679717bf62b2be0195f");
        hashes.put("zulaportDies","09e466c766ae8cf218f39f7f72b0745c6a3d5ded379052ce2b35f6bd9c838b27");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        initial.clear();plannedChoices.clear();plannedReplacements.clear();choiceIndex=0;replacementIndex=0;while(targets.size()>0)targets.remove(0);while(entryReplacements.size()>0)entryReplacements.remove(0);while(choices.size()>0)choices.remove(0);while(replacements.size()>0)replacements.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();initial.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        JsonArray initialLibraries=new JsonArray();for(Player actor:Arrays.asList(one,two)){List<String> expected=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")&&o.get("owner").getAsString().equals(seat(actor)))expected.add(o.get("card").getAsString());}List<String> actual=new ArrayList<>();for(Card c:actor.getCardsIn(ZoneType.Library))actual.add(c.getName());assertEquals(actual,expected);initialLibraries.add(new Gson().toJsonTree(actual));}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()){if(d.getAsJsonObject("action").has("Resolve"))plannedChoices.add(d);if(d.getAsJsonObject("action").has("ChooseReplacement"))plannedReplacements.add(d);}}
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public void declareAttackers(Player attacker,forge.game.combat.Combat combat){assertEquals(attacker,actor);}
            @Override public void declareBlockers(Player defender,forge.game.combat.Combat combat){assertEquals(defender,actor);}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){for(SpellAbility sa:abilities){assertTrue(sa.getHostCard().getName().equals("Zulaport Cutthroat"));assertFalse(sa.usesTargeting());assertTrue(ComputerUtil.playStack(sa,actor,game));}}
            @Override public boolean confirmAction(SpellAbility sa,PlayerActionConfirmMode mode,String message,List<String> options,Card cardToShow,Map<String,Object> params){
                assertEquals(sa.getHostCard().getName(),"Gluttonous Slime");assertEquals(sa.getApi(),forge.game.ability.ApiType.Sacrifice);assertTrue(sa.hasParam("Optional"));return true;
            }
            @Override public CardCollectionView choosePermanentsToSacrifice(SpellAbility sa,int min,int max,CardCollectionView valid,String message){
                assertEquals(sa.getHostCard().getName(),"Gluttonous Slime");assertFalse(sa.usesTargeting());assertEquals(min,0);assertEquals(max,valid.size());
                JsonObject d=plannedChoices.get(choiceIndex++);assertEquals(d.get("actor").getAsString(),seat(actor));CardCollection selected=new CardCollection();List<String> candidates=new ArrayList<>(),chosen=new ArrayList<>();
                for(Card c:valid)candidates.add(label(c));
                for(JsonElement e:d.getAsJsonObject("action").getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("Devour").getAsJsonArray("creatures")){Card c=object(e.getAsInt());assertTrue(valid.contains(c));selected.add(c);chosen.add(label(c));}
                Collections.sort(candidates);Collections.sort(chosen);JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.addProperty("source","Gluttonous Slime");row.addProperty("targeting",false);row.add("candidates",new Gson().toJsonTree(candidates));row.add("selected",new Gson().toJsonTree(chosen));choices.add(row);return selected;
            }
            @Override public forge.game.replacement.ReplacementEffect chooseSingleReplacementEffect(List<forge.game.replacement.ReplacementEffect> options){
                List<String> candidates=new ArrayList<>();for(forge.game.replacement.ReplacementEffect effect:options){assertTrue(Arrays.asList("Rest in Peace","Leyline of the Void","Gluttonous Slime").contains(effect.getHostCard().getName()));candidates.add(label(effect.getHostCard()));}Collections.sort(candidates);
                forge.game.replacement.ReplacementEffect selected=options.get(0);
                if(options.size()>1){assertEquals(options.size(),2);JsonObject d=plannedReplacements.get(replacementIndex++);assertEquals(d.get("actor").getAsString(),seat(actor));Card wanted=object(d.getAsJsonObject("action").getAsJsonObject("ChooseReplacement").getAsJsonObject("effect").get("source").getAsInt());selected=options.stream().filter(e->e.getHostCard().equals(wanted)).findFirst().orElseThrow();}
                JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.add("candidates",new Gson().toJsonTree(candidates));row.addProperty("selected",label(selected.getHostCard()));
                if(selected.getHostCard().getName().equals("Gluttonous Slime")){assertEquals(options.size(),1);entryReplacements.add(row);}else replacements.add(row);return selected;
            }
        });
        JsonObject initialState=projection();JsonArray casts=new JsonArray(),resolutions=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;game.getPhaseHandler().setPriority(actor);JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){if(game.getStack().isEmpty())advance();else {game.getStack().resolveStack();settle();resolutions.add(projection());}passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("Resolve")||a.has("OrderTriggers")||a.has("ChooseReplacement"))continue;
            if(a.has("DeclareAttackers")){assertEquals(a.getAsJsonObject("DeclareAttackers").getAsJsonArray("attackers").size(),0);continue;}
            if(a.has("TapLand")){Card card=object(a.getAsJsonObject("TapLand").get("source").getAsInt());assertTrue(Arrays.asList("Forest","Mountain").contains(card.getName()));SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));settle();continue;}
            String kind=a.has("Cast")?"Cast":"CastCreature";assertTrue(a.has(kind));JsonObject spec=a.getAsJsonObject(kind);Card card=object(spec.get("spell").getAsInt());SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{
                if(spec.has("target")){Card target=object(spec.getAsJsonObject("target").get("Object").getAsInt());List<String> candidates=new ArrayList<>();for(GameEntity option:playing.getTargetRestrictions().getAllCandidates(playing))candidates.add(label(option));Collections.sort(candidates);
                    JsonObject row=new JsonObject();row.addProperty("actor",seat(actor));row.addProperty("source",card.getName());row.add("candidates",new Gson().toJsonTree(candidates));row.addProperty("selected",label(target));targets.add(row);playing.resetTargets();playing.getTargets().add(target);assertTrue(game.getStack().hasLegalTargeting(playing));
                }
            }));settle();casts.add(projection());
        }
        assertTrue(game.getStack().isEmpty());assertEquals(casts.size(),1);assertEquals(choiceIndex,plannedChoices.size());assertEquals(replacementIndex,plannedReplacements.size());
        JsonObject result=projection();result.addProperty("scenario",name);result.add("initial",initialState);result.add("casts",casts);result.add("resolutions",resolutions);result.add("choices",choices);result.add("targets",targets);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("entry_replacements",entryReplacements);diagnostics.add("initial_libraries",initialLibraries);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
