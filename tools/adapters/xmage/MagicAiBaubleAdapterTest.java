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

/** Exact-input Bauble bridge: private look callbacks and original upkeep scheduling. */
@RunWith(Parameterized.class)
public class MagicAiBaubleAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject afterActivation, afterResolution, upkeep, look;
    private int lookCalls;
    public MagicAiBaubleAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiBaubleAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiBaubleAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public void lookAtCards(String name,mage.cards.Cards cards,mage.game.Game game) {
            trace.lookCalls++;assertEquals(trace.playerA.getId(),getId());
            assertFalse(trace.input.getFileName().toString().equals("baubleStifleActivation.json"));
            if(cards.isEmpty()) {assertTrue(trace.input.getFileName().toString().equals("baubleEmptyTarget.json"));}
            else {
                assertNull(trace.look);assertEquals(1,cards.size());
                List<String> names=cards.getCards(game).stream().map(Card::getName).collect(Collectors.toList());assertEquals(Arrays.asList("Lightning Bolt"),names);
                for(Card c:cards.getCards(game))assertEquals(trace.playerB.getId(),c.getOwnerId());
                trace.look=new JsonObject();trace.look.addProperty("actor","One");trace.look.addProperty("player","Two");trace.look.add("cards",new Gson().toJsonTree(names));
            }
            super.lookAtCards(name,cards,game);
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
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getTurnNum());turn.addProperty("active",game.getActivePlayerId().equals(one.getId())?"One":"Two");turn.addProperty("step",game.getStep().getType()==PhaseStep.UPKEEP?"Upkeep":"PrecombatMain");result.add("turn",turn);
        assertTrue(game.getStack().size()<=1);JsonArray controllers=new JsonArray();for(mage.game.stack.StackObject item:game.getStack())controllers.add(item.getControllerId().equals(one.getId())?"One":"Two");result.add("stack_controllers",controllers);return result;
    }
    private void capture(mage.game.Game game) {
        if(game.getTurnNum()==1 && game.getStep().getType()==PhaseStep.PRECOMBAT_MAIN) {
            boolean sacrificed=game.getPlayer(playerA.getId()).getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Mishra's Bauble"));
            if(sacrificed && afterActivation==null && game.getStack().size()==1) {assertNull(look);afterActivation=projection(game);}
            if(afterActivation!=null && afterResolution==null && game.getStack().isEmpty())afterResolution=projection(game);
        }
        if(upkeep==null && game.getTurnNum()==2 && game.getStep().getType()==PhaseStep.UPKEEP) {
            assertEquals(playerB.getId(),game.getActivePlayerId());
            assertEquals(input.getFileName().toString().equals("baubleStifleActivation.json")?0:1,game.getStack().size());
            upkeep=projection(game);
        }
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("baubleEmptyTarget","23e18c0480600babfc886f9237c663c87d5f2a2de9ecd98abab0d25eb48b92f3");
        hashes.put("baubleLookOpponent","ee35287cd9732bef85b5607b0639c5e1a1cecf11f13a8d5dc0a737e62a7875de");
        hashes.put("baubleStifleActivation","08a179656d7e0c45e96fcc9b73656c0cf96f6d3d0cfe8369984c5d16a00d81d5");
        hashes.put("baubleStifleDelayed","8e4eac67aeea0f2484665ebef0e414568a1825b5eae1a11422904ba6eddbd3bf");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean activation=name.equals("baubleStifleActivation"),delayed=name.equals("baubleStifleDelayed");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        JsonArray objects=scenario.getAsJsonObject("setup").getAsJsonArray("objects");
        // XMage addCard puts each library card on top; reverse fixture order.
        for(int i=objects.size()-1;i>=0;i--) {
            JsonObject object=objects.get(i).getAsJsonObject();org.mage.test.player.TestPlayer owner=object.get("owner").getAsString().equals("One")?playerA:playerB;
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),owner,object.get("card").getAsString());
        }
        activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}, Sacrifice",playerB);
        if(activation)castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability ({T}, Sacrifice");
        if(delayed)castSpell(2,PhaseStep.UPKEEP,playerB,"Stifle","stack ability (Draw a card at the beginning");
        setStrictChooseMode(true);setStopAt(2,PhaseStep.UPKEEP);execute();
        assertNotNull("Activation checkpoint missing",afterActivation);assertNotNull("Resolution checkpoint missing",afterResolution);assertNotNull("Upkeep checkpoint missing",upkeep);assertEquals(activation?0:1,lookCalls);
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_activation",afterActivation);result.add("after_resolution",afterResolution);result.add("upkeep_pending",upkeep);result.add("look_request",look==null?JsonNull.INSTANCE:look);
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
