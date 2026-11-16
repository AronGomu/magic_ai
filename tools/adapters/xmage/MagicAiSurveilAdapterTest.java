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

/** Project-owned exact-input scenarios; original cards, entry rules and surveil effects. */
@RunWith(Parameterized.class)
public class MagicAiSurveilAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject entryProjection, surveilRequest;
    private int shuffleCalls;
    public MagicAiSurveilAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiSurveilAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiSurveilAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.captureEntry(game);boolean result=super.priority(game);trace.captureEntry(game);return result;
        }
        @Override public void shuffleLibrary(mage.abilities.Ability source,mage.game.Game game) {
            if(trace.input.getFileName().toString().equals("fetchThenSurveil.json") && getId().equals(trace.playerA.getId())) {
                assertEquals(Arrays.asList("Lightning Bolt","Island"),trace.library(this,game));
                // XMage uses one Fisher-Yates bounded draw here. Select a seed
                // proven to emit the fixture's j=0, then assert the real outcome.
                long seed=0;while(new Random(seed).nextInt(2)!=0)seed++;
                mage.util.RandomUtil.setSeed(seed);
                super.shuffleLibrary(source,game);
                assertEquals(Arrays.asList("Island","Lightning Bolt"),trace.library(this,game));
                trace.shuffleCalls++;
            } else super.shuffleLibrary(source,game);
        }
        @Override public Player.SurveilResult doSurveil(int value,mage.abilities.Ability source,mage.game.Game game) {
            assertNull(trace.surveilRequest);assertEquals(1,value);
            trace.surveilRequest=new JsonObject();trace.surveilRequest.addProperty("actor",getId().equals(trace.playerA.getId())?"One":"Two");
            List<String> cards=trace.library(this,game).stream().limit(value).collect(Collectors.toList());
            trace.surveilRequest.add("cards",new Gson().toJsonTree(cards));
            return super.doSurveil(value,source,game);
        }
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {
        return new TracePlayer(name,range,this);
    }
    private List<String> library(Player p,mage.game.Game game) {
        return p.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }
    private JsonObject projection(mage.game.Game game) {
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    private void captureEntry(mage.game.Game game) {
        if(entryProjection!=null || game.getStack().size()!=1)return;
        List<Permanent> lands=game.getBattlefield().getAllActivePermanents(playerA.getId()).stream().filter(p->p.getName().equals("Thundering Falls")).collect(Collectors.toList());
        if(lands.isEmpty())return;
        assertTrue(lands.get(0).isTapped());assertNull(surveilRequest);
        entryProjection=projection(game);
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("fetchThenSurveil","36cb4e802d7c389c032e1fc108265e9038cbc2e69f824420f18160e8a0c549cf");
        hashes.put("stifleSurveil","ccb1bbe819d3a7ff91ade8352ce917ba63ce3f43cb2991e4cfb29b0eb4d88171");
        hashes.put("surveilKeepTop","327e8eb8e070c65a6e325b061b0c526c02a55d21efd5359aaf901b1a09212227");
        hashes.put("surveilToGraveyard","069e51f09b024cd648bd82a2755432eb8863a59b67576860b61d1ac41cd21a2f");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean fetch=name.equals("fetchThenSurveil"),counter=name.equals("stifleSurveil"),keep=name.equals("surveilKeepTop");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        if(!counter)addCard(Zone.LIBRARY,playerA,"Island");
        addCard(Zone.LIBRARY,playerA,"Lightning Bolt");
        if(fetch) {
            addCard(Zone.LIBRARY,playerA,"Thundering Falls");addCard(Zone.BATTLEFIELD,playerA,"Scalding Tarn");
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}, Pay 1 life");addTarget(playerA,"Thundering Falls");
        } else {
            addCard(Zone.HAND,playerA,"Thundering Falls");playLand(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Thundering Falls");
        }
        if(counter) {
            addCard(Zone.BATTLEFIELD,playerB,"Island");addCard(Zone.HAND,playerB,"Stifle");
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability (When {this} enters");
        } else addTarget(playerA,keep?org.mage.test.player.TestPlayer.TARGET_SKIP:fetch?"Island":"Lightning Bolt");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("Entry checkpoint not observed",entryProjection);assertEquals(fetch?1:0,shuffleCalls);
        if(counter)assertNull(surveilRequest);else assertNotNull(surveilRequest);
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_entry",entryProjection);result.add("surveil_request",surveilRequest==null?JsonNull.INSTANCE:surveilRequest);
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
