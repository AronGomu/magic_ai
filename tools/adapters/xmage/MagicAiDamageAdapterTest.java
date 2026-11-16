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

/** Project-owned bridge for the documented damage scenarios (players and creatures) only.
 * XMage's scheduler handles priority passes; this bridge compares final normalized
 * state, NOT the engines' full decision sets or intermediate priority traces.
 */
@RunWith(Parameterized.class)
public class MagicAiDamageAdapterTest extends CardTestPlayerBase {
    private final Path input;
    public MagicAiDamageAdapterTest(Path input) { this.input=input; }
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();
        assertEquals(2,scenario.get("schema").getAsInt());
        JsonObject setup=scenario.getAsJsonObject("setup");
        assertEquals("One",setup.get("active").getAsString());
        assertEquals("[20,20]",setup.getAsJsonArray("life").toString());
        JsonArray objects=setup.getAsJsonArray("objects");
        Set<String> supported=new HashSet<>(Arrays.asList("Mountain","Lightning Bolt","Forest","Clear a Path","Sejiri Merfolk","Craw Wurm","Tarmogoyf"));
        for (JsonElement element:objects) {
            JsonObject object=element.getAsJsonObject();
            String card=object.get("card").getAsString(), owner=object.get("owner").getAsString(), zone=object.get("zone").getAsString();
            assertTrue(supported.contains(card));
            assertTrue(owner.equals("One")||owner.equals("Two"));
            assertTrue(zone.equals("Battlefield")||zone.equals("Hand")||zone.equals("Graveyard"));
            addCard(Zone.valueOf(zone.toUpperCase(Locale.ROOT)),owner.equals("One")?playerA:playerB,card);
        }
        JsonArray decisions=scenario.getAsJsonArray("decisions");
        assertTrue(decisions.size()>=6 && (decisions.size()-2)%4==0);
        Set<Integer> usedLands=new HashSet<>(),usedSpells=new HashSet<>();
        for(int offset=0;offset<decisions.size()-2;offset+=4) {
            JsonObject tapDecision=decisions.get(offset).getAsJsonObject();
            JsonObject castDecision=decisions.get(offset+1).getAsJsonObject();
            assertEquals("One",tapDecision.get("actor").getAsString());
            assertEquals("One",castDecision.get("actor").getAsString());
            int land=tapDecision.getAsJsonObject("action").getAsJsonObject("TapForMana").get("source").getAsInt();
            JsonObject landObject=objects.get(land-1).getAsJsonObject();
            assertEquals("Mountain",landObject.get("card").getAsString());
            assertEquals("Battlefield",landObject.get("zone").getAsString());
            assertEquals("One",landObject.get("owner").getAsString());
            assertTrue(usedLands.add(land));
            JsonObject cast=castDecision.getAsJsonObject("action").getAsJsonObject("Cast");
            int spell=cast.get("spell").getAsInt();
            JsonObject spellObject=objects.get(spell-1).getAsJsonObject();
            assertEquals("Lightning Bolt",spellObject.get("card").getAsString());
            assertEquals("Hand",spellObject.get("zone").getAsString());
            assertEquals("One",spellObject.get("owner").getAsString());
            assertTrue(usedSpells.add(spell));
            assertEquals("[0,0,0,1,0,0]",cast.get("payment").toString());
            assertPass(decisions,offset+2,"One");assertPass(decisions,offset+3,"Two");
            activateManaAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {R}");
            JsonObject target=cast.getAsJsonObject("target");
            assertEquals(1,target.size());
            if(target.has("Player")) {
                String player=target.get("Player").getAsString();
                assertTrue(player.equals("One")||player.equals("Two"));
                castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",player.equals("One")?playerA:playerB);
            } else {
                JsonObject targetObject=objects.get(target.get("Object").getAsInt()-1).getAsJsonObject();
                assertEquals("Battlefield",targetObject.get("zone").getAsString());
                String name=targetObject.get("card").getAsString();
                assertTrue(Arrays.asList("Sejiri Merfolk","Craw Wurm","Tarmogoyf").contains(name));
                int matches=0;
                for(JsonElement element:objects)if(element.getAsJsonObject().get("card").getAsString().equals(name))matches++;
                assertEquals(1,matches); // Name-based upstream targeting must be unambiguous.
                castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",name);
            }
        }
        assertPass(decisions,decisions.size()-2,"One");assertPass(decisions,decisions.size()-1,"Two");
        setStopAt(1,PhaseStep.BEGIN_COMBAT);
        execute();
        JsonArray players=new JsonArray();
        players.add(normalize(currentGame.getPlayer(playerA.getId())));
        players.add(normalize(currentGame.getPlayer(playerB.getId())));
        JsonObject result=new JsonObject();
        result.addProperty("scenario",scenario.get("name").getAsString());
        result.add("players",players);
        result.addProperty("stack_size",currentGame.getStack().size());
        Path destination=Paths.get(System.getProperty("magicai.output"));
        Files.createDirectories(destination);
        Files.write(destination.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private void assertPass(JsonArray decisions,int index,String actor) {
        JsonObject decision=decisions.get(index).getAsJsonObject();
        assertEquals(actor,decision.get("actor").getAsString());assertEquals("Pass",decision.get("action").getAsString());
    }
    private JsonObject normalize(Player player) {
        JsonObject result=new JsonObject();
        result.addProperty("life",player.getLife());
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getHand().getCards(currentGame))hand.add(card.getName());
        for(Card card:player.getGraveyard().getCards(currentGame))graveyard.add(card.getName());
        for(Permanent permanent:currentGame.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName()+"|"+permanent.isTapped());
            if(permanent.isCreature(currentGame))creatures.add(permanent.getName()+"|"+permanent.getPower().getValue()+"|"+permanent.getToughness().getValue()+"|"+permanent.getDamage());
        }
        Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        return result;
    }
}
