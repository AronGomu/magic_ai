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

/** Frozen prefixes are observed at native priority callbacks, before later step mana clearing. */
@RunWith(Parameterized.class)
public class MagicAiManaAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject after,finished;
    public MagicAiManaAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private static class TracePlayer extends TestPlayer {
        private final MagicAiManaAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiManaAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}
    }
    @Override protected TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range){return new TracePlayer(name,range,this);}
    private JsonObject projection(mage.game.Game game){
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));result.add("players",players);
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+(p.getOwnerId().equals(playerA.getId())?"One":"Two")+"|"+(p.getControllerId().equals(playerA.getId())?"One":"Two"));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));List<String> controllers=new ArrayList<>();for(mage.game.stack.StackObject item:game.getStack())controllers.add(item.getControllerId().equals(playerA.getId())?"One":"Two");Collections.reverse(controllers);result.add("stack_controllers",new Gson().toJsonTree(controllers));JsonArray mana=new JsonArray();for(Player p:Arrays.asList(one,two)){mage.players.ManaPool pool=p.getManaPool();mana.add(new Gson().toJsonTree(new int[]{pool.getWhite(),pool.getBlue(),pool.getBlack(),pool.getRed(),pool.getGreen(),pool.getColorless()}));}result.add("mana",mana);return result;
    }
    private void capture(mage.game.Game game){
        if(name==null)return;
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        mage.players.ManaPool p=one.getManaPool();int amount=p.getWhite()+p.getBlue()+p.getBlack()+p.getRed()+p.getGreen()+p.getColorless();
        if(after==null && amount>0 && game.getStack().isEmpty())after=projection(game);
        if(after!=null && finished==null){
            boolean done=!name.contains("Casts")||name.equals("petalCastsBolt")&&two.getLife()==17;
            if(name.equals("tombCastsOrb"))for(Permanent permanent:game.getBattlefield().getAllActivePermanents())if(permanent.getName().equals("Torpor Orb"))done=true;
            if(done&&game.getStack().isEmpty()){finished=projection(game);finished.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.hasEnded()?"Draw":"Active");}
        }
    }
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();
        name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("petalBlack","e6df9edda28ac395ebe89c4e7665125f38e0ed0da6b0b18a0691d2615f69e354");
        hashes.put("petalBlue","cabb5dda60df4e587d719b2984f12a3918d3a47068e763874abaa31ecff66b26");
        hashes.put("petalCastsBolt","f0bc0dbc2e55583c2bb0fde88bc3136fc996c8745ea341ad5ad5c06c85b336b9");
        hashes.put("petalGreen","8e9364caa6780a8cd0ac73ed95a1d9793ab355f4c935a7e6004e238e60bfb916");
        hashes.put("petalRed","84168429405cb7dfc423bfda223739a7e125de896053cf9c1e104185a860d23b");
        hashes.put("petalWhite","5e5472e5f84aaed1832dc82f894db615b8698990c006c88d6afdf89dce9f6954");
        hashes.put("tombCastsOrb","65f4eced155f9c00c58de078d2677a7e16311297f5974789052f45557335e11d");
        hashes.put("tombTwoColorless","81d771749290fa320d2c35849a81bdcdd6b78175b160e46c745e2948a6ea0b3e");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),playerA,o.get("card").getAsString());}
        if(name.equals("petalCastsBolt")){castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lotus Petal");waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN);}
        if(name.startsWith("petal")){
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}, Sacrifice");setChoice(playerA,name.equals("petalCastsBolt")?"Red":name.substring(5));
            if(name.equals("petalCastsBolt"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",playerB);
        }else{
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {C}{C}");
            if(name.equals("tombCastsOrb"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Torpor Orb");
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();assertNotNull("Activation prefix missing",after);assertNotNull("Final prefix missing",finished);
        JsonObject result=finished.deepCopy();result.add("after_activation",after);result.addProperty("scenario",name);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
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
