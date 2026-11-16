package org.mage.test.magicai;
import com.google.gson.*;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;
/** Original Price of Progress execution: cast/final state and terminal outcomes. */
@RunWith(Parameterized.class)
public class MagicAiPriceAdapterTest extends CardTestPlayerBase {
    private final Path input;private JsonObject afterCast,beforeLoss;private boolean initialStateApplied;
    public MagicAiPriceAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final java.util.function.Consumer<mage.game.Game> capture,loss;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,java.util.function.Consumer<mage.game.Game> capture,java.util.function.Consumer<mage.game.Game> loss){super(new org.mage.test.player.TestComputerPlayer(name,range));this.capture=capture;this.loss=loss;}
        TracePlayer(TracePlayer other){super(other);capture=other.capture;loss=other.loss;}
        @Override public boolean priority(mage.game.Game game){capture.accept(game);boolean r=super.priority(game);capture.accept(game);return r;}
        @Override public boolean lost(mage.game.Game game){loss.accept(game);return super.lost(game);}
        @Override public org.mage.test.player.TestPlayer copy(){return new TracePlayer(this);}
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range){return new TracePlayer(name,range,this::capture,game->{if(beforeLoss==null)beforeLoss=projection(game);});}
    private void capture(mage.game.Game game){
        // SetupObject describes an existing untapped battlefield permanent, not an entry event.
        // XMage's setup helper applies this land's enter-tapped replacement; restore the fixture
        // state once, before the first priority action, without triggering an untap event.
        if(!initialStateApplied){for(Permanent p:game.getBattlefield().getAllActivePermanents())if(p.getName().equals("Thundering Falls"))p.setTapped(false);initialStateApplied=true;}
        if(afterCast!=null||game.getStack().size()!=1)return;for(mage.game.stack.StackObject item:game.getStack())if(item.getName().equals("Price of Progress")){afterCast=projection(game);return;}}
    private JsonObject projection(mage.game.Game game){
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));r.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());r.add("library_sizes",sizes);r.addProperty("stack_size",game.getStack().size());return r;
    }
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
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
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        JsonObject setup=scenario.getAsJsonObject("setup");setLife(playerA,setup.getAsJsonArray("life").get(0).getAsInt());setLife(playerB,setup.getAsJsonArray("life").get(1).getAsInt());
        for(JsonElement e:setup.getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();Zone zone=Zone.valueOf(o.get("zone").getAsString().toUpperCase());org.mage.test.player.TestPlayer owner=o.get("owner").getAsString().equals("One")?playerA:playerB;if(zone==Zone.BATTLEFIELD)addCard(zone,owner,o.get("card").getAsString(),1,false);else addCard(zone,owner,o.get("card").getAsString());}
        org.mage.test.player.TestPlayer caster=name.equals("priceOpponentTurn")?playerB:playerA;
        activateAbility(1,PhaseStep.PRECOMBAT_MAIN,caster,"{T}: Add {R}");activateAbility(1,PhaseStep.PRECOMBAT_MAIN,caster,"{T}: Add {R}");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,"Price of Progress");
        if(name.equals("priceWastelandResponse"))activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerB,"{T}, Sacrifice","Volcanic Island");
        if(name.equals("priceCountered"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Counterspell","Price of Progress");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull(afterCast);JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_cast",afterCast);result.add("before_loss",beforeLoss==null?JsonNull.INSTANCE:beforeLoss);
        Player one=currentGame.getPlayer(playerA.getId()),two=currentGame.getPlayer(playerB.getId());result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":currentGame.hasEnded()?"Draw":"Active");
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player) {return normalize(player,currentGame);}
    private JsonObject normalize(Player player,mage.game.Game game) {
        JsonObject result=new JsonObject();
        result.addProperty("life",player.getLife());
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getHand().getCards(game))hand.add(card.getName());
        for(Card card:player.getGraveyard().getCards(game))graveyard.add(card.getName());
        for(Permanent permanent:game.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName()+"|"+permanent.isTapped());
            if(permanent.isCreature(game))creatures.add(permanent.getName()+"|"+permanent.getPower().getValue()+"|"+permanent.getToughness().getValue()+"|"+permanent.getDamage());
        }
        Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        return result;
    }

}
