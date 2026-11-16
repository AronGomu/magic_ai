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
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Scripted choices and controlled shuffle through original Forge card effects. */
public class MagicAiCantripAdapterTest extends AITest {
    private Path input;
    private String name() {return input.getFileName().toString().replace(".json","");}
    private List<String> ordered() {
        switch(name()) {
            case "ponderEmpty":return Collections.emptyList();
            case "ponderShort":case "brainstormOne":return Arrays.asList("Forest");
            case "ponderExplicitShuffle":return Arrays.asList("Forest","Mountain","Grizzly Bears");
            case "brainstormReturn":return Arrays.asList("Craw Wurm","Mountain");
            case "brainstormShort":return Arrays.asList("Craw Wurm","Forest");
            default:return Arrays.asList("Grizzly Bears","Forest","Mountain");
        }
    }
    private List<String> finalLibrary() {
        switch(name()) {
            case "ponderEmpty":case "ponderShort":return Collections.emptyList();
            case "ponderReorder":return Arrays.asList("Forest","Mountain","Craw Wurm");
            case "ponderShuffle":return Arrays.asList("Craw Wurm","Forest","Grizzly Bears");
            case "ponderExplicitShuffle":return Arrays.asList("Grizzly Bears","Forest");
            case "brainstormReturn":return Arrays.asList("Craw Wurm","Mountain","Child of Night");
            default:return ordered();
        }
    }
    private boolean shuffled() {return name().equals("ponderShuffle") || name().equals("ponderExplicitShuffle");}

