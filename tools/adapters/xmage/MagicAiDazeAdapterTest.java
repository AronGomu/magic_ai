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

/** Project-owned Daze fixtures. Exact input hashes bind the scripted decisions.
 * Compares alternative-cast and final public states, not complete priority equivalence. */
@RunWith(Parameterized.class)
public class MagicAiDazeAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject castProjection;
    private JsonObject paymentRequest;
    public MagicAiDazeAdapterTest(Path input) { this.input=input; }
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final boolean pay;
        private final java.util.function.Consumer<mage.game.Game> capture;
        private final java.util.function.Consumer<java.util.UUID> payment;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,boolean pay,java.util.function.Consumer<mage.game.Game> capture,java.util.function.Consumer<java.util.UUID> payment) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.pay=pay;this.capture=capture;this.payment=payment;
        }
        TracePlayer(TracePlayer other) {super(other);this.pay=other.pay;this.capture=other.capture;this.payment=other.payment;}
        @Override public boolean priority(mage.game.Game game) {
            capture.accept(game);boolean result=super.priority(game);capture.accept(game);return result;
        }
        @Override public boolean chooseUse(mage.constants.Outcome outcome,String message,String second,String trueText,String falseText,mage.abilities.Ability source,mage.game.Game game) {
            if("Pay {1}?".equals(message)) {payment.accept(getId());return pay;}
            return super.chooseUse(outcome,message,second,trueText,falseText,source,game);
        }
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {
        return new TracePlayer(name,range,input.getFileName().toString().equals("dazePaidWithLandMana.json"),this::captureCast,id->{
            assertEquals(playerA.getId(),id);assertNull("Repeated tax choice",paymentRequest);
            paymentRequest=new JsonObject();paymentRequest.addProperty("actor","One");paymentRequest.addProperty("generic",1);
        });
    }
    private void captureCast(mage.game.Game game) {
        if(castProjection!=null || game.getStack().size()!=2)return;
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        if(two.getHand().getCards(game).stream().noneMatch(c->c.getName().equals("Island")))return;
        // All three scenarios schedule this before any response or search choice.
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        castProjection=new JsonObject();castProjection.add("players",players);castProjection.add("library_sizes",sizes);castProjection.addProperty("stack_size",game.getStack().size());
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();

        String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("dazeDeclined","e0efde9692e863f609e5d49cc395f5f5fa236e79e493650021a407adeb08a27f");
        hashes.put("dazePaidWithLandMana","d1f67a25c6ed983a2065704c9ea03690466a5554ade748990f8cb2decd6ddbbc");

        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString()); // Reject any unimplemented input changes.
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        addCard(Zone.BATTLEFIELD,playerA,"Mountain");addCard(Zone.BATTLEFIELD,playerA,"Forest");
        addCard(Zone.HAND,playerA,"Lightning Bolt");
        addCard(Zone.BATTLEFIELD,playerB,"Island");addCard(Zone.HAND,playerB,"Daze");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",playerB);
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Daze","Lightning Bolt");
        setChoice(playerB,"Cast with alternative cost:");setChoice(playerB,"Island");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        JsonArray players=new JsonArray();players.add(normalize(currentGame.getPlayer(playerA.getId())));players.add(normalize(currentGame.getPlayer(playerB.getId())));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",currentGame.getStack().size());
        JsonArray sizes=new JsonArray();sizes.add(currentGame.getPlayer(playerA.getId()).getLibrary().size());sizes.add(currentGame.getPlayer(playerB.getId()).getLibrary().size());result.add("library_sizes",sizes);
        assertNotNull("Alternative cast checkpoint not observed",castProjection);result.add("after_cast",castProjection);
        assertNotNull("Tax choice not observed",paymentRequest);result.add("payment_request",paymentRequest);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);
        Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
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
