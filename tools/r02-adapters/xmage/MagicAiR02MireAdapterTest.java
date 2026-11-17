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
public class MagicAiR02MireAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject entryProjection, surveilRequest, activationProjection, searchRequest;
    private int shuffleCalls;
    public MagicAiR02MireAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiR02MireAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiR02MireAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.captureActivation(game);trace.captureEntry(game);boolean result=super.priority(game);trace.captureActivation(game);trace.captureEntry(game);return result;
        }
        @Override public void shuffleLibrary(mage.abilities.Ability source,mage.game.Game game) {
            if( getId().equals(trace.playerA.getId())) {
                assertEquals(Arrays.asList("Lightning Bolt","Island","Mountain"),trace.library(this,game));
                // XMage uses two Fisher-Yates bounded draws here. Select a seed
                // proven to emit the fixture's j=0, then assert the real outcome.
                long seed=0;while(true) {Random r=new Random(seed);if(r.nextInt(3)==0 && r.nextInt(2)==0)break;seed++;}
                mage.util.RandomUtil.setSeed(seed);
                super.shuffleLibrary(source,game);
                assertEquals(Arrays.asList("Island","Mountain","Lightning Bolt"),trace.library(this,game));
                trace.shuffleCalls++;
            } else super.shuffleLibrary(source,game);
        }
        @Override public boolean chooseTarget(mage.constants.Outcome outcome,mage.cards.Cards cards,mage.target.TargetCard target,mage.abilities.Ability source,mage.game.Game game) {
            if(target.getOriginalTarget() instanceof mage.target.common.TargetCardInLibrary) {
                List<String> candidates=new ArrayList<>();
                for(java.util.UUID id:cards)if(target.canTarget(getId(),id,source,game))candidates.add(game.getCard(id).getName());Collections.sort(candidates);
                assertEquals(Arrays.asList("Mountain","Thundering Falls"),candidates);assertEquals(trace.playerA.getId(),getId());assertNull(trace.searchRequest);
                trace.searchRequest=new JsonObject();trace.searchRequest.addProperty("actor","One");trace.searchRequest.add("cards",new Gson().toJsonTree(candidates));trace.searchRequest.addProperty("selected","Thundering Falls");
            }
            boolean result=super.chooseTarget(outcome,cards,target,source,game);
            if(target.getOriginalTarget() instanceof mage.target.common.TargetCardInLibrary) {
                assertTrue(result);assertEquals(1,target.getTargets().size());
                trace.searchRequest.addProperty("selected",game.getCard(target.getFirstTarget()).getName());
            }
            return result;
        }
        @Override public Player.SurveilResult doSurveil(int value,mage.abilities.Ability source,mage.game.Game game) {
            assertNull(trace.surveilRequest);assertEquals(1,value);
            trace.surveilRequest=new JsonObject();trace.surveilRequest.addProperty("actor",getId().equals(trace.playerA.getId())?"One":"Two");
            List<String> cards=trace.library(this,game).stream().limit(value).collect(Collectors.toList());
            trace.surveilRequest.add("cards",new Gson().toJsonTree(cards));
            Player.SurveilResult result=super.doSurveil(value,source,game);
            assertTrue(result.hasSurveilled());
            List<String> grave=result.getCardsPutInGraveyard().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
            List<String> top=result.getCardsPutOnTop().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
            trace.surveilRequest.add("graveyard",new Gson().toJsonTree(grave));trace.surveilRequest.add("top",new Gson().toJsonTree(top));
            return result;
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
    private void captureActivation(mage.game.Game game) {
        Player one=game.getPlayer(playerA.getId());
        if(activationProjection==null && game.getStack().size()==1 && one.getLife()==19 && one.getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Bloodstained Mire"))) {
            assertNull(searchRequest);activationProjection=projection(game);
        }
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
        hashes.put("mireFallsKeep","338ff280ff9b7b9ce3b1acd2a409dfcdc14dc38dacf3f1bd1dad50e37a09b59a");
        hashes.put("mireFallsMill","f9c5bd934de9802f33899edcadc752d4fda2d0354374f484e6cdc9c20eed7cf0");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean fetch=true,counter=false,keep=name.equals("mireFallsKeep");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        addCard(Zone.LIBRARY,playerA,"Mountain");
        if(!counter)addCard(Zone.LIBRARY,playerA,"Island");
        addCard(Zone.LIBRARY,playerA,"Lightning Bolt");
        if(fetch) {
            addCard(Zone.LIBRARY,playerA,"Thundering Falls");addCard(Zone.BATTLEFIELD,playerA,"Bloodstained Mire");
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
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_entry",entryProjection);result.add("after_activation",activationProjection);result.add("search_request",searchRequest);assertNotNull(activationProjection);assertNotNull(searchRequest);result.add("surveil_request",surveilRequest==null?JsonNull.INSTANCE:surveilRequest);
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
