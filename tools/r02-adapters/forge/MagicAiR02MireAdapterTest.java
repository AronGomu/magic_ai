package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.player.DelayedReveal;
import forge.game.spellability.SpellAbility;
import forge.game.spellability.LandAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import org.apache.commons.lang3.tuple.ImmutablePair;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Exact-input scripted decisions and shuffle outcomes; original engine effects. */
public class MagicAiR02MireAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    private JsonObject projection(Game game,Player one,Player two) {
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("mireFallsKeep","338ff280ff9b7b9ce3b1acd2a409dfcdc14dc38dacf3f1bd1dad50e37a09b59a");
        hashes.put("mireFallsMill","f9c5bd934de9802f33899edcadc752d4fda2d0354374f484e6cdc9c20eed7cf0");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean fetch=true,counter=false,keep=name.equals("mireFallsKeep");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        final int[] calls={0,0};final JsonObject[] surveilRequest={null},searchRequest={null};
        one.dangerouslySetController(new PlayerControllerAi(game,one,one.getLobbyPlayer()) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination,List<ZoneType> origin,SpellAbility sa,CardCollection choices,DelayedReveal reveal,String prompt,boolean optional,Player decider) {
                calls[0]++;assertTrue(fetch);assertEquals(destination,ZoneType.Battlefield);assertTrue(origin.contains(ZoneType.Library));
                assertSame(decider,one);assertNull(searchRequest[0]);
                List<String> candidates=new ArrayList<>();for(Card c:choices)candidates.add(c.getName());Collections.sort(candidates);assertEquals(candidates,Arrays.asList("Mountain","Thundering Falls"));
                searchRequest[0]=new JsonObject();searchRequest[0].addProperty("actor","One");searchRequest[0].add("cards",new Gson().toJsonTree(candidates));searchRequest[0].addProperty("selected","Thundering Falls");
                for(Card card:choices)if(card.getName().equals("Thundering Falls")) {searchRequest[0].addProperty("selected",card.getName());return card;}
                throw new AssertionError("Surveil land missing from fetch candidates");
            }
            @Override public CardCollectionView cheatShuffle(CardCollectionView shuffled) {
                // Inject the fixture's random outcome through Forge's existing
                // shuffle hook. Preserve cards; do not replace the search/effect.
                calls[1]++;assertTrue(fetch);assertEquals(shuffled.size(),3);
                Card island=null,bolt=null,mountain=null;
                for(Card card:shuffled) {if(card.getName().equals("Island"))island=card;if(card.getName().equals("Lightning Bolt"))bolt=card;if(card.getName().equals("Mountain"))mountain=card;}
                assertNotNull(island);assertNotNull(bolt);assertNotNull(mountain);return new CardCollection(Arrays.asList(island,mountain,bolt));
            }
            @Override public ImmutablePair<CardCollection,CardCollection> arrangeForSurveil(CardCollection top) {
                assertNull(surveilRequest[0]);assertFalse(counter);assertEquals(top.size(),1);
                assertEquals(top.get(0).getName(),fetch?"Island":"Lightning Bolt");
                surveilRequest[0]=new JsonObject();surveilRequest[0].addProperty("actor","One");JsonArray cards=new JsonArray();for(Card c:top)cards.add(c.getName());surveilRequest[0].add("cards",cards);
                surveilRequest[0].add("graveyard",new Gson().toJsonTree(keep?Collections.emptyList():Arrays.asList(top.get(0).getName())));
                surveilRequest[0].add("top",new Gson().toJsonTree(keep?Arrays.asList(top.get(0).getName()):Collections.emptyList()));
                return keep?new ImmutablePair<>(new CardCollection(top),new CardCollection()):new ImmutablePair<>(new CardCollection(),new CardCollection(top));
            }
        });
        Card land=addCardToZone("Thundering Falls",one,fetch?ZoneType.Library:ZoneType.Hand);
        addCardToZone("Lightning Bolt",one,ZoneType.Library);if(!counter)addCardToZone("Island",one,ZoneType.Library);
        addCardToZone("Mountain",one,ZoneType.Library);
        JsonObject activationProjection=null;
        Card island=null,stifle=null;
        if(counter) {island=addCardToZone("Island",two,ZoneType.Battlefield);stifle=addCardToZone("Stifle",two,ZoneType.Hand);}
        if(fetch) {
            Card tarn=addCardToZone("Bloodstained Mire",one,ZoneType.Battlefield);
            SpellAbility activation=tarn.getSpellAbilities().stream().filter(a->a.getApi()==forge.game.ability.ApiType.ChangeZone).findFirst().orElseThrow();activation.setActivatingPlayer(one);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one,activation,playing->{}));
            // Resolve only the fetch; then use the engine's priority-boundary
            // operations to put the newly triggered ability on the stack.
            assertEquals(game.getStack().size(),1);assertNull(searchRequest[0]);activationProjection=projection(game,one,two);game.getStack().resolveStack();
        } else {
            LandAbility play=new LandAbility(land,land.getCurrentState());play.setActivatingPlayer(one);assertTrue(play.canPlay());play.resolve();
        }
        game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
        assertEquals(game.getStack().size(),1);assertNull(surveilRequest[0]);
        assertTrue(one.getCardsIn(ZoneType.Battlefield).stream().anyMatch(c->c.getName().equals("Thundering Falls")&&c.isTapped()));
        if(fetch) {assertEquals(calls[0],1);assertEquals(calls[1],1);assertEquals(one.getCardsIn(ZoneType.Library).get(0).getName(),"Island");}
        JsonObject entry=projection(game,one,two);
        if(counter) {
            SpellAbility target=game.getStack().peekAbility();
            SpellAbility mana=island.getManaAbilities().get(0);mana.setActivatingPlayer(two);assertTrue(ComputerUtil.playNoStack(two,mana,game,false));
            SpellAbility ability=stifle.getFirstSpellAbility();ability.setActivatingPlayer(two);assertTrue(ComputerUtil.handlePlayingSpellAbility(two,ability,playing->{playing.resetTargets();playing.getTargets().add(target);}));
        }
        GameSimulator.resolveStack(game,two);
        assertEquals(calls[0],fetch?1:0);assertEquals(calls[1],fetch?1:0);
        if(counter)assertNull(surveilRequest[0]);else assertNotNull(surveilRequest[0]);
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_entry",entry);result.add("after_activation",activationProjection);result.add("search_request",searchRequest[0]);assertNotNull(activationProjection);assertNotNull(searchRequest[0]);result.add("surveil_request",surveilRequest[0]==null?JsonNull.INSTANCE:surveilRequest[0]);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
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
