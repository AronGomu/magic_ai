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

/** Scripted player choices and bounded shuffle outcomes; all effects are original XMage code. */
@RunWith(Parameterized.class)
public class MagicAiCantripAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject afterCast,orderRequest,returnRequest,shuffleRequest,beforeLoss;
    private final List<String> returned=new ArrayList<>();
    private int shuffleCalls;
    public MagicAiCantripAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private String name() {return input.getFileName().toString().replace(".json","");}
    private List<String> ordered() {
        switch(name()) {
            case "ponderEmpty":return Collections.emptyList();
            case "ponderShort":case "brainstormOne":return Arrays.asList("Forest");
            case "ponderExplicitShuffle":return Arrays.asList("Forest","Mountain","Grizzly Bears");
            case "brainstormReturn":return Arrays.asList("Craw Wurm","Mountain");
            case "brainstormShort":return Arrays.asList("Craw Wurm","Forest");
            default:return Arrays.asList("Grizzly Bears","Forest","Mountain");
        }
    }
    private List<String> finalLibrary() {
        switch(name()) {
            case "ponderEmpty":case "ponderShort":return Collections.emptyList();
            case "ponderReorder":return Arrays.asList("Forest","Mountain","Craw Wurm");
            case "ponderShuffle":return Arrays.asList("Craw Wurm","Forest","Grizzly Bears");
            case "ponderExplicitShuffle":return Arrays.asList("Grizzly Bears","Forest");
            case "brainstormReturn":return Arrays.asList("Craw Wurm","Mountain","Child of Night");
            default:return ordered();
        }
    }
    private boolean shuffled() {return name().equals("ponderShuffle") || name().equals("ponderExplicitShuffle");}

    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiCantripAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiCantripAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public void lookAtCards(mage.abilities.Ability source,String name,mage.cards.Cards cards,mage.game.Game game) {
            assertEquals("Ponder",source.getSourceObject(game).getName());assertEquals(trace.playerA.getId(),getId());
            if(!cards.isEmpty()) {
                assertNull(trace.orderRequest);trace.orderRequest=new JsonObject();trace.orderRequest.addProperty("actor","One");
                List<String> looked=trace.library(this,game).stream().limit(cards.size()).collect(Collectors.toList());
                assertEquals(new HashSet<>(looked),cards.getCards(game).stream().map(Card::getName).collect(Collectors.toSet()));
                trace.orderRequest.add("cards",new Gson().toJsonTree(looked));
            }
            super.lookAtCards(source,name,cards,game);
        }
        @Override public boolean chooseUse(mage.constants.Outcome outcome,String message,String secondMessage,String trueText,String falseText,mage.abilities.Ability source,mage.game.Game game) {
            assertEquals("Ponder",source.getSourceObject(game).getName());assertEquals(trace.playerA.getId(),getId());assertNull(trace.shuffleRequest);
            boolean result=super.chooseUse(outcome,message,secondMessage,trueText,falseText,source,game);
            trace.shuffleRequest=new JsonObject();trace.shuffleRequest.addProperty("actor","One");trace.shuffleRequest.addProperty("shuffle",result);
            List<String> order=trace.library(this,game).stream().limit(3).collect(Collectors.toList());assertEquals(trace.ordered(),order);
            if(trace.orderRequest!=null)trace.orderRequest.add("selected",new Gson().toJsonTree(order));
            return result;
        }
        @Override public boolean chooseTarget(mage.constants.Outcome outcome,mage.target.Target target,mage.abilities.Ability source,mage.game.Game game) {
            assertEquals("Brainstorm",source.getSourceObject(game).getName());assertEquals(trace.playerA.getId(),getId());
            if(trace.returnRequest==null) {
                trace.returnRequest=new JsonObject();trace.returnRequest.addProperty("actor","One");
                List<String> candidates=getHand().getCards(game).stream().map(Card::getName).sorted().collect(Collectors.toList());
                trace.returnRequest.add("cards",new Gson().toJsonTree(candidates));
                assertFalse(game.hasEnded());
            }
            boolean result=super.chooseTarget(outcome,target,source,game);assertTrue(result);
            trace.returned.add(0,game.getCard(target.getFirstTarget()).getName());return result;
        }
        @Override public boolean lost(mage.game.Game game) {
            assertEquals(trace.playerA.getId(),getId());assertNull(trace.beforeLoss);
            trace.beforeLoss=trace.projection(game);assertEquals(trace.finalLibrary(),trace.library(this,game));
            return super.lost(game);
        }
        @Override public void shuffleLibrary(mage.abilities.Ability source,mage.game.Game game) {
            assertTrue(trace.shuffled());assertEquals(trace.playerA.getId(),getId());trace.shuffleCalls++;
            int[] draws=trace.name().equals("ponderShuffle")?new int[]{0,1,0}:new int[]{0,0};
            long seed=0;while(true) {Random random=new Random(seed);boolean match=true;for(int i=0;i<draws.length;i++)if(random.nextInt(draws.length+1-i)!=draws[i])match=false;if(match)break;seed++;}
            mage.util.RandomUtil.setSeed(seed);super.shuffleLibrary(source,game);
            List<String> expected=new ArrayList<>();expected.add("Mountain");expected.addAll(trace.finalLibrary());assertEquals(expected,trace.library(this,game));
        }
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {return new TracePlayer(name,range,this);}
    private List<String> library(Player p,mage.game.Game game) {return p.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());}
    private void capture(mage.game.Game game) {if(afterCast==null && game.getStack().size()==1)afterCast=projection(game);}
    private JsonObject projection(mage.game.Game game) {
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("brainstormOne","4b095b71196b609fe57b7b81278eb7b3b999a1da84ca0d450a776ee3099f7a7b");
        hashes.put("brainstormReturn","14ac3c55cb913f793f938c45a5c362f2c380bad6953899cd5a1a915ba4b05a84");
        hashes.put("brainstormShort","088efcae47e4532254c50f4705478ec8a1333e798eb1d4f41350046cf2285207");
        hashes.put("ponderEmpty","c49672a051cdd267e802d482be88e8777d672d2edf8326f3a3665daa72037956");
        hashes.put("ponderExplicitShuffle","e23567009c4fe0ebbb74122a1a799dc802b991b6db26137dbe4686fda3439948");
        hashes.put("ponderReorder","77d50f1c7101f468b45b537357c85c3639b4a121c2dc524488448a9e07fee714");
        hashes.put("ponderShort","3b2da38f619b1a8c75509992800836d8df22b533a65ab095ac454878782edcf5");
        hashes.put("ponderShuffle","713e966f5743ccef83334b9f7fe4d2cdf1b1ebbec5837f182df20b2dd5b3ee1e");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));assertEquals(hashes.get(name()),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();List<JsonObject> library=new ArrayList<>();
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();if(object.get("zone").getAsString().equals("Library")) {library.add(object);continue;}
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),playerA,object.get("card").getAsString());
        }
        Collections.reverse(library);for(JsonObject object:library)addCard(Zone.LIBRARY,playerA,object.get("card").getAsString());
        boolean ponder=name().startsWith("ponder");castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,ponder?"Ponder":"Brainstorm");
        List<String> bottomFirst=new ArrayList<>(ordered());Collections.reverse(bottomFirst);
        if(ponder) {
            for(int i=0;i+1<bottomFirst.size();i++)setChoice(playerA,bottomFirst.get(i));
            setChoice(playerA,shuffled()?"Yes":"No");
        } else for(String card:bottomFirst)addTarget(playerA,card);
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        JsonObject result=projection(currentGame);result.addProperty("scenario",name());assertNotNull(afterCast);result.add("after_cast",afterCast);
        if(!ponder) {assertNotNull(returnRequest);assertEquals(ordered(),returned);returnRequest.add("selected",new Gson().toJsonTree(returned));}
        assertEquals(shuffled()?1:0,shuffleCalls);if(beforeLoss==null)assertEquals(finalLibrary(),library(currentGame.getPlayer(playerA.getId()),currentGame));
        result.add("before_loss",beforeLoss==null?JsonNull.INSTANCE:beforeLoss);
        result.add("order_request",orderRequest==null?JsonNull.INSTANCE:orderRequest);result.add("return_request",returnRequest==null?JsonNull.INSTANCE:returnRequest);result.add("shuffle_request",shuffleRequest==null?JsonNull.INSTANCE:shuffleRequest);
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
