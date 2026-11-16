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
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;

/** Original Essence Warden entry triggers and life gain; derived from project-owned Thrull/Drake implementation with scripted optional targets and response timing.
 * Empty target candidate sets have no cross-engine prompt equivalence claim. */
@RunWith(Parameterized.class)
public class MagicAiEntryAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject afterEntry;private String entering;private int expectedCount,expectedStack;
    public MagicAiEntryAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private static class TracePlayer extends TestPlayer {
        private final MagicAiEntryAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiEntryAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}
    }
    @Override protected TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range){return new TracePlayer(name,range,this);}
    private JsonObject projection(mage.game.Game game){
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));result.add("players",players);
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+(p.getOwnerId().equals(playerA.getId())?"One":"Two")+"|"+(p.getControllerId().equals(playerA.getId())?"One":"Two"));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));List<String> controllers=new ArrayList<>();for(mage.game.stack.StackObject item:game.getStack())controllers.add(item.getControllerId().equals(playerA.getId())?"One":"Two");Collections.reverse(controllers);result.add("stack_controllers",new Gson().toJsonTree(controllers));return result;
    }
    private void capture(mage.game.Game game){
        if(afterEntry!=null||entering==null)return;
        int count=0;for(Permanent p:game.getBattlefield().getAllActivePermanents())if(p.getName().equals(entering))count++;
        if(count>=expectedCount && game.getStack().size()==expectedStack)afterEntry=projection(game);
    }
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("wardenAPNAP","35c1f8087a9fdb48bbcc342d27c659fd1d575f6aaa9c55a61feeb2f212ec0505");
        hashes.put("wardenDiesAfter","589e0c2269e61b3f4aa11cb15c9230e4879903bb1f79e4f21897ee2ebffb87fb");
        hashes.put("wardenDiesBefore","b1f1ce3d8aab5024d886163ed41c75a1b350cd0709535d994534bf3b2e3cc3ee");
        hashes.put("wardenEnteringThrull","ba9215ec4a58ed72c323d3f1e171e2195a3b8259b7f1fddc5bcedb5e51022971");
        hashes.put("wardenOpponent","76b2eebebf2b5579c608efbec11ead6e1c2162d14c0a44da139cb5ab080878d3");
        hashes.put("wardenOrb","b95aeb804c754d15c72d972b55178b90770c77617b292c8b38182c714c365ef8");
        hashes.put("wardenOwn","7071b5dacc42e616b526a3728ce0cfb69b3980086ece6eba997a96b936a26723");
        hashes.put("wardenSelf","da12036be5aee48d9f11d00a4375bfed2adf81d572f0374ce6b3a8e4afdeb1e7");
        hashes.put("wardenThrull","9ce5a804c7b1b2ec5a7e4f3f63df4ee33eb9ba5b1775b617a398a64875f672cf");
        hashes.put("wardenTokens","fc3c28e07c2e0f33ab99a06c95ac62e00746777733b338f4594dab54b572d99a");
        hashes.put("wardenTokensSuppressed","1f027e7f124a9a66aa3c6c71f669c225ff2357a9ee57b4a2907ac15cf4d9e4a3");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?playerA:playerB,o.get("card").getAsString());}
        entering=name.equals("wardenSelf")?"Essence Warden":name.equals("wardenEnteringThrull")?"Doorkeeper Thrull":name.startsWith("wardenTokens")?"Soldier Token":"Grizzly Bears";
        expectedCount=name.startsWith("wardenTokens")?2:1;
        expectedStack=scenario.getAsJsonArray("assertions").get(0).getAsJsonObject().get("stack_size").getAsInt();
        String mana=(name.startsWith("wardenTokens")||name.equals("wardenEnteringThrull"))?"{T}: Add {W}":"{T}: Add {G}";
        for(int i=0;i<(name.equals("wardenSelf")?1:2);i++)activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,mana);
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,name.startsWith("wardenTokens")?"Raise the Alarm":entering);
        if(name.equals("wardenDiesBefore"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt","Essence Warden","Grizzly Bears");
        if(name.equals("wardenDiesAfter"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt","Essence Warden","Whenever");
        if(name.equals("wardenTokens"))setChoice(playerA,"Whenever another creature enters");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("Entry checkpoint missing",afterEntry);JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_entry",afterEntry);result.add("nonempty_target_request",JsonNull.INSTANCE);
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
        List<String> exile=new ArrayList<>();
        for(Card card:game.getExile().getCardsOwned(game,player.getId()))exile.add(card.getName());
        Collections.sort(exile);result.add("exile",new Gson().toJsonTree(exile));
        Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        return result;
    }
}
