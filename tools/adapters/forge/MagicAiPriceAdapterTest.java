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
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;
/** Executes the original Price card and original response spells/abilities. */
public class MagicAiPriceAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private JsonObject projection(Game game,Player one,Player two){JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));r.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());r.add("library_sizes",sizes);r.addProperty("stack_size",game.getStack().size());return r;}
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("priceBasics","93c8060e9339d4c0db7ffddfc0820b4f3bf4d5364489ae4b5259d155f88c9638");
        hashes.put("priceCasterLoses","cdd26f4a5ddaccae0acb58010510d72da576fc298c9c0f26453a119f5bbc5e61");
        hashes.put("priceCountered","3d98d12c7b1b72ad6c48a98771767226bbe2c9157944e87cf4877422292f3e6b");
        hashes.put("priceDraw","056473e0a5c0a5a446c3461c4e19f6dc794ff588d271148fcd45ac23c05ba43b");
        hashes.put("priceDualTypes","25952d283af001128cef199c2c5fbe2e362be69b794a17543cf42d9ed2d6d533");
        hashes.put("priceMixed","df45434f7530ecd160d5c90b69129f5c1ad0b09bf459f2e2aa0b5ecc05ae0016");
        hashes.put("priceOpponentLoses","8a1ed62885bc2e66363e10eeec182f94cdfc43e095bb3c8aecc98a142e608e72");
        hashes.put("priceOpponentTurn","99255216ba6d121312ebf1890f51abb58f77ce118a940061d6a1f3fb99abea19");
        hashes.put("priceWastelandResponse","e584d0afd7c6b33d30300d0436939f8e7c6e58c034ad02e6db13b624e69d2e9a");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);JsonObject setup=scenario.getAsJsonObject("setup");one.setLife(setup.getAsJsonArray("life").get(0).getAsInt(),null);two.setLife(setup.getAsJsonArray("life").get(1).getAsInt(),null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();for(JsonElement e:setup.getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();Card c=addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString()));c.setSickness(false);cards.add(c);}
        JsonObject afterCast=null,beforeLoss=null;int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){game.getStack().resolveStack();if(one.getLife()<=0||two.getLife()<=0){assertNull(beforeLoss);assertFalse(game.isGameOver());beforeLoss=projection(game,one,two);}game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("TapForMana")||a.has("TapLand")){
                JsonObject spec=a.getAsJsonObject(a.has("TapForMana")?"TapForMana":"TapLand");Card land=cards.get(spec.get("source").getAsInt()-1);SpellAbility mana=land.getManaAbilities().stream().filter(m->m.getDescription().contains(a.has("TapLand")?"{U}":"{R}")).findFirst().orElseThrow();mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));continue;
            }
            if(a.has("ActivateLand")){
                JsonObject spec=a.getAsJsonObject("ActivateLand");Card land=cards.get(spec.get("source").getAsInt()-1),target=cards.get(spec.getAsJsonObject("target").get("Object").getAsInt()-1);SpellAbility ability=land.getSpellAbilities().stream().filter(s->s.getApi()==forge.game.ability.ApiType.Destroy).findFirst().orElseThrow();ability.setActivatingPlayer(actor);assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,ability,playing->{playing.resetTargets();playing.getTargets().add(target);}));continue;
            }
            JsonObject spec=a.getAsJsonObject(a.has("CastSpell")?"CastSpell":"Cast");Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(actor);SpellAbility target=game.getStack().isEmpty()?null:game.getStack().peekAbility();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{if(playing.usesTargeting()){assertNotNull(target);playing.resetTargets();playing.getTargets().add(target);}assertTrue(game.getStack().hasLegalTargeting(playing));}));
            if(card.getName().equals("Price of Progress")){assertFalse(spell.usesTargeting());afterCast=projection(game,one,two);}
        }
        assertNotNull(afterCast);JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_cast",afterCast);result.add("before_loss",beforeLoss==null?JsonNull.INSTANCE:beforeLoss);result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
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
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));return result;
    }

}