    @DataProvider(name="cases") public Object[][] cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    private List<String> names(Iterable<Card> cards) {List<String> result=new ArrayList<>();for(Card c:cards)result.add(c.getName());return result;}
    private JsonObject projection(Game game,Player one,Player two) {
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    @Test(dataProvider="cases") public void runScenario(Path input) throws Exception {
        this.input=input;JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();Map<String,String> hashes=new HashMap<>();
        hashes.put("brainstormOne","4b095b71196b609fe57b7b81278eb7b3b999a1da84ca0d450a776ee3099f7a7b");
        hashes.put("brainstormReturn","14ac3c55cb913f793f938c45a5c362f2c380bad6953899cd5a1a915ba4b05a84");
        hashes.put("brainstormShort","088efcae47e4532254c50f4705478ec8a1333e798eb1d4f41350046cf2285207");
        hashes.put("ponderEmpty","c49672a051cdd267e802d482be88e8777d672d2edf8326f3a3665daa72037956");
        hashes.put("ponderExplicitShuffle","e23567009c4fe0ebbb74122a1a799dc802b991b6db26137dbe4686fda3439948");
        hashes.put("ponderReorder","77d50f1c7101f468b45b537357c85c3639b4a121c2dc524488448a9e07fee714");
        hashes.put("ponderShort","3b2da38f619b1a8c75509992800836d8df22b533a65ab095ac454878782edcf5");
        hashes.put("ponderShuffle","713e966f5743ccef83334b9f7fe4d2cdf1b1ebbec5837f182df20b2dd5b3ee1e");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));assertEquals(hashes.get(name()),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Map<Integer,Card> objects=new HashMap<>();int id=1;for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {JsonObject o=element.getAsJsonObject();Card card=addCardToZone(o.get("card").getAsString(),one,ZoneType.valueOf(o.get("zone").getAsString()));card.setSickness(false);objects.put(id++,card);}
        final JsonObject[] order={null},returned={null},shuffle={null};final int[] calls={0,0};
        one.dangerouslySetController(new PlayerControllerAi(game,one,one.getLobbyPlayer()) {
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination,List<ZoneType> origin,SpellAbility sa,CardCollection choices,DelayedReveal reveal,String prompt,boolean optional,Player decider) {
                assertSame(decider,one);assertEquals(sa.getHostCard().getName(),"Brainstorm");assertEquals(destination,ZoneType.Library);assertEquals(origin,Arrays.asList(ZoneType.Hand));assertFalse(optional);assertFalse(game.isGameOver());
                if(returned[0]==null) {returned[0]=new JsonObject();returned[0].addProperty("actor","One");List<String> cards=names(choices);Collections.sort(cards);returned[0].add("cards",new Gson().toJsonTree(cards));}
                if(choices.isEmpty())return null;String selected=ordered().get(calls[0]++);for(Card c:choices)if(c.getName().equals(selected))return c;throw new AssertionError("Selected card unavailable");
            }
            @Override public CardCollectionView orderMoveToZoneList(CardCollectionView cards,ZoneType zone,SpellAbility sa) {
                assertEquals(zone,ZoneType.Library);boolean ponder=sa.getHostCard().getName().equals("Ponder");
                if(ponder && !cards.isEmpty()) {assertNull(order[0]);order[0]=new JsonObject();order[0].addProperty("actor","One");order[0].add("cards",new Gson().toJsonTree(names(cards)));}
                CardCollection result=new CardCollection();List<String> bottomFirst=new ArrayList<>(ordered());Collections.reverse(bottomFirst);
                for(String name:bottomFirst)for(Card c:cards)if(c.getName().equals(name))result.add(c);assertEquals(result.size(),cards.size());
                if(!ponder) {
                    // Forge can auto-select all remaining cards when no choice is needed.
                    if(returned[0]==null) {returned[0]=new JsonObject();returned[0].addProperty("actor","One");List<String> candidates=names(one.getCardsIn(ZoneType.Hand));Collections.sort(candidates);returned[0].add("cards",new Gson().toJsonTree(candidates));}
                    List<String> selected=names(result);Collections.reverse(selected);returned[0].add("selected",new Gson().toJsonTree(selected));
                }
                return result;
            }
            @Override public boolean confirmAction(SpellAbility sa,forge.game.player.PlayerActionConfirmMode mode,String message,List<String> options,Card shown,Map<String,Object> params) {
                assertEquals(sa.getHostCard().getName(),"Ponder");assertNull(shuffle[0]);shuffle[0]=new JsonObject();shuffle[0].addProperty("actor","One");shuffle[0].addProperty("shuffle",shuffled());
                List<String> actual=names(one.getTopXCardsFromLibrary(3));assertEquals(actual,ordered());if(order[0]!=null)order[0].add("selected",new Gson().toJsonTree(actual));return shuffled();
            }
            @Override public CardCollectionView cheatShuffle(CardCollectionView cards) {
                assertTrue(shuffled());calls[1]++;List<String> expected=new ArrayList<>();expected.add("Mountain");expected.addAll(finalLibrary());CardCollection result=new CardCollection();
                for(String name:expected)for(Card c:cards)if(c.getName().equals(name))result.add(c);assertEquals(result.size(),cards.size());assertEquals(new HashSet<>(result),new HashSet<>(cards));return result;
            }
        });
        SpellAbility mana=objects.get(1).getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
        int spellId=scenario.getAsJsonArray("decisions").get(1).getAsJsonObject().getAsJsonObject("action").getAsJsonObject("CastSpell").get("spell").getAsInt();
        SpellAbility spell=objects.get(spellId).getFirstSpellAbility();spell.setActivatingPlayer(one);assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,playing->playing.resetTargets()));
        assertEquals(game.getStack().size(),1);JsonObject afterCast=projection(game,one,two);game.getStack().resolveStack();JsonObject beforeLoss=(name().equals("ponderEmpty") || name().equals("brainstormShort") || name().equals("brainstormOne"))?projection(game,one,two):null;game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
        assertEquals(names(one.getCardsIn(ZoneType.Library)),finalLibrary());assertEquals(calls[1],shuffled()?1:0);
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name());result.add("after_cast",afterCast);result.add("before_loss",beforeLoss==null?JsonNull.INSTANCE:beforeLoss);result.add("order_request",order[0]==null?JsonNull.INSTANCE:order[0]);result.add("return_request",returned[0]==null?JsonNull.INSTANCE:returned[0]);result.add("shuffle_request",shuffle[0]==null?JsonNull.INSTANCE:shuffle[0]);result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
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
