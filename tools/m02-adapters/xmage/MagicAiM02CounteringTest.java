package org.mage.test.magicai;
import com.google.gson.*;
import mage.abilities.*;
import mage.abilities.effects.common.CantBeCounteredControlledEffect;
import mage.cards.Card;
import mage.constants.*;
import mage.filter.StaticFilters;
import mage.game.Game;
import mage.game.stack.*;
import mage.target.Target;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;
/** JSON-driven paid native casts and actual outcomes, with native target predicates. */
@RunWith(Parameterized.class)
public class MagicAiM02CounteringTest extends CardTestPlayerBase {
 private final Path path;private JsonObject input;private int cursor,cleanups;private boolean initialized;
 private final Map<String,UUID> ids=new LinkedHashMap<>();private final JsonArray rows=new JsonArray();
 public MagicAiM02CounteringTest(Path path){this.path=path;}
 @Parameterized.Parameters(name="{0}") public static Collection<Object[]>cases()throws Exception{try(java.util.stream.Stream<Path>s=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return s.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}}
 private UUID actor(String name){assertTrue(name.equals("One")||name.equals("Two"));return name.equals("One")?playerA.getId():playerB.getId();}
 private TestPlayer testPlayer(String name){return name.equals("One")?playerA:playerB;}
 private String seat(UUID id){assertTrue(id.equals(playerA.getId())||id.equals(playerB.getId()));return id.equals(playerA.getId())?"One":"Two";}
 private JsonObject spec(String key){return input.getAsJsonArray("objects").asList().stream().map(JsonElement::getAsJsonObject).filter(o->o.get("key").getAsString().equals(key)).findFirst().orElseThrow(()->new AssertionError("missing native fixture object"));}
 private Card card(String key,Game game){Card p=game.getPermanent(ids.get(key));return p!=null?p:game.getCard(ids.get(key));}
 private String stackKey(StackObject object){if(!(object instanceof Spell))return "ability";return ids.entrySet().stream().filter(e->e.getValue().equals(object.getSourceId())).map(Map.Entry::getKey).findFirst().orElseThrow(()->new AssertionError("missing native fixture object"));}
 private String targetKey(UUID id,Game game){if(id.equals(playerA.getId())||id.equals(playerB.getId()))return "Player:"+seat(id);for(StackObject s:game.getStack())if(s.getId().equals(id))return stackKey(s);return ids.entrySet().stream().filter(e->e.getValue().equals(id)).map(Map.Entry::getKey).findFirst().orElseThrow(()->new AssertionError("missing native fixture object"));}
 private String zone(Zone z){switch(z){case HAND:return "Hand";case STACK:return "Stack";case BATTLEFIELD:return "Battlefield";case GRAVEYARD:return "Graveyard";case EXILED:return "Exile";default:throw new AssertionError(z);}}
 private JsonObject snapshot(String label,Game game){JsonObject row=new JsonObject();row.addProperty("label",label);JsonArray objects=new JsonArray();
  for(String key:ids.keySet()){Card c=card(key,game);JsonObject o=new JsonObject();o.addProperty("key",key);o.addProperty("card",c.getName());o.addProperty("owner",seat(c.getOwnerId()));o.addProperty("controller",seat(c instanceof mage.game.permanent.Permanent?((mage.game.permanent.Permanent)c).getControllerId():c.getOwnerId()));o.addProperty("zone",zone(game.getState().getZone(c.getId())));o.addProperty("tapped",c instanceof mage.game.permanent.Permanent&&((mage.game.permanent.Permanent)c).isTapped());String cost=c.isLand(game)?"none":c.getManaCost().getText().replaceAll("[{} ]","");if(cost.isEmpty())cost="0";o.addProperty("cost",cost);JsonArray colors=new JsonArray();if(c.getColor(game).isWhite())colors.add("White");if(c.getColor(game).isBlue())colors.add("Blue");if(c.getColor(game).isBlack())colors.add("Black");if(c.getColor(game).isRed())colors.add("Red");if(c.getColor(game).isGreen())colors.add("Green");o.add("colors",colors);o.add("types",new Gson().toJsonTree(c.getCardType(game).stream().map(Object::toString).sorted().collect(Collectors.toList())));objects.add(o);}row.add("objects",objects);
  JsonArray stack=new JsonArray();for(StackObject s:game.getStack()){JsonObject o=new JsonObject();o.addProperty("key",stackKey(s));o.addProperty("controller",seat(s.getControllerId()));o.addProperty("kind",s instanceof Spell?"spell":"ability");Ability a=s instanceof Spell?((Spell)s).getSpellAbility():((StackAbility)s).getStackAbility();List<String>targets=new ArrayList<>();for(Target t:a.getTargets())for(UUID id:t.getTargets())targets.add(targetKey(id,game));o.add("targets",new Gson().toJsonTree(targets));stack.add(o);}row.add("stack",stack);
  Ability probe=card("probe",game).getSpellAbility().copy();probe.setControllerId(playerB.getId());probe.getTargets().clearChosen();Target target=probe.getTargets().get(0);List<String>valid=new ArrayList<>();for(StackObject s:game.getStack())if(target.canTarget(probe.getControllerId(),s.getId(),probe,game))valid.add(stackKey(s));Collections.sort(valid);List<String>enumerated=new ArrayList<>();for(UUID id:target.possibleTargets(playerB.getId(),probe,game))enumerated.add(targetKey(id,game));Collections.sort(enumerated);assertEquals(valid,enumerated);JsonObject candidates=new JsonObject();candidates.add("probe",new Gson().toJsonTree(valid));row.add("candidates",candidates);
  row.add("life",new Gson().toJsonTree(new int[]{game.getPlayer(playerA.getId()).getLife(),game.getPlayer(playerB.getId()).getLife()}));JsonArray pools=new JsonArray();for(UUID p:Arrays.asList(playerA.getId(),playerB.getId())){mage.players.ManaPool m=game.getPlayer(p).getManaPool();pools.add(new Gson().toJsonTree(new int[]{m.getWhite(),m.getBlue(),m.getBlack(),m.getRed(),m.getGreen(),m.getColorless()}));}row.add("mana",pools);row.add("library_sizes",new Gson().toJsonTree(new int[]{game.getPlayer(playerA.getId()).getLibrary().size(),game.getPlayer(playerB.getId()).getLibrary().size()}));return row;
 }
 private void capture(Game game){if(input==null||game.isSimulation()||game.getTurnNum()!=1||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;
  if(!initialized){initialized=true;Set<UUID>used=new HashSet<>();for(JsonElement raw:input.getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();UUID owner=actor(o.get("owner").getAsString());Collection<? extends Card>cards=o.get("zone").getAsString().equals("Hand")?game.getPlayer(owner).getHand().getCards(game):game.getBattlefield().getAllActivePermanents(owner);Card c=cards.stream().filter(x->x.getName().equals(o.get("card").getAsString())&&!used.contains(x.getId())).findFirst().orElseThrow(()->new AssertionError("missing native fixture object"));ids.put(o.get("key").getAsString(),c.getId());used.add(c.getId());}rows.add(snapshot("initial",game));}
  while(cursor<input.getAsJsonArray("operations").size()){JsonObject op=input.getAsJsonArray("operations").get(cursor).getAsJsonObject();String kind=op.get("op").getAsString();
   if(kind.equals("grant")){Ability source=card("source",game).getSpellAbility().copy();source.setControllerId(actor(op.get("actor").getAsString()));game.addEffect(new CantBeCounteredControlledEffect(StaticFilters.FILTER_SPELL,Duration.EndOfTurn),source);game.applyEffects();}
   else if(kind.equals("cleanup")){assertTrue(game.getStack().isEmpty());new mage.game.turn.CleanupStep().beginStep(game,cleanups%2==0?playerA.getId():playerB.getId());new mage.game.turn.UntapStep().beginStep(game,cleanups++%2==0?playerB.getId():playerA.getId());game.applyEffects();}
   else {String key=kind.equals("activate")?op.get("stack_key").getAsString():op.get("key").getAsString();boolean exists=game.getStack().stream().anyMatch(s->stackKey(s).equals(key));if(kind.equals("resolve")?exists:!exists)return;}
   rows.add(snapshot((++cursor)+":"+kind,game));
  }
 }
 private static class Scripted extends TestPlayer {private final MagicAiM02CounteringTest trace;Scripted(String n,RangeOfInfluence r,MagicAiM02CounteringTest t){super(new org.mage.test.player.TestComputerPlayer(n,r));trace=t;}Scripted(Scripted p){super(p);trace=p.trace;}@Override public TestPlayer copy(){return new Scripted(this);}@Override public boolean priority(Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}}
 @Override protected TestPlayer createNewPlayer(String n,RangeOfInfluence r){return new Scripted(n,r,this);}
 @Test public void runScenario()throws Exception{
  input=JsonParser.parseString(new String(Files.readAllBytes(path),java.nio.charset.StandardCharsets.UTF_8)).getAsJsonObject();removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
  for(JsonElement raw:input.getAsJsonArray("objects")){JsonObject o=raw.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),testPlayer(o.get("owner").getAsString()),o.get("card").getAsString());}addCard(Zone.LIBRARY,playerA,"Forest",2);addCard(Zone.LIBRARY,playerB,"Forest",2);
  for(JsonElement raw:input.getAsJsonArray("operations")){JsonObject op=raw.getAsJsonObject();String kind=op.get("op").getAsString();if(kind.equals("cast")){String key=op.get("key").getAsString();TestPlayer p=testPlayer(op.get("actor").getAsString());String target=op.get("target").getAsString();String name=spec(key).get("card").getAsString();if(target.startsWith("Player:"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,p,name,testPlayer(target.substring(7)));else if(target.equals("ability"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,p,name,"stack ability ({T}, Sacrifice");else{String targetName=spec(target).get("card").getAsString();castSpell(1,PhaseStep.PRECOMBAT_MAIN,p,name,targetName,targetName);}if(name.equals("Force of Negation"))setChoice(p,"Cast with no alternative cost:");}
   else if(kind.equals("activate"))activateAbility(1,PhaseStep.PRECOMBAT_MAIN,testPlayer(op.get("actor").getAsString()),"{T}, Sacrifice",spec(op.get("target").getAsString()).get("card").getAsString());else if(op.has("pay"))setChoice(playerA,false);
  }
  setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();JsonObject result=new JsonObject();result.addProperty("name",input.get("name").getAsString());result.add("checkpoints",rows);Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(path.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(java.nio.charset.StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);assertEquals(input.getAsJsonArray("operations").size(),cursor);assertEquals(input.getAsJsonObject("expected"),result);
 }
}
