package forge.ai.simulation;

import com.google.gson.*;
import forge.ai.AITest;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.card.CardCollection;
import forge.game.player.DelayedReveal;
import forge.game.spellability.SpellAbility;
/** Project-owned Wasteland fixtures. Exact input hashes bind the scripted decisions.
 * Compares activation and final public states, not complete priority equivalence. */
public class MagicAiLandAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try (java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();

        String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("fetchRespondsToWasteland","e62092d53bce51b55383f57fbc434acbf92e3e5974681187767a5649468ff5ae");
        hashes.put("stifleWasteland","ff6fb4ee2a612a1765a8a66caba7ad2eb93c812cca2d40d8f76d6fcb48b90e50");
        hashes.put("wastelandDestroysDual","ebca9de91a7494d096855e6dba5490a8791ada7920cdb1004ddc9f7210d2a171");

        StringBuilder digest=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString()); // Reject any unimplemented input changes.
        boolean counter=name.equals("stifleWasteland"), fetch=name.equals("fetchRespondsToWasteland");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        final int[] searchCalls={0};
        two.dangerouslySetController(new PlayerControllerAi(game,two,two.getLobbyPlayer()) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination,List<ZoneType> origin,SpellAbility sa,CardCollection choices,DelayedReveal reveal,String prompt,boolean optional,Player decider) {
                searchCalls[0]++;
                assertEquals(destination,ZoneType.Battlefield);assertTrue(origin.contains(ZoneType.Library));
                for(Card card:choices)if(card.getName().equals("Tundra"))return card;
                throw new AssertionError("Tundra missing from legal search choices");
            }
        });
        Card wasteland=addCardToZone("Wasteland",one,ZoneType.Battlefield);
        Card land=addCardToZone(fetch?"Flooded Strand":"Tundra",two,ZoneType.Battlefield);
        if(fetch)addCardToZone("Tundra",two,ZoneType.Library);
        Card island=null,stifle=null;
        if(counter) {island=addCardToZone("Island",two,ZoneType.Battlefield);stifle=addCardToZone("Stifle",two,ZoneType.Hand);}
        SpellAbility activation=wasteland.getSpellAbilities().stream().filter(a->a.getApi()==forge.game.ability.ApiType.Destroy).findFirst().orElseThrow();activation.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,activation,playing->{playing.resetTargets();playing.getTargets().add(land);}));
        assertEquals(one.getLife(),20);assertEquals(game.getStack().size(),1);
        assertEquals(one.getCardsIn(ZoneType.Graveyard).size(),1);
        JsonObject activationProjection=new JsonObject();JsonArray beforePlayers=new JsonArray();beforePlayers.add(normalize(one));beforePlayers.add(normalize(two));activationProjection.add("players",beforePlayers);
        JsonArray beforeSizes=new JsonArray();beforeSizes.add(one.getCardsIn(ZoneType.Library).size());beforeSizes.add(two.getCardsIn(ZoneType.Library).size());activationProjection.add("library_sizes",beforeSizes);activationProjection.addProperty("stack_size",game.getStack().size());
        if(counter) {
            SpellAbility target=game.getStack().peekAbility();
            SpellAbility mana=island.getManaAbilities().get(0);mana.setActivatingPlayer(two);assertTrue(ComputerUtil.playNoStack(two,mana,game,false));
            SpellAbility ability=stifle.getFirstSpellAbility();ability.setActivatingPlayer(two);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(two,ability,playing->{playing.resetTargets();playing.getTargets().add(target);}));
        }
        if(fetch) {
            SpellAbility response=land.getSpellAbilities().stream().filter(a->a.getApi()==forge.game.ability.ApiType.ChangeZone).findFirst().orElseThrow();response.setActivatingPlayer(two);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(two,response,playing->{}));
            assertEquals(game.getStack().size(),2);
        }
        // Preserve player two's scripted search controller during resolution.
        GameSimulator.resolveStack(game,one);
        assertEquals(searchCalls[0],fetch?1:0);
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonObject result=new JsonObject();result.addProperty("scenario",scenario.get("name").getAsString());result.add("players",players);result.addProperty("stack_size",game.getStack().size());
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);
        result.add("after_activation",activationProjection);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);
        Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player) {
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Hand))hand.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Graveyard))graveyard.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Battlefield)) {
            battlefield.add(card.getName()+"|"+card.isTapped());
            if(card.isCreature())creatures.add(card.getName()+"|"+card.getNetPower()+"|"+card.getNetToughness()+"|"+card.getDamage());
        }
        Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);Collections.sort(creatures);
        Gson gson=new Gson();JsonObject result=new JsonObject();result.addProperty("life",player.getLife());
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));return result;
    }
}
