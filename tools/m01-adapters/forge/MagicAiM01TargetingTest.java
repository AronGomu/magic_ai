package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.*;
import forge.game.ability.*;
import forge.game.card.*;
import forge.game.player.Player;
import forge.game.phase.PhaseType;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.*;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;
/** Authored native component probes, not card/original-test equivalence. */
public class MagicAiM01TargetingTest extends AITest {
 private Game game;private Player one,two;private JsonObject input;private final Map<String,Card> cards=new LinkedHashMap<>();private final Map<String,Long> original=new HashMap<>();private final Map<String,SpellAbility> contexts=new LinkedHashMap<>();private JsonArray allocations=new JsonArray();
 @DataProvider(name="cases") public Object[][] cases()throws Exception {try(java.util.stream.Stream<Path>s=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return s.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}}
 private Player player(String s){return s.equals("One")?one:two;}private String seat(Player p){return p==one?"One":"Two";}
 private void settle(){game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
 private void grant(JsonObject op){
  Card host=cards.get("grant");String kw=String.join(" & ",op.getAsJsonArray("colors").asList().stream().map(c->"Hexproof:"+c.getAsString()).toList());
  // Native PumpEffect is the exact targeting-clause component used by Veil.
  SpellAbility pump;
  if(op.getAsJsonArray("colors").size()==2){assertEquals(op.getAsJsonArray("colors").get(0).getAsString(),"Blue");assertEquals(op.getAsJsonArray("colors").get(1).getAsString(),"Black");pump=host.getFirstSpellAbility().getSubAbility().getSubAbility().copy();assertEquals(pump.getApi(),ApiType.Pump);assertEquals(pump.getParam("KW"),"Hexproof:Black & Hexproof:Blue");}
  else pump=AbilityFactory.getAbility("DB$ Pump | Defined$ You & Valid Permanent.YouCtrl | KW$ "+kw,host);pump.setActivatingPlayer(player(op.get("actor").getAsString()));AbilityUtils.resolve(pump);settle();
 }
 private JsonObject snapshot(String label){JsonObject r=new JsonObject();r.addProperty("label",label);JsonArray objects=new JsonArray();
  for(JsonElement raw:input.getAsJsonArray("objects")){JsonObject spec=raw.getAsJsonObject();String key=spec.get("key").getAsString();Card c=cards.get(key);JsonObject v=new JsonObject();v.addProperty("key",key);v.addProperty("card",c.getName());v.addProperty("owner",seat(c.getOwner()));v.addProperty("controller",seat(c.getController()));v.addProperty("zone",c.getZone().getZoneType().name());v.addProperty("tapped",c.isTapped());v.addProperty("original_battlefield_identity",c.isInZone(ZoneType.Battlefield)&&original.get(key)==c.getGameTimestamp());
   JsonArray colors=new JsonArray();if(c.getColor().hasWhite())colors.add("White");if(c.getColor().hasBlue())colors.add("Blue");if(c.getColor().hasBlack())colors.add("Black");if(c.getColor().hasRed())colors.add("Red");if(c.getColor().hasGreen())colors.add("Green");v.add("colors",colors);
   List<String> types=new ArrayList<>();for(String t:Arrays.asList("Artifact","Creature","Instant","Land","Sorcery","Enchantment"))if(c.getType().hasStringType(t))types.add(t);Collections.sort(types);v.add("types",new Gson().toJsonTree(types));List<String> subtypes=new ArrayList<>();if(c.isCreature())for(String t:c.getType().getCreatureTypes())subtypes.add(t);if(c.isLand())for(String t:c.getType().getLandTypes())subtypes.add(t);Collections.sort(subtypes);v.add("subtypes",new Gson().toJsonTree(subtypes));String cost=c.isLand()?"none":c.getManaCost().toString().replaceAll("[{} ]","");if(cost.isEmpty())cost="0";v.addProperty("cost",cost);v.add("power",c.isCreature()?new JsonPrimitive(c.getNetPower()):JsonNull.INSTANCE);v.add("toughness",c.isCreature()?new JsonPrimitive(c.getNetToughness()):JsonNull.INSTANCE);v.addProperty("damage",c.getDamage());objects.add(v);
  }r.add("objects",objects);JsonObject candidates=new JsonObject();
  for(Map.Entry<String,SpellAbility> e:contexts.entrySet()){SpellAbility s=e.getValue().copy();s.resetTargets();List<String> valid=new ArrayList<>();if(s.canTarget(one))valid.add("Player:One");if(s.canTarget(two))valid.add("Player:Two");for(Map.Entry<String,Card> c:cards.entrySet())if(c.getValue().isInZone(ZoneType.Battlefield)&&s.canTarget(c.getValue()))valid.add(c.getKey());Collections.sort(valid);List<String> enumerated=new ArrayList<>();for(GameEntity entity:s.getTargetRestrictions().getAllCandidates(s)){if(entity==one||entity==two)enumerated.add("Player:"+seat((Player)entity));else {Card candidate=(Card)entity;String key=cards.entrySet().stream().filter(v->v.getValue().equalsWithGameTimestamp(candidate)).map(Map.Entry::getKey).findFirst().orElseThrow();enumerated.add(key);}}Collections.sort(enumerated);assertEquals(enumerated,valid,"native enumeration/predicates");candidates.add(e.getKey(),new Gson().toJsonTree(valid));}r.add("candidates",candidates);r.add("life",new Gson().toJsonTree(new int[]{one.getLife(),two.getLife()}));JsonArray pools=new JsonArray();for(Player p:Arrays.asList(one,two)){int[] pool=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;pool[i]++;}pools.add(new Gson().toJsonTree(pool));}r.add("mana",pools);r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());r.add("allocations",allocations.deepCopy());return r;
 }
 @Test(dataProvider="cases") public void runScenario(Path path)throws Exception {
  input=JsonParser.parseString(Files.readString(path)).getAsJsonObject();cards.clear();contexts.clear();original.clear();allocations=new JsonArray();game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
  for(JsonElement raw:input.getAsJsonArray("objects")){JsonObject s=raw.getAsJsonObject();Card c=addCardToZone(s.get("card").getAsString(),player(s.get("owner").getAsString()),ZoneType.valueOf(s.get("zone").getAsString()));c.setSickness(false);cards.put(s.get("key").getAsString(),c);original.put(s.get("key").getAsString(),c.isInZone(ZoneType.Battlefield)?c.getGameTimestamp():-1L);}
  for(Player p:Arrays.asList(one,two)){for(ZoneType z:Arrays.asList(ZoneType.Hand,ZoneType.Battlefield)){long count=input.getAsJsonArray("objects").asList().stream().filter(v->v.getAsJsonObject().get("owner").getAsString().equals(seat(p))&&v.getAsJsonObject().get("zone").getAsString().equals(z.name())).count();assertEquals(p.getCardsIn(z).size(),count,"no hidden setup objects");}for(int n=0;n<2;n++)addCardToZone("Forest",p,ZoneType.Library);}
  for(JsonElement raw:input.getAsJsonArray("contexts")){JsonObject s=raw.getAsJsonObject();Card c=cards.get(s.get("key").getAsString());SpellAbility ability=s.get("kind").getAsString().equals("spell")?c.getFirstSpellAbility():c.getSpellAbilities().stream().filter(a->!a.isSpell()&&!a.isTrigger()&&!a.isManaAbility()&&a.usesTargeting()).findFirst().orElseThrow();ability=ability.copy();ability.setActivatingPlayer(player(s.get("actor").getAsString()));contexts.put(s.get("key").getAsString(),ability);}
  JsonArray rows=new JsonArray();rows.add(snapshot("initial"));int i=0;
  for(JsonElement raw:input.getAsJsonArray("operations")){JsonObject op=raw.getAsJsonObject();String kind=op.get("op").getAsString();
   if(kind.equals("grant"))grant(op);
   else if(kind.equals("control")){Card c=cards.get(op.get("key").getAsString());c.setController(player(op.get("actor").getAsString()),game.getNextTimestamp());game.getAction().controllerChangeZoneCorrection(c);settle();}
   else if(kind.equals("hand")){String k=op.get("key").getAsString();cards.put(k,game.getAction().moveToHand(cards.get(k),null));settle();}
   else if(kind.equals("enter")){String k=op.get("key").getAsString();Card c=cards.get(k);cards.put(k,game.getAction().moveToPlay(c,c.getOwner(),null,forge.game.ability.AbilityKey.newMap()));settle();}
   else if(kind.equals("cleanup")){assertTrue(game.getPhaseHandler().devAdvanceToPhase(PhaseType.CLEANUP));settle();}
   else if(kind.equals("cast_divided")){for(int m=0;m<6;m++){SpellAbility mana=cards.get("mountain"+m).getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));}SpellAbility spell=cards.get("pyro").getFirstSpellAbility();spell.setActivatingPlayer(one);assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,playing->{playing.clearTargets();for(JsonElement part:op.getAsJsonArray("assignments")){JsonObject p=part.getAsJsonObject();Card target=cards.get(p.get("key").getAsString());assertTrue(playing.canTarget(target));playing.getTargets().add(target);playing.addDividedAllocation(target,p.get("amount").getAsInt());}assertTrue(game.getStack().hasLegalTargeting(playing));}));cards.put("pyro",game.getStack().peekAbility().getHostCard());List<JsonObject> committed=new ArrayList<>();SpellAbility actual=game.getStack().peekAbility();assertEquals(actual.getDividedValue(),Integer.valueOf(4));for(Card target:actual.getTargets().getTargetCards()){String key=cards.entrySet().stream().filter(v->v.getValue().equalsWithGameTimestamp(target)).map(Map.Entry::getKey).findFirst().orElseThrow();JsonObject part=new JsonObject();part.addProperty("key",key);part.addProperty("amount",actual.getDividedValue(target));committed.add(part);}committed.sort(Comparator.comparing(v->v.get("key").getAsString()));allocations=new JsonArray();for(JsonObject part:committed)allocations.add(part);assertEquals(allocations,op.getAsJsonArray("assignments"),"committed native allocations");}
   else if(kind.equals("resolve")){game.getStack().resolveStack();settle();cards.put("pyro",one.getCardsIn(ZoneType.Graveyard).stream().filter(c->c.getName().equals("Pyrokinesis")).findFirst().orElseThrow());}
   else throw new AssertionError(kind);
   rows.add(snapshot((++i)+":"+kind));
  }
  JsonObject result=new JsonObject();result.addProperty("name",input.get("name").getAsString());result.add("checkpoints",rows);Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(path.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result),StandardOpenOption.CREATE_NEW);
 }
}
