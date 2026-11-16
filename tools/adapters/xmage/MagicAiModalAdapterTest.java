package org.mage.test.magicai;
import com.google.gson.*;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import mage.abilities.*;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;

/** Project-owned modal fixtures. Original mode choices, cast/final public state;
 * no claim of exhaustive target/policy/continuous-effect equivalence. */
@RunWith(Parameterized.class)
public class MagicAiModalAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject castProjection,modeChoice;
    private String modalCard;
    private int selectedMode, expectedStack;
    public MagicAiModalAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private interface SelectMode {Mode choose(Modes modes,Ability source,mage.game.Game game);}
    private static class TracePlayer extends TestPlayer {
        private final java.util.function.Consumer<mage.game.Game> capture;
        private final SelectMode select;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,java.util.function.Consumer<mage.game.Game> capture,SelectMode select) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.capture=capture;this.select=select;
        }
        TracePlayer(TracePlayer other) {super(other);capture=other.capture;select=other.select;}
        @Override public boolean priority(mage.game.Game game) {capture.accept(game);boolean result=super.priority(game);capture.accept(game);return result;}
        @Override public Mode chooseMode(Modes modes,Ability source,mage.game.Game game) {return select.choose(modes,source,game);}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
    }
    @Override protected TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {
        return new TracePlayer(name,range,this::captureCast,this::selectMode);
    }
    private Mode selectMode(Modes modes,Ability source,mage.game.Game game) {
        assertEquals(modalCard,game.getCard(source.getSourceId()).getName());
        UUID wanted=modes.getModeId(selectedMode+1);
        for(Mode m:modes.getAvailableModes(source,game)) if(m.getId().equals(wanted)) {
            int actual=0;for(Mode printed:modes.values()) {if(printed.getId().equals(m.getId()))break;actual++;}
            modeChoice=new JsonObject();modeChoice.addProperty("actor",source.getControllerId().equals(playerA.getId())?"One":"Two");
            modeChoice.addProperty("mode",actual);return m;
        }
        throw new AssertionError("Requested printed mode not offered by XMage");
    }
    private JsonObject projection(mage.game.Game game) {
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        result.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    private void captureCast(mage.game.Game game) {
        if(castProjection!=null||modeChoice==null||game.getStack().size()!=expectedStack)return;
        for(mage.game.stack.StackObject item:game.getStack()) if(item.getName().equals(modalCard)){castProjection=projection(game);return;}
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();
        String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("abradeArtifact","b7c84b89fd2403b6be70544c76dd373464dbba71738dd68f0f161bd863f31bba");
        hashes.put("abradeCreature","6c1d6b6a155273a4f8534f2bb77b1c72a977af858b4171bd260f9697d92d1072");
        hashes.put("abradeLostTarget","3d19dc094aad67078fd744edf6d19eabc5eae9d7c963bf551f1349fead227da1");
        hashes.put("hydroCounterRed","1d9457fd719eac72c6d454f3cc14e9c66b620ea6887fa504574313b45f71a785");
        hashes.put("hydroCounterWrongColorCreature","9bd4d3e688e2c9569ca2c11511e5f6c15ccc28b94eb0b80a938f2504891d88f2");
        hashes.put("hydroDestroyRed","73574bfa968b004df75462a9e29c5d7770945b12ac98da7305d358ed87b96794");
        hashes.put("hydroDestroyWrongColorArtifact","b68c02d0496344bf9f8e4985d02342f94d30cf8421e7c5758545d4beb11d69a0");
        hashes.put("pyroCounterBlue","5f4189dddfec8a3d115b9439fecb238da99fc3e93431a808ae5fbddd1bd75fae");
        hashes.put("pyroCounterWrongColor","42daf13d46e1725d8229fdad5c48c0df56a2fd8b5916679b6212227e4d3d33f9");
        hashes.put("pyroDestroyBlue","de6325f3904d1296a1021df7d5c9f6b2a9dc07a9aecf2c3e22a172e3c7c9f6e7");
        hashes.put("pyroDestroyWrongColorLand","9fd99988575424962ac8cd41ff8422ade486fac3716fe8a302fc629088bdbc20");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        JsonArray objects=scenario.getAsJsonObject("setup").getAsJsonArray("objects");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:objects) {JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?playerA:playerB,o.get("card").getAsString());}
        boolean counter=name.contains("Counter"),lost=name.equals("abradeLostTarget");expectedStack=counter?2:1;
        JsonObject modalDecision=null;
        for(JsonElement e:scenario.getAsJsonArray("decisions")) {JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("CastMode")){modalDecision=d;break;}}
        assertNotNull(modalDecision);JsonObject action=modalDecision.getAsJsonObject("action").getAsJsonObject("CastMode");
        selectedMode=action.get("mode").getAsInt();modalCard=objects.get(action.get("spell").getAsInt()-1).getAsJsonObject().get("card").getAsString();
        TestPlayer caster=counter?playerB:playerA;String targetCard=objects.get(counter?0:action.getAsJsonObject("target").get("Object").getAsInt()-1).getAsJsonObject().get("card").getAsString();
        if(counter) {
            if(targetCard.equals("Lightning Bolt"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,targetCard,playerB);
            else castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,targetCard);
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,modalCard,targetCard,targetCard);
        } else castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,modalCard,targetCard);
        if(lost)castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Swords to Plowshares",targetCard,modalCard);
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("Modal cast checkpoint not observed",castProjection);assertNotNull("Mode callback not observed",modeChoice);
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_cast",castProjection);result.add("mode_choice",modeChoice);
        Player one=currentGame.getPlayer(playerA.getId()),two=currentGame.getPlayer(playerB.getId());
        result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":currentGame.hasEnded()?"Draw":"Active");
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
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
