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

/** Project-owned fetch/Stifle fixtures. Hash-locked exact input shapes; library order is not compared;
 * final projection, not intermediate priority equivalence. */
@RunWith(Parameterized.class)
public class MagicAiFetchAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject activationProjection;
    public MagicAiFetchAdapterTest(Path input) { this.input=input; }
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    // The stock test driver's skip token rejects min-one qualified searches.
    // A player cancellation is legal (CR 701.23b); inject that choice only, not
    // a modified search effect or library state. Preserve the driver on copies.
    private static class SearchPlayer extends org.mage.test.player.TestPlayer {
        private final boolean decline;
        private final java.util.function.Consumer<mage.game.Game> capture;
        SearchPlayer(String name,mage.constants.RangeOfInfluence range,boolean decline,java.util.function.Consumer<mage.game.Game> capture) { super(new org.mage.test.player.TestComputerPlayer(name,range));this.decline=decline;this.capture=capture; }
        SearchPlayer(SearchPlayer other) {super(other);this.decline=other.decline;this.capture=other.capture;}
        @Override public boolean priority(mage.game.Game game) {
            capture.accept(game);boolean result=super.priority(game);capture.accept(game);return result;
        }
        @Override public org.mage.test.player.TestPlayer copy() {return new SearchPlayer(this);}
        @Override public boolean chooseTarget(mage.constants.Outcome outcome,mage.target.Target target,mage.abilities.Ability source,mage.game.Game game) {
            if(decline && target.getOriginalTarget() instanceof mage.target.common.TargetCardInLibrary)return false;
            return super.chooseTarget(outcome,target,source,game);
        }
        @Override public boolean chooseTarget(mage.constants.Outcome outcome,mage.cards.Cards cards,mage.target.TargetCard target,mage.abilities.Ability source,mage.game.Game game) {
            if(decline && target.getOriginalTarget() instanceof mage.target.common.TargetCardInLibrary)return false;
            return super.chooseTarget(outcome,cards,target,source,game);
        }
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {
        return new SearchPlayer(name,range,name.equals("PlayerA") && input.getFileName().toString().equals("floodedStrandFailToFind.json"),this::captureActivation);
    }
    private void captureActivation(mage.game.Game game) {
        if(activationProjection!=null || game.getStack().size()!=1 || game.getPlayer(playerA.getId()).getLife()!=19)return;
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        if(one.getGraveyard().getCards(game).stream().noneMatch(c->c.getName().equals("Flooded Strand")))return;
        // All three scenarios schedule this before any response or search choice.
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        activationProjection=new JsonObject();activationProjection.add("players",players);activationProjection.add("library_sizes",sizes);activationProjection.addProperty("stack_size",game.getStack().size());
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();

        String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("floodedStrandToTundra","523ebd3b7b1493a4a4f5fe4e923914a716a8a52676dcf66d55dd9781547e79eb");
        hashes.put("floodedStrandFailToFind","1cf0427b6bded08bb6a4ac95c90ec35d9a01df9c1aa79ad6e970b8a1e9b86af5");
        hashes.put("stifleFetchAbility","f41cff5d9bc7db113440e67463485be317aec58c92de8a7bbb19fe3ef4c3a862");

        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString()); // Reject any unimplemented input changes.
        boolean counter=name.equals("stifleFetchAbility"), fail=name.equals("floodedStrandFailToFind");
        removeAllCardsFromLibrary(playerA); removeAllCardsFromLibrary(playerB); skipInitShuffling();
        addCard(Zone.BATTLEFIELD,playerA,"Flooded Strand");
        addCard(Zone.LIBRARY,playerA,"Tundra");
        if(!counter) {addCard(Zone.LIBRARY,playerA,"Forest");addCard(Zone.LIBRARY,playerA,"Island");}
        if(counter) {addCard(Zone.BATTLEFIELD,playerB,"Island");addCard(Zone.HAND,playerB,"Stifle");}
        activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}, Pay 1 life");
        if(counter) castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability ({T}, Pay 1 life");
        else if(!fail) addTarget(playerA,"Tundra");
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
