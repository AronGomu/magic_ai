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

/** Project-owned Swords to Plowshares fixtures. Exact input hashes bind the scripted decisions.
 * Compares after-cast and final public states, not complete priority equivalence. */
@RunWith(Parameterized.class)
public class MagicAiRemovalAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject castProjection;
    public MagicAiRemovalAdapterTest(Path input) { this.input=input; }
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
        return new TracePlayer(name,range,this::captureCast);
    }
    private void captureCast(mage.game.Game game) {
        if(castProjection!=null || game.getStack().size()!=1)return;
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        if(one.getHand().getCards(game).stream().anyMatch(c->c.getName().equals("Swords to Plowshares")))return;
        // Observe the first spell on the stack before any response resolves.
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        castProjection=new JsonObject();castProjection.add("players",players);castProjection.add("library_sizes",sizes);castProjection.addProperty("stack_size",game.getStack().size());
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();

        String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("swordsBears","59e2adadd44a261e092f1e052d2619b32b9834da787c3cf9ebc3675d11ca4e82");
        hashes.put("swordsOwnWurm","5f39071dcf38e9d4196648910999f564e40a238261ff5055cf69b9591550d112");
        hashes.put("swordsTargetDiesInResponse","6d27f6b7fb2c7af3133042fe301f789b33365548c9193ccc86fc5c8b32884819");

        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString()); // Reject any unimplemented input changes.
        boolean self=name.equals("swordsOwnWurm"), response=name.equals("swordsTargetDiesInResponse");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        addCard(Zone.BATTLEFIELD,playerA,"Plains");addCard(Zone.HAND,playerA,"Swords to Plowshares");
        addCard(Zone.BATTLEFIELD,self?playerA:playerB,self?"Craw Wurm":"Grizzly Bears");
        if(response) {addCard(Zone.BATTLEFIELD,playerB,"Mountain");addCard(Zone.HAND,playerB,"Lightning Bolt");}
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Swords to Plowshares",self?"Craw Wurm":"Grizzly Bears");
        if(response) castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Lightning Bolt","Grizzly Bears");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        JsonArray players=new JsonArray();players.add(normalize(currentGame.getPlayer(playerA.getId())));players.add(normalize(currentGame.getPlayer(playerB.getId())));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",currentGame.getStack().size());
        JsonArray sizes=new JsonArray();sizes.add(currentGame.getPlayer(playerA.getId()).getLibrary().size());sizes.add(currentGame.getPlayer(playerB.getId()).getLibrary().size());result.add("library_sizes",sizes);
        assertNotNull("Cast checkpoint not observed",castProjection);result.add("after_cast",castProjection);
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
        List<String> exile=new ArrayList<>();
        for(Card card:game.getExile().getCardsOwned(game,player.getId()))exile.add(card.getName());
        Collections.sort(exile);result.add("exile",new Gson().toJsonTree(exile));
        Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        return result;
    }
}
