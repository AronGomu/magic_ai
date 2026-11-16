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

/** Project-owned Wasteland fixtures. Exact input hashes bind the scripted decisions.
 * Compares activation and final public states, not complete priority equivalence. */
@RunWith(Parameterized.class)
public class MagicAiLandAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject activationProjection;
    public MagicAiLandAdapterTest(Path input) { this.input=input; }
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final java.util.function.Consumer<mage.game.Game> capture;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,java.util.function.Consumer<mage.game.Game> capture) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.capture=capture;
        }
        TracePlayer(TracePlayer other) {super(other);this.capture=other.capture;}
        @Override public boolean priority(mage.game.Game game) {
            capture.accept(game);boolean result=super.priority(game);capture.accept(game);return result;
        }
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {
        return new TracePlayer(name,range,this::captureActivation);
    }
    private void captureActivation(mage.game.Game game) {
        if(activationProjection!=null || game.getStack().size()!=1)return;
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        if(one.getGraveyard().getCards(game).stream().noneMatch(c->c.getName().equals("Wasteland")))return;
        // All three scenarios schedule this before any response or search choice.
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        activationProjection=new JsonObject();activationProjection.add("players",players);activationProjection.add("library_sizes",sizes);activationProjection.addProperty("stack_size",game.getStack().size());
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();

        String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("fetchRespondsToWasteland","e62092d53bce51b55383f57fbc434acbf92e3e5974681187767a5649468ff5ae");
        hashes.put("stifleWasteland","ff6fb4ee2a612a1765a8a66caba7ad2eb93c812cca2d40d8f76d6fcb48b90e50");
        hashes.put("wastelandDestroysDual","ebca9de91a7494d096855e6dba5490a8791ada7920cdb1004ddc9f7210d2a171");

        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString()); // Reject any unimplemented input changes.
        boolean counter=name.equals("stifleWasteland"), fetch=name.equals("fetchRespondsToWasteland");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        addCard(Zone.BATTLEFIELD,playerA,"Wasteland");
        if(fetch) {
            addCard(Zone.BATTLEFIELD,playerB,"Flooded Strand");
            addCard(Zone.LIBRARY,playerB,"Tundra");
        } else addCard(Zone.BATTLEFIELD,playerB,"Tundra");
        if(counter) {addCard(Zone.BATTLEFIELD,playerB,"Island");addCard(Zone.HAND,playerB,"Stifle");}
        activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}, Sacrifice",fetch?"Flooded Strand":"Tundra");
        if(counter) castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability ({T}, Sacrifice");
        if(fetch) {
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerB,"{T}, Pay 1 life");
            addTarget(playerB,"Tundra");
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        JsonArray players=new JsonArray();players.add(normalize(currentGame.getPlayer(playerA.getId())));players.add(normalize(currentGame.getPlayer(playerB.getId())));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",currentGame.getStack().size());
        JsonArray sizes=new JsonArray();sizes.add(currentGame.getPlayer(playerA.getId()).getLibrary().size());sizes.add(currentGame.getPlayer(playerB.getId()).getLibrary().size());result.add("library_sizes",sizes);
        assertNotNull("Activation checkpoint not observed",activationProjection);result.add("after_activation",activationProjection);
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
