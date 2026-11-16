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

/** Exact-input Heat bridge; original conditional damage and cast-trigger rules. */
@RunWith(Parameterized.class)
public class MagicAiHeatAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject afterCast, afterTrigger, surveilRequest;
    public MagicAiHeatAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiHeatAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiHeatAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;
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
        boolean trigger=!input.getFileName().toString().equals("heatNoDelirium.json");
        if(afterCast==null && game.getStack().size()==(trigger?2:1) && game.getPlayer(playerB.getId()).getHand().size()==(input.getFileName().toString().equals("heatStifled.json")?1:0)) {
            assertNull(surveilRequest);afterCast=projection(game);
        }
        if(trigger && afterCast!=null && afterTrigger==null && game.getStack().size()==1) {
            boolean finished=surveilRequest!=null || game.getPlayer(playerB.getId()).getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Stifle"));
            if(finished)afterTrigger=projection(game);
        }
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("heatNoDelirium","6f3b9e70558e8df781e27f59bd339fa9d8bb5ac146c44b05ed45cf4119413668");
        hashes.put("heatStifled","f5525ec3337841872c92a08e8e8e31e85dbb9383760bf91bd4f1fa901fb95d05");
        hashes.put("heatSurveilDelirium","0e51592540cdbbbb99b183bd2b9376de93a86b8e849eb3577ca496021810d956");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean trigger=!name.equals("heatNoDelirium"),counter=name.equals("heatStifled");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        // Current exact fixtures each have zero or one library card.
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();org.mage.test.player.TestPlayer owner=object.get("owner").getAsString().equals("One")?playerA:playerB;
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),owner,object.get("card").getAsString());
        }
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Unholy Heat","Craw Wurm");
        if(counter)castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability (Whenever you cast a noncreature spell");
        else if(trigger)addTarget(playerA,"Lightning Bolt");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);
        assertNotNull("Cast checkpoint missing",afterCast);result.add("after_cast",afterCast);
        if(trigger) {assertNotNull("Trigger checkpoint missing",afterTrigger);result.add("after_trigger",afterTrigger);}
        if(counter || !trigger)assertNull(surveilRequest);else assertNotNull(surveilRequest);
        result.add("surveil_request",surveilRequest==null?JsonNull.INSTANCE:surveilRequest);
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
