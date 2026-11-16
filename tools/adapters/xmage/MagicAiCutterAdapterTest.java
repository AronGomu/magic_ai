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

/** Exact-input Cutter bridge; original flurry, tokens, prowess and equip. */
@RunWith(Parameterized.class)
public class MagicAiCutterAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject afterSecondCast, afterFlurry, afterThirdCast, afterProwess, attachRequest;
    public MagicAiCutterAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiCutterAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiCutterAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public boolean chooseUse(mage.constants.Outcome outcome,String message,mage.abilities.Ability source,mage.game.Game game) {
            assertEquals(trace.playerA.getId(),getId());assertEquals("Cori-Steel Cutter",source.getSourceObject(game).getName());assertTrue(message.startsWith("Attach "));assertNull(trace.attachRequest);
            List<Permanent> tokens=game.getBattlefield().getAllActivePermanents(getId()).stream().filter(Permanent::isToken).collect(Collectors.toList());
            assertEquals(1,tokens.size());assertEquals("Monk Token",tokens.get(0).getName());
            trace.attachRequest=new JsonObject();trace.attachRequest.addProperty("actor","One");trace.attachRequest.addProperty("equipment",source.getSourceObject(game).getName());trace.attachRequest.addProperty("creature",tokens.get(0).getName());
            String name=trace.input.getFileName().toString();return !name.equals("cutterDecline.json") && !name.equals("cutterEquip.json");
        }
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {
        return new TracePlayer(name,range,this);
    }
    private int count(Player p,mage.game.Game game) {
        mage.watchers.common.CastSpellLastTurnWatcher watcher=game.getState().getWatcher(mage.watchers.common.CastSpellLastTurnWatcher.class);
        assertNotNull(watcher);return watcher.getAmountOfSpellsPlayerCastOnCurrentTurn(p.getId());
    }
    private JsonObject projection(mage.game.Game game) {
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        JsonArray counts=new JsonArray();counts.add(count(one,game));counts.add(count(two,game));
        JsonObject result=new JsonObject();result.add("cast_counts",counts);result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    private void capture(mage.game.Game game) {
        Player one=game.getPlayer(playerA.getId());int casts=count(one,game);
        if(afterSecondCast==null && casts==2 && game.getStack().size()==2)afterSecondCast=projection(game);
        if(afterSecondCast!=null && afterFlurry==null && casts==2 && game.getStack().size()==1) {
            boolean stifled=game.getPlayer(playerB.getId()).getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Stifle"));
            if(attachRequest!=null || stifled)afterFlurry=projection(game);
        }
        if(afterThirdCast==null && casts==3 && game.getStack().size()==2)afterThirdCast=projection(game);
        if(afterThirdCast!=null && afterProwess==null && casts==3 && game.getStack().size()==1)afterProwess=projection(game);
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("cutterAttach","6ea55aa662eb368a4df228ffb2bb192f464b207b8321a22c2181d04bf74ea12a");
        hashes.put("cutterBounceToken","00a6bc0e1e2b35d63f020d569d9cb14064232c78c1245e684454dc9cc54983f7");
        hashes.put("cutterDecline","67fe1d026652e74c8f0f9a2768acc3eff9c3cad082970dd8fff5df1596c00590");
        hashes.put("cutterEquip","9be6c99c57e574877a071eb859b27be40c424cab5f4901dc4f27add8e862aa26");
        hashes.put("cutterProwess","e1cb86ed53dda2bb975733a83670f64eccff84d2183c664230b4600f8cae1a8f");
        hashes.put("cutterStifled","1d9417f5823c2cab7b582b0636a23173a59d71e1eb62160ae3716ce8e472c316");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),object.get("owner").getAsString().equals("One")?playerA:playerB,object.get("card").getAsString());
        }
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",playerB);
        waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerA);
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",playerB);
        if(name.equals("cutterStifled")) {
            // B passes the first Bolt once, then responds when A casts the second.
            // Waiting for an empty stack can also skip the next trigger because A
            // receives priority first and may cast again before B sees it empty.
            waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerB,true);
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability (<i>Flurry");
        }
        waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerA);
        if(name.equals("cutterProwess"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",playerB);
        if(name.equals("cutterBounceToken"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Boomerang Basics","Monk Token");
        if(name.equals("cutterEquip"))activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Equip","Monk Token");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);
        assertNotNull(afterSecondCast);assertNotNull(afterFlurry);result.add("after_second_cast",afterSecondCast);result.add("after_flurry",afterFlurry);
        if(name.equals("cutterProwess") || name.equals("cutterBounceToken")) {
            assertNotNull(afterThirdCast);assertNotNull(afterProwess);result.add("after_third_cast",afterThirdCast);result.add("after_prowess",afterProwess);
        }
        if(name.equals("cutterStifled"))assertNull(attachRequest);else assertNotNull(attachRequest);
        result.add("attach_request",attachRequest==null?JsonNull.INSTANCE:attachRequest);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player) {return normalize(player,currentGame);}
    private JsonObject normalize(Player player,mage.game.Game game) {
        JsonObject result=new JsonObject();
        result.addProperty("life",player.getLife());
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>(),tokens=new ArrayList<>(),attachments=new ArrayList<>();
        for(Card card:player.getHand().getCards(game))hand.add(card.getName());
        for(Card card:player.getGraveyard().getCards(game))graveyard.add(card.getName());
        for(Permanent permanent:game.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName()+"|"+permanent.isTapped());
            if(permanent.isToken())tokens.add(permanent.getName());
            if(permanent.getAttachedTo()!=null)attachments.add(permanent.getName()+"|"+game.getPermanent(permanent.getAttachedTo()).getName());
            if(permanent.isCreature(game))creatures.add(permanent.getName()+"|"+permanent.getPower().getValue()+"|"+permanent.getToughness().getValue()+"|"+permanent.getDamage());
        }
        Collections.sort(tokens);Collections.sort(attachments);Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        result.add("tokens",gson.toJsonTree(tokens));result.add("attachments",gson.toJsonTree(attachments));
        return result;
    }
}
