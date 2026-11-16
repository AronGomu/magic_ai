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

/** Project-owned Force of Negation fixtures. Exact input hashes bind the scripted decisions.
 * Compares after-cast and final public states, not complete priority equivalence. */
@RunWith(Parameterized.class)
public class MagicAiNegationAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject castProjection;
    public MagicAiNegationAdapterTest(Path input) { this.input=input; }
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
        if(castProjection!=null || game.getStack().size()!=2)return;
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        // Observe the first spell on the stack before any response resolves.
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        castProjection=new JsonObject();castProjection.add("players",players);castProjection.add("library_sizes",sizes);castProjection.addProperty("stack_size",game.getStack().size());
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();
        String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("negationArtifact","1509e9e395f2671114e357d7f08fbd21d6f4ba63d7158e98efebbfeb3fb2fd93");
        hashes.put("negationIsCountered","ce977ca01a8fbb303d5d825468f084836dea3c59c6f2e66cfef8661cc7fb9a63");
        hashes.put("negationLostTarget","eeab4158beb519efa8fcf98dae2e330b84a9abbe34801932cd8b513802831829");
        hashes.put("negationManaOwnTurn","41e6a3b1a6b4195719ed14c421bd7236e1da6c2d4e1367621d26f0e80bab3300");
        hashes.put("negationPitchBolt","f5e74b9aeb2279578580d6526604e31e1609720758cb1d43aba9420492f46d6a");
        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean normal=name.equals("negationManaOwnTurn"), counter=name.equals("negationIsCountered") || name.equals("negationLostTarget"), artifact=name.equals("negationArtifact"), lost=name.equals("negationLostTarget");

        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        org.mage.test.player.TestPlayer caster=normal?playerB:playerA, answer=normal?playerA:playerB;
        String targetCard=artifact?"Mishra's Bauble":"Lightning Bolt";
        addCard(Zone.BATTLEFIELD,caster,"Mountain");addCard(Zone.HAND,caster,targetCard);
        addCard(Zone.HAND,answer,"Force of Negation");addCard(Zone.HAND,answer,"Brainstorm");
        if(normal) addCard(Zone.BATTLEFIELD,answer,"Island",3);
        if(counter) {addCard(Zone.HAND,playerA,"Counterspell");addCard(Zone.BATTLEFIELD,playerA,"Island",2);}
        if(artifact) castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,targetCard);
        else castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,targetCard,answer);
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,answer,"Force of Negation",targetCard,targetCard);
        if(!normal) {setChoice(answer,"Cast with alternative cost:");setChoice(answer,"Brainstorm");}
        if(counter) castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Counterspell",lost?targetCard:"Force of Negation","Force of Negation");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        if(castProjection==null)captureCast(currentGame);
        JsonArray players=new JsonArray();players.add(normalize(currentGame.getPlayer(playerA.getId())));players.add(normalize(currentGame.getPlayer(playerB.getId())));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",currentGame.getStack().size());
        JsonArray sizes=new JsonArray();sizes.add(currentGame.getPlayer(playerA.getId()).getLibrary().size());sizes.add(currentGame.getPlayer(playerB.getId()).getLibrary().size());result.add("library_sizes",sizes);
        assertNotNull("Cast checkpoint not observed",castProjection);result.add("after_cast",castProjection);
        Player one=currentGame.getPlayer(playerA.getId()),two=currentGame.getPlayer(playerB.getId());
        result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":currentGame.hasEnded()?"Draw":"Active");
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
