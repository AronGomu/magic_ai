package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.ability.*;
import forge.game.card.Card;
import forge.game.player.Player;
import forge.game.phase.PhaseType;
import forge.game.spellability.*;
import forge.game.zone.ZoneType;
import org.testng.annotations.*;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;
/** JSON-driven authored paid mechanics; no original translation/card admission. */
public class MagicAiM02CounteringTest extends AITest {
 private Game game; private Player one,two; private JsonObject input;
 private final Map<String,Card> cards=new LinkedHashMap<>();
 private final Map<String,SpellAbility> stackIds=new HashMap<>();
 @DataProvider(name="cases") public Object[][] cases()throws Exception {
  try(java.util.stream.Stream<Path>s=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return s.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
 }
 private Player actor(String name){assertTrue(name.equals("One")||name.equals("Two"));return name.equals("One")?one:two;}
 private String seat(Player player){assertTrue(player==one||player==two);return player==one?"One":"Two";}
 private void settle(){game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
 private String stackKey(SpellAbility ability){return stackIds.entrySet().stream().filter(e->e.getValue().getId()==ability.getId()).map(Map.Entry::getKey).findFirst().orElseThrow(()->new AssertionError("unknown stack identity"));}
 private String targetKey(Object target){if(target==one||target==two)return "Player:"+seat((Player)target);if(target instanceof SpellAbility)return stackKey((SpellAbility)target);return cards.entrySet().stream().filter(e->e.getValue().equalsWithGameTimestamp((Card)target)).map(Map.Entry::getKey).findFirst().orElseThrow();}
 private JsonObject snapshot(String label){
  JsonObject row=new JsonObject();row.addProperty("label",label);JsonArray objects=new JsonArray();
  for(JsonElement raw:input.getAsJsonArray("objects")){JsonObject spec=raw.getAsJsonObject();String key=spec.get("key").getAsString();Card c=cards.get(key);JsonObject o=new JsonObject();o.addProperty("key",key);o.addProperty("card",c.getName());o.addProperty("owner",seat(c.getOwner()));o.addProperty("controller",seat(c.getController()));o.addProperty("zone",c.getZone().getZoneType().name());o.addProperty("tapped",c.isTapped());String cost=c.isLand()?"none":c.getManaCost().toString().replaceAll("[{} ]","");if(cost.isEmpty())cost="0";o.addProperty("cost",cost);JsonArray colors=new JsonArray();if(c.getColor().hasWhite())colors.add("White");if(c.getColor().hasBlue())colors.add("Blue");if(c.getColor().hasBlack())colors.add("Black");if(c.getColor().hasRed())colors.add("Red");if(c.getColor().hasGreen())colors.add("Green");o.add("colors",colors);List<String>types=new ArrayList<>();for(String t:Arrays.asList("Instant","Land"))if(c.getType().hasStringType(t))types.add(t);o.add("types",new Gson().toJsonTree(types));objects.add(o);}
  row.add("objects",objects);JsonArray stack=new JsonArray();List<SpellAbility> current=new ArrayList<>();for(SpellAbilityStackInstance entry:game.getStack())current.add(entry.getSpellAbility());
  for(SpellAbility a:current){JsonObject s=new JsonObject();s.addProperty("key",stackKey(a));s.addProperty("controller",seat(a.getActivatingPlayer()));s.addProperty("kind",a.isSpell()?"spell":"ability");List<String>targets=new ArrayList<>();for(Object t:a.getTargets())targets.add(targetKey(t));s.add("targets",new Gson().toJsonTree(targets));stack.add(s);}row.add("stack",stack);
  SpellAbility probe=cards.get("probe").getFirstSpellAbility().copy();probe.setActivatingPlayer(two);List<String>valid=new ArrayList<>();for(SpellAbility a:current)if(probe.canTargetSpellAbility(a))valid.add(stackKey(a));Collections.sort(valid);JsonObject candidates=new JsonObject();candidates.add("probe",new Gson().toJsonTree(valid));row.add("candidates",candidates);
  row.add("life",new Gson().toJsonTree(new int[]{one.getLife(),two.getLife()}));JsonArray mana=new JsonArray();for(Player p:Arrays.asList(one,two)){int[]pool=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;pool[i]++;}mana.add(new Gson().toJsonTree(pool));}row.add("mana",mana);row.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));return row;
 }
 @Test(dataProvider="cases") public void runScenario(Path path)throws Exception {
  input=JsonParser.parseString(Files.readString(path)).getAsJsonObject();cards.clear();stackIds.clear();game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
  for(JsonElement raw:input.getAsJsonArray("objects")){JsonObject s=raw.getAsJsonObject();Card c=addCardToZone(s.get("card").getAsString(),actor(s.get("owner").getAsString()),ZoneType.valueOf(s.get("zone").getAsString()));c.setSickness(false);cards.put(s.get("key").getAsString(),c);}
  for(Player p:Arrays.asList(one,two))for(int i=0;i<2;i++)addCardToZone("Forest",p,ZoneType.Library);
  JsonArray rows=new JsonArray();rows.add(snapshot("initial"));int i=0;
  for(JsonElement raw:input.getAsJsonArray("operations")){JsonObject op=raw.getAsJsonObject();String kind=op.get("op").getAsString();
   if(kind.equals("grant")){Card host=cards.get("source");host.setSVar("M02AntiMagic","Event$ Counter | ValidSA$ Spell.YouCtrl | Layer$ CantHappen");SpellAbility effect=AbilityFactory.getAbility("DB$ Effect | ReplacementEffects$ M02AntiMagic",host);effect.setActivatingPlayer(actor(op.get("actor").getAsString()));AbilityUtils.resolve(effect);settle();}
   else if(kind.equals("cleanup")){assertTrue(game.getStack().isEmpty());game.getPhaseHandler().devModeSet(PhaseType.END_OF_TURN,game.getPhaseHandler().getPlayerTurn());assertTrue(game.getPhaseHandler().devAdvanceToPhase(PhaseType.CLEANUP));assertTrue(game.getPhaseHandler().devAdvanceThroughTurnEnd(PhaseType.UPKEEP,null));settle();}
   else if(kind.equals("cast")||kind.equals("activate")){String key=op.get("key").getAsString();Player p=actor(op.get("actor").getAsString());
    if(kind.equals("cast"))for(JsonElement m:op.getAsJsonArray("mana_sources")){SpellAbility mana=cards.get(m.getAsString()).getManaAbilities().get(0);mana.setActivatingPlayer(p);assertTrue(ComputerUtil.playNoStack(p,mana,game,false));}
    SpellAbility ability=kind.equals("cast")?cards.get(key).getFirstSpellAbility():cards.get(key).getSpellAbilities().stream().filter(a->!a.isSpell()&&!a.isManaAbility()&&a.usesTargeting()).findFirst().orElseThrow();ability.setActivatingPlayer(p);String target=op.get("target").getAsString();
    assertTrue(ComputerUtil.handlePlayingSpellAbility(p,ability,playing->{playing.clearTargets();if(target.startsWith("Player:"))playing.getTargets().add(actor(target.substring(7)));else if(stackIds.containsKey(target)){SpellAbility actual=stackIds.get(target);assertTrue(playing.canTargetSpellAbility(actual));playing.getTargets().add(actual);}else{assertTrue(playing.canTarget(cards.get(target)));playing.getTargets().add(cards.get(target));}assertTrue(game.getStack().hasLegalTargeting(playing));}));
    SpellAbility actual=game.getStack().peekAbility();stackIds.put(kind.equals("activate")?op.get("stack_key").getAsString():key,actual);if(kind.equals("cast"))cards.put(key,actual.getHostCard());settle();
   }
   else if(kind.equals("resolve")){assertEquals(stackKey(game.getStack().peekAbility()),op.get("key").getAsString());game.getStack().resolveStack();settle();}
   else throw new AssertionError(kind);
   // Native zone changes can return fresh card objects; resolve by unique names.
   for(Map.Entry<String,Card>e:cards.entrySet())if(!e.getValue().getName().equals("Island"))for(Player p:Arrays.asList(one,two))for(ZoneType z:Arrays.asList(ZoneType.Hand,ZoneType.Battlefield,ZoneType.Graveyard,ZoneType.Exile))for(Card c:p.getCardsIn(z))if(c.getName().equals(e.getValue().getName()))e.setValue(c);
   rows.add(snapshot((++i)+":"+kind));
  }
  JsonObject result=new JsonObject();result.addProperty("name",input.get("name").getAsString());result.add("checkpoints",rows);Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(path.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result),StandardOpenOption.CREATE_NEW);assertEquals(result,input.getAsJsonObject("expected"),"independent input oracle");
 }
}
