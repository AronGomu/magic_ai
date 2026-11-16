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

/** Original Beanstalk entry and mana-value cast triggers; derived from project-owned Thrull/Drake implementation with scripted optional targets and response timing.
 * Empty target candidate sets have no cross-engine prompt equivalence claim. */
@RunWith(Parameterized.class)
public class MagicAiBeanstalkAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject afterEntry;private boolean entryCase;private int expectedStack;
    public MagicAiBeanstalkAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private static class TracePlayer extends TestPlayer {
        private final MagicAiBeanstalkAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiBeanstalkAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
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
        if(afterEntry!=null||name==null||game.getStack().size()!=expectedStack)return;
        boolean ready=false;
        if(entryCase){for(Permanent p:game.getBattlefield().getAllActivePermanents())if(p.getName().equals("Up the Beanstalk"))ready=true;}
        else {for(mage.game.stack.StackObject item:game.getStack())if(item.getName().equals("Force of Will")||item.getName().equals("Force of Negation"))ready=true;}
        if(ready)afterEntry=projection(game);
    }
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("beanEntry","943981420903842039e38f290d4271be97525b472b12dc76dd770b5ffc71aefd");
        hashes.put("beanEntryOrb","8d640cb05ccc57ae68aa434b6c4c894459e67cb05af394ff12de102d29fed7b9");
        hashes.put("beanEntryThrull","98a0fe3c56f6b7ec7a593bad137fb8ff16d3b163b9f0d318b06a3f37166c1c43");
        hashes.put("beanForceAlternate","d9e5a78589b483d6988c4bd52a9d0124e56b4e2f806ad0d9141d70246af7c704");
        hashes.put("beanForcePaid","ff293d07bc3daf93dc428551d297e77083f3f3787a1a2c0f9e919dc671e66cd7");
        hashes.put("beanMultipleForce","41cf9280c3f6cea0725605f8b74abca2a224e078089b98d0d09646b794786402");
        hashes.put("beanNegationAlternate","6cb81a8326e22c38a5ade97595a7bd6a9c5c7fb8fbd864807ce9d90c10f0048b");
        hashes.put("beanOpponentForce","7aaa3134d815479766f94ad07e20a109fbee6e606c5ba04fa0f89c2a244b8f8a");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?playerA:playerB,o.get("card").getAsString());}
        entryCase=name.startsWith("beanEntry");
        expectedStack=scenario.getAsJsonArray("assertions").get(0).getAsJsonObject().get("stack_size").getAsInt();
        if(entryCase){
            for(int i=0;i<2;i++)activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {G}");
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Up the Beanstalk");
        }else{
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",playerB);
            boolean normal=name.equals("beanForcePaid");
            String force=name.equals("beanNegationAlternate")?"Force of Negation":"Force of Will";
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,force,"Lightning Bolt","Lightning Bolt");
            if(!normal){setChoice(playerB,"Cast with alternative cost:");setChoice(playerB,"Brainstorm");}else{setChoice(playerB,"Cast with no alternative cost:");}
            if(name.equals("beanMultipleForce"))setChoice(playerB,"When {this} enters");
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("Entry checkpoint missing",afterEntry);JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_event",afterEntry);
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
