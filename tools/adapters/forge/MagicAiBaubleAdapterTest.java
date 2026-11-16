package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Exact-input Bauble bridge: private look callbacks and original upkeep scheduling. */
public class MagicAiBaubleAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    private JsonObject projection(Game game,Player one,Player two) {
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        JsonObject turn=new JsonObject();turn.addProperty("number",game.getPhaseHandler().getTurn());turn.addProperty("active",game.getPhaseHandler().getPlayerTurn()==one?"One":"Two");turn.addProperty("step",game.getPhaseHandler().getPhase()==PhaseType.UPKEEP?"Upkeep":"PrecombatMain");result.add("turn",turn);
        assertTrue(game.getStack().size()<=1);JsonArray controllers=new JsonArray();if(!game.getStack().isEmpty())controllers.add(game.getStack().peekAbility().getActivatingPlayer()==one?"One":"Two");result.add("stack_controllers",controllers);return result;
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("baubleEmptyTarget","23e18c0480600babfc886f9237c663c87d5f2a2de9ecd98abab0d25eb48b92f3");
        hashes.put("baubleLookOpponent","ee35287cd9732bef85b5607b0639c5e1a1cecf11f13a8d5dc0a737e62a7875de");
        hashes.put("baubleStifleActivation","08a179656d7e0c45e96fcc9b73656c0cf96f6d3d0cfe8369984c5d16a00d81d5");
        hashes.put("baubleStifleDelayed","8e4eac67aeea0f2484665ebef0e414568a1825b5eae1a11422904ba6eddbd3bf");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean empty=name.equals("baubleEmptyTarget"),activation=name.equals("baubleStifleActivation"),delayed=name.equals("baubleStifleDelayed");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Map<Integer,Card> objects=new HashMap<>();int id=1;
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();Player owner=object.get("owner").getAsString().equals("One")?one:two;
            objects.put(id++,addCardToZone(object.get("card").getAsString(),owner,ZoneType.valueOf(object.get("zone").getAsString())));
        }
        final JsonObject[] look={null};final int[] lookCalls={0};
        one.dangerouslySetController(new PlayerControllerAi(game,one,one.getLobbyPlayer()) {
            @Override public void reveal(CardCollectionView cards,ZoneType zone,Player owner,String prefix,boolean suffix) {
                lookCalls[0]++;assertFalse(activation);assertEquals(zone,ZoneType.Library);assertEquals(owner,two);
                // Empty looks reveal no card and need no Rust acknowledgement.
                if(empty) {assertTrue(cards.isEmpty());return;}
                assertNull(look[0]);assertEquals(cards.size(),1);assertEquals(cards.get(0).getName(),"Lightning Bolt");
                look[0]=new JsonObject();look[0].addProperty("actor","One");look[0].addProperty("player","Two");JsonArray names=new JsonArray();for(Card c:cards)names.add(c.getName());look[0].add("cards",names);
            }
        });
        two.dangerouslySetController(new PlayerControllerAi(game,two,two.getLobbyPlayer()) {
            @Override public void reveal(CardCollectionView cards,ZoneType zone,Player owner,String prefix,boolean suffix) {throw new AssertionError("Private look leaked to opponent controller");}
        });
        SpellAbility ability=objects.get(1).getSpellAbilities().stream().filter(a->a.getApi()==forge.game.ability.ApiType.PeekAndReveal).findFirst().orElseThrow();ability.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,ability,playing->{playing.resetTargets();playing.getTargets().add(two);}));
        assertEquals(game.getStack().size(),1);assertNull(look[0]);JsonObject afterActivation=projection(game,one,two);
        if(activation)stifle(game,two,objects.get(4),objects.get(5));
        resolveTop(game);assertEquals(game.getStack().size(),0);JsonObject afterResolution=projection(game,one,two);
        assertEquals(lookCalls[0],activation?0:1);
        // Original phase hooks execute cleanup registration, untap and upkeep.
        // The helper stops before resolving the newly stacked upkeep trigger.
        assertTrue(game.getPhaseHandler().devAdvanceThroughTurnEnd(PhaseType.UPKEEP,null));
        game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
        assertEquals(game.getPhaseHandler().getPlayerTurn(),two);assertEquals(game.getPhaseHandler().getTurn(),2);
        assertEquals(game.getStack().size(),activation?0:1);JsonObject upkeep=projection(game,one,two);
        if(delayed)stifle(game,two,objects.get(4),objects.get(5));
        if(!activation)resolveTop(game);
        assertEquals(game.getStack().size(),0);
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_activation",afterActivation);result.add("after_resolution",afterResolution);result.add("upkeep_pending",upkeep);result.add("look_request",look[0]==null?JsonNull.INSTANCE:look[0]);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
    }
    private void resolveTop(Game game) {
        game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
    }
    private void stifle(Game game,Player actor,Card island,Card card) {
        SpellAbility target=game.getStack().peekAbility();assertNotNull(target);
        SpellAbility mana=island.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));
        SpellAbility counter=card.getFirstSpellAbility();counter.setActivatingPlayer(actor);assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,counter,playing->{playing.resetTargets();playing.getTargets().add(target);}));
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
