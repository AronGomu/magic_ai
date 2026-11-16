package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import forge.game.spellability.SpellAbility;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Frozen scripted choices through native entry replacements, cost payment and ability legality. */
public class MagicAiRevoltAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private JsonObject projection(Game game,Player one,Player two){
        JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));r.add("players",players);
        r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>(),named=new ArrayList<>();for(Card p:game.getCardsIn(ZoneType.Battlefield)){
            String seats=(p.getOwner()==one?"One":"Two")+"|"+(p.getController()==one?"One":"Two");owners.add(p.getName()+"|"+seats);
            if(p.getName().equals("Disruptor Flute"))for(String name:p.getNamedCards())named.add(p.getName()+"|"+name+"|"+seats);
        }Collections.sort(owners);Collections.sort(named);r.add("permanent_owners",new Gson().toJsonTree(owners));r.add("revolt",new Gson().toJsonTree(new boolean[]{one.hasRevolt(),two.hasRevolt()}));
        JsonArray mana=new JsonArray();for(Player p:Arrays.asList(one,two)){int[] amounts=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;amounts[i]++;}mana.add(new Gson().toJsonTree(amounts));}r.add("mana",mana);return r;
    }
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();
        String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("pushBears","ef54408e9472c045c1a533378811b885f4e6b80707fbb88f8bcdafbaef100e65");
        hashes.put("pushFourNoRevolt","b502ba47034eb5df14d587278eebeddc5c5b1385360b0096fde6f1338a92701c");
        hashes.put("pushFourRevolt","048aa8dee6740c519355939c4490cfd602b16481f493e04ad2a41cb55539022b");
        hashes.put("pushFourRevoltResponse","ca95961a9798f1802a52d6802f6e8ffac61f697a384dfe10c10a8f3d9d9b2296");
        hashes.put("pushOpponentDeparture","8a11060903dbec264c0eed5b79ca413fc48014039afb6b8541e887139db90151");
        hashes.put("pushOwnBears","07225231b9e43d81e7efc96fadd5a3eb84e7efea4b844ff8729c8086a61b75ce");
        hashes.put("pushSixRevolt","c4ee19ef40bdc81b7d6cd873b46c39712e3779b24b61a68fce81f179d3977fe2");
        hashes.put("pushTargetGone","ea203e131665748e7e29a9e590a8b981a9ca729348ef0915847d9f3f2e685ab8");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=e.getAsJsonObject();cards.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));
        }
        for(Player p:Arrays.asList(one,two))p.dangerouslySetController(new forge.ai.PlayerControllerAi(game,p,p.getLobbyPlayer()){
            @Override public byte chooseColor(String message,SpellAbility sa,forge.card.ColorSet options){assertEquals(sa.getHostCard().getName(),"Lotus Petal");assertTrue(options.hasAnyColor(forge.card.MagicColor.BLUE));return forge.card.MagicColor.BLUE;}
        });
        JsonArray casts=new JsonArray(),resolutions=new JsonArray(),targets=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){
                assertEquals(raw.getAsString(),"Pass");if(++passes==2){assertFalse(game.getStack().isEmpty());game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();resolutions.add(projection(game,one,two));passes=0;}continue;
            }
            passes=0;JsonObject action=raw.getAsJsonObject();
            if(action.has("TapLand")){
                JsonObject spec=action.getAsJsonObject("TapLand");Card card=cards.get(spec.get("source").getAsInt()-1);SpellAbility ability=card.getManaAbilities().get(0);ability.setActivatingPlayer(actor);
                assertTrue(ability.isManaAbility());assertTrue(ability.canPlay());assertTrue(ability.checkRestrictions(card,actor));assertTrue(ComputerUtil.playNoStack(actor,ability,game,false));game.getAction().checkStateEffects(false,new HashSet<>());continue;
            }
            assertTrue(action.has("Cast"));JsonObject spec=action.getAsJsonObject("Cast");Card card=cards.get(spec.get("spell").getAsInt()-1),target=cards.get(spec.getAsJsonObject("target").get("Object").getAsInt()-1);
            SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(actor);assertTrue(spell.canPlay());assertTrue(spell.checkRestrictions(card,actor));
            List<String> candidates=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))if(spell.canTarget(c))candidates.add(label(c,one));Collections.sort(candidates);
            JsonObject request=new JsonObject();request.addProperty("spell",card.getName());request.addProperty("actor",actor==one?"One":"Two");request.add("candidates",new Gson().toJsonTree(candidates));request.addProperty("selected",label(target,one));targets.add(request);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{playing.resetTargets();playing.setTargetCard(target);assertTrue(game.getStack().hasLegalTargeting(playing));}));casts.add(projection(game,one,two));
        }
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result));
    }
    private String label(Card c,Player one){return c.getName()+"|"+(c.getOwner()==one?"One":"Two")+"|"+(c.getController()==one?"One":"Two");}
    private JsonObject normalize(Player player) {
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Hand))hand.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Graveyard))graveyard.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Battlefield)) {
            battlefield.add(card.getName()+"|"+card.isTapped());
            if(card.isCreature())creatures.add(card.getName()+"|"+card.getNetPower()+"|"+card.getNetToughness()+"|"+card.getDamage());
        }
        Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);Collections.sort(creatures);
        Gson gson=new Gson();JsonObject result=new JsonObject();result.addProperty("life",player.getLife());
        List<String> exile=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Exile))exile.add(card.getName());
        Collections.sort(exile);result.add("exile",gson.toJsonTree(exile));
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));return result;
    }

}
