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
public class MagicAiSurveilAdapterTest extends AITest {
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
        hashes.put("fetchThenSurveil","36cb4e802d7c389c032e1fc108265e9038cbc2e69f824420f18160e8a0c549cf");
        hashes.put("stifleSurveil","ccb1bbe819d3a7ff91ade8352ce917ba63ce3f43cb2991e4cfb29b0eb4d88171");
        hashes.put("surveilKeepTop","327e8eb8e070c65a6e325b061b0c526c02a55d21efd5359aaf901b1a09212227");
        hashes.put("surveilToGraveyard","069e51f09b024cd648bd82a2755432eb8863a59b67576860b61d1ac41cd21a2f");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean fetch=name.equals("fetchThenSurveil"),counter=name.equals("stifleSurveil"),keep=name.equals("surveilKeepTop");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        final int[] calls={0,0};final JsonObject[] surveilRequest={null};
        one.dangerouslySetController(new PlayerControllerAi(game,one,one.getLobbyPlayer()) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination,List<ZoneType> origin,SpellAbility sa,CardCollection choices,DelayedReveal reveal,String prompt,boolean optional,Player decider) {
                calls[0]++;assertTrue(fetch);assertEquals(destination,ZoneType.Battlefield);assertTrue(origin.contains(ZoneType.Library));
                for(Card card:choices)if(card.getName().equals("Thundering Falls"))return card;
                throw new AssertionError("Surveil land missing from fetch candidates");
            }
            @Override public CardCollectionView cheatShuffle(CardCollectionView shuffled) {
                // Inject the fixture's random outcome through Forge's existing
                // shuffle hook. Preserve cards; do not replace the search/effect.
                calls[1]++;assertTrue(fetch);assertEquals(shuffled.size(),2);
                Card island=null,bolt=null;
                for(Card card:shuffled) {if(card.getName().equals("Island"))island=card;if(card.getName().equals("Lightning Bolt"))bolt=card;}
                assertNotNull(island);assertNotNull(bolt);return new CardCollection(Arrays.asList(island,bolt));
            }
            @Override public ImmutablePair<CardCollection,CardCollection> arrangeForSurveil(CardCollection top) {
                assertNull(surveilRequest[0]);assertFalse(counter);assertEquals(top.size(),1);
                assertEquals(top.get(0).getName(),fetch?"Island":"Lightning Bolt");
                surveilRequest[0]=new JsonObject();surveilRequest[0].addProperty("actor","One");JsonArray cards=new JsonArray();for(Card c:top)cards.add(c.getName());surveilRequest[0].add("cards",cards);
                return keep?new ImmutablePair<>(new CardCollection(top),new CardCollection()):new ImmutablePair<>(new CardCollection(),new CardCollection(top));
            }
        });
        Card land=addCardToZone("Thundering Falls",one,fetch?ZoneType.Library:ZoneType.Hand);
        addCardToZone("Lightning Bolt",one,ZoneType.Library);if(!counter)addCardToZone("Island",one,ZoneType.Library);
        Card island=null,stifle=null;
        if(counter) {island=addCardToZone("Island",two,ZoneType.Battlefield);stifle=addCardToZone("Stifle",two,ZoneType.Hand);}
        if(fetch) {
            Card tarn=addCardToZone("Scalding Tarn",one,ZoneType.Battlefield);
            SpellAbility activation=tarn.getSpellAbilities().stream().filter(a->a.getApi()==forge.game.ability.ApiType.ChangeZone).findFirst().orElseThrow();activation.setActivatingPlayer(one);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one,activation,playing->{}));
            // Resolve only the fetch; then use the engine's priority-boundary
            // operations to put the newly triggered ability on the stack.
            assertEquals(game.getStack().size(),1);game.getStack().resolveStack();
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
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_entry",entry);result.add("surveil_request",surveilRequest[0]==null?JsonNull.INSTANCE:surveilRequest[0]);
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
