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

/** Exact-input bounce and Flow State bridge; original card effects and private choices. */
@RunWith(Parameterized.class)
public class MagicAiLessonAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject afterCast, afterInteraction, surveilRequest, selectionRequest;
    public MagicAiLessonAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiLessonAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiLessonAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public boolean chooseTarget(mage.constants.Outcome outcome,mage.cards.Cards cards,mage.target.TargetCard target,mage.abilities.Ability source,mage.game.Game game) {
            if(source.getSourceObject(game).getName().equals("Flow State")) {
                assertEquals(trace.playerA.getId(),getId());assertNull(trace.selectionRequest);
                assertEquals(target.getMinNumberOfTargets(),target.getMaxNumberOfTargets());
                List<String> looked=trace.library(this,game).stream().limit(cards.size()).collect(Collectors.toList());
                assertEquals(new HashSet<>(looked),cards.getCards(game).stream().map(Card::getName).collect(Collectors.toSet()));
                trace.selectionRequest=new JsonObject();trace.selectionRequest.addProperty("actor","One");trace.selectionRequest.addProperty("count",target.getMaxNumberOfTargets());trace.selectionRequest.add("cards",new Gson().toJsonTree(looked));
            }
            return super.chooseTarget(outcome,cards,target,source,game);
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
    private void capture(mage.game.Game game) {
        String name=input.getFileName().toString();
        boolean trigger=name.equals("flowSurveil.json");
        if(afterCast==null && game.getStack().size()==(trigger?2:1))afterCast=projection(game);
        if(afterCast!=null && afterInteraction==null && game.getStack().size()==1) {
            if(trigger && surveilRequest!=null)afterInteraction=projection(game);
            if(name.equals("bounceGone.json") && game.getPlayer(playerB.getId()).getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Lightning Bolt")))afterInteraction=projection(game);
        }
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("bounceGone","81c81a7a5839e4f70fd8e439ed4dd0091ab3c6f1c085077d251b48374df117d3");
        hashes.put("bounceOpponent","b1cb40a87f1b77962d3ee96b76b38abecdbe492c9ec16f99cba7734a418d83b6");
        hashes.put("bounceOwn","d275a95db003fc8de5aaab319fb5bd0dc1c156c8daf95d731bf9d205ebcf8dad");
        hashes.put("flowOne","660cfa5570f2e8088f0c57046b0ec3ac31d8ef217ad72781abcfddbc0b4a15c5");
        hashes.put("flowSurveil","f3ee9863470ed24e0d78f629f53e5d88f162b55d16a3008775f46d88a9343d5a");
        hashes.put("flowTwo","a9e0a4963a55ff1bc0ca4cd16958a94f07e0d50a613b6b799e6301b1c213b19f");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean flow=name.startsWith("flow"),trigger=name.equals("flowSurveil"),gone=name.equals("bounceGone");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        List<JsonObject> library=new ArrayList<>();
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();
            if(object.get("zone").getAsString().equals("Library")) {library.add(object);continue;}
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),object.get("owner").getAsString().equals("One")?playerA:playerB,object.get("card").getAsString());
        }
        Collections.reverse(library);
        for(JsonObject object:library)addCard(Zone.LIBRARY,object.get("owner").getAsString().equals("One")?playerA:playerB,object.get("card").getAsString());
        if(flow) {
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Flow State");
            if(trigger)addTarget(playerA,"Ponder");
            addTarget(playerA,name.equals("flowOne")?"Forest":"Forest^Mountain");
            if(name.equals("flowOne"))setChoice(playerA,"Grizzly Bears");
        } else {
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Boomerang Basics","Grizzly Bears");
            if(gone)castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Lightning Bolt","Grizzly Bears");
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);
        assertNotNull("Cast checkpoint missing",afterCast);result.add("after_cast",afterCast);
        if(trigger || gone) {assertNotNull("Interaction checkpoint missing",afterInteraction);result.add(trigger?"after_trigger":"after_response",afterInteraction);}
        if(trigger)assertNotNull(surveilRequest);else assertNull(surveilRequest);
        if(flow) {
            assertNotNull(selectionRequest);
            assertEquals(name.equals("flowOne")?Arrays.asList("Grizzly Bears","Mountain"):Arrays.asList("Grizzly Bears"),library(currentGame.getPlayer(playerA.getId()),currentGame));
        } else assertNull(selectionRequest);
        result.add("surveil_request",surveilRequest==null?JsonNull.INSTANCE:surveilRequest);
        result.add("selection_request",selectionRequest==null?JsonNull.INSTANCE:selectionRequest);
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
