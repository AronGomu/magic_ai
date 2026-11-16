package org.mage.test.magicai;
import com.google.gson.*;
import mage.abilities.Ability;
import mage.cards.*;
import mage.cards.basiclands.Swamp;
import mage.cards.decks.Deck;
import mage.cards.l.LeylineOfTheVoid;
import mage.constants.*;
import mage.game.*;
import mage.game.mulligan.MulliganType;
import mage.players.*;
import mage.target.TargetCard;
import mage.target.Target;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;

/** Real Game.start and London mulligan/opening card abilities; stop before turns. */
@RunWith(Parameterized.class)
public class MagicAiLeylineOpeningAdapterTest {
    private static final String LEYLINE="Leyline of the Void";
    private final Path input;private JsonObject scenario;private Game game;private Scripted one,two;
    private final Map<String,List<Boolean>> mulligans=new HashMap<>();
    private final Map<String,Integer> wanted=new HashMap<>();
    private final JsonArray openingCalls=new JsonArray(),bottomCalls=new JsonArray();
    private final JsonObject mulliganCalls=new JsonObject();
    private boolean enteredPlay;
    public MagicAiLeylineOpeningAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}")public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).collect(Collectors.toList());}
    }
    private List<String> names(Collection<? extends Card> cards){return cards.stream().map(Card::getName).sorted().collect(Collectors.toList());}
    private String seat(UUID id){return id.equals(one.getId())?"One":"Two";}
    private class Scripted extends StubPlayer {
        final String seat;int decisions,placements,asked;boolean kept;JsonObject opening;
        Scripted(String seat){super(seat,RangeOfInfluence.ALL);this.seat=seat;}
        @Override public boolean chooseMulligan(Game g){
            assertTrue(decisions<mulligans.get(seat).size());boolean take=mulligans.get(seat).get(decisions++);JsonObject r=new JsonObject();r.addProperty("take",take);r.add("hand",new Gson().toJsonTree(names(getHand().getCards(g))));mulliganCalls.getAsJsonArray(seat).add(r);if(!take)kept=true;return take;
        }
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game g){
            if(target.getFilter().getMessage().endsWith(" more) to put on the bottom of your library")){
                List<UUID> candidates=new ArrayList<>(target.possibleTargets(getId(),source,g));
                for(UUID id:chooseDiscardBottom(g,target.getMinNumberOfTargets(),candidates)){assertTrue(target.canTarget(getId(),id,source,g));target.add(id,g);}return true;
            }
            return super.chooseTarget(outcome,target,source,g);
        }
        @Override public List<UUID> chooseDiscardBottom(Game g,int count,List<UUID> ids){
            assertEquals(1,count);String wanted=scenario.get("name").getAsString().equals("leylineMulliganRetained")?"Swamp":LEYLINE;
            UUID selected=ids.stream().filter(id->g.getCard(id).getName().equals(wanted)).findFirst().get();JsonObject r=new JsonObject();r.addProperty("actor",seat);r.add("candidates",new Gson().toJsonTree(names(getHand().getCards(g))));r.add("selected",new Gson().toJsonTree(Collections.singletonList(wanted)));bottomCalls.add(r);return Collections.singletonList(selected);
        }
        @Override public boolean chooseTarget(Outcome outcome,Cards cards,TargetCard target,Ability source,Game g){
            assertTrue(cards.getCards(g).stream().allMatch(c->c.getName().equals(LEYLINE)));assertTrue(one.kept&&two.kept);UUID id=cards.iterator().next();target.add(id,g);return true;
        }
        @Override public boolean chooseUse(Outcome outcome,String message,Ability source,Game g){
            assertEquals("Put "+LEYLINE+" on the battlefield?",message);assertTrue(one.kept&&two.kept);
            if(opening==null){opening=new JsonObject();opening.addProperty("actor",seat);List<String> eligible=getHand().getCards(g).stream().filter(c->c.getName().equals(LEYLINE)).map(Card::getName).sorted().collect(Collectors.toList());opening.add("candidates",new Gson().toJsonTree(eligible));opening.add("selected",new JsonArray());openingCalls.add(opening);}
            asked++;boolean use=placements<wanted.get(seat);if(use){placements++;opening.getAsJsonArray("selected").add(LEYLINE);}return use;
        }
    }
    @Test public void runScenario()throws Exception {
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("leylineAbsent","4b66b2fb0b52620eaeee10a0f6e934a8d9a6e0182a95475c86e562b698ce9784");
        hashes.put("leylineBothStartOne","86fd4fd665abcb6ee024485085d401d71a8a137236699bbeeaaa28d8a33f094e");
        hashes.put("leylineBothStartTwo","c27e9b46b94589005125ab6903153a7c064686a96ed154fec6b61468b749493d");
        hashes.put("leylineBottomStartOne","18a5fa6c2124caa6228de5ed271d025d1615ceb82fbd4331c9ffa7fc0a5a098c");
        hashes.put("leylineBottomStartTwo","0c1c7b07861805ea0f8ce50615941d84dc22c39f78e56bc09b855978291cc3dd");
        hashes.put("leylineDeclineAll","bb5656291744344ce275d2abd3fbb8a7759d77ba8118751e9539f1bd357d4b44");
        hashes.put("leylineMulliganRetained","df4e768659caf1dcb11113c41b825a6065970bf2c8d1a68b94e2d51f4bb2d23a");
        hashes.put("leylineOpponentOnly","3f106685897dd7c2eaf272193fa2f08a81445052e4c675e7849262413a09f5a1");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        for(String seat:Arrays.asList("One","Two")){mulligans.put(seat,new ArrayList<>());wanted.put(seat,0);mulliganCalls.add(seat,new JsonArray());}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject(),a=d.getAsJsonObject("action");String seat=d.get("actor").getAsString();if(a.has("Mulligan"))mulligans.get(seat).add(a.getAsJsonObject("Mulligan").get("take").getAsBoolean());if(a.has("BeginOnBattlefield")&&!a.getAsJsonObject("BeginOnBattlefield").get("card").isJsonNull())wanted.put(seat,wanted.get(seat)+1);}
        game=new TwoPlayerDuel(MultiplayerAttackOption.LEFT,RangeOfInfluence.ALL,MulliganType.LONDON.getMulligan(0),60,20,7){@Override protected void play(UUID nextPlayerId){enteredPlay=true;assertEquals(getStartingPlayerId(),nextPlayerId);}};
        GameOptions options=new GameOptions();options.skipInitShuffling=true;game.setGameOptions(options);one=new Scripted("One");two=new Scripted("Two");int index=0;
        for(Scripted player:Arrays.asList(one,two)){Deck deck=new Deck();for(JsonElement e:scenario.getAsJsonObject("opening").getAsJsonArray("decks").get(index++).getAsJsonArray()){String card=e.getAsString();assertTrue(card.equals(LEYLINE)||card.equals("Swamp"));CardSetInfo info=new CardSetInfo(card,"TEST","1",Rarity.RARE);deck.getCards().add(card.equals(LEYLINE)?new LeylineOfTheVoid(player.getId(),info):new Swamp(player.getId(),info));}assertEquals(7,deck.getCards().size());game.loadCards(deck.getCards(),player.getId());game.addPlayer(player,deck);}
        String starting=scenario.getAsJsonObject("opening").get("starting_player").getAsString();game.start(starting.equals("One")?one.getId():two.getId());assertTrue(enteredPlay);assertEquals(starting,seat(game.getStartingPlayerId()));
        JsonObject result=new JsonObject();result.addProperty("scenario",name);result.addProperty("starting_player",starting);JsonArray players=new JsonArray();
        for(Scripted player:Arrays.asList(one,two)){
            assertEquals(mulligans.get(player.seat).size(),player.decisions);assertEquals(wanted.get(player.seat).intValue(),player.placements);if(player.opening!=null)assertEquals(player.opening.getAsJsonArray("candidates").size(),player.asked);
            Player p=game.getPlayer(player.getId());JsonObject r=new JsonObject();r.addProperty("life",p.getLife());r.add("hand",new Gson().toJsonTree(names(p.getHand().getCards(game))));r.add("library",new Gson().toJsonTree(p.getLibrary().getCardList().stream().map(id->game.getCard(id).getName()).collect(Collectors.toList())));r.add("graveyard",new Gson().toJsonTree(names(p.getGraveyard().getCards(game))));r.add("exile",new Gson().toJsonTree(names(game.getExile().getCardsOwned(game,p.getId()))));List<String> battlefield=game.getBattlefield().getAllActivePermanents(p.getId()).stream().map(c->c.getName()+"|"+c.isTapped()).sorted().collect(Collectors.toList());r.add("battlefield",new Gson().toJsonTree(battlefield));mage.players.ManaPool mana=p.getManaPool();r.add("mana",new Gson().toJsonTree(new int[]{mana.getWhite(),mana.getBlue(),mana.getBlack(),mana.getRed(),mana.getGreen(),mana.getColorless()}));players.add(r);
        }
        assertTrue(game.getStack().isEmpty());result.addProperty("stack_size",0);result.add("players",players);result.add("opening_choices",openingCalls);result.add("bottom_choices",bottomCalls);result.add("mulligan_choices",mulliganCalls);
        JsonObject diagnostics=new JsonObject();diagnostics.addProperty("native_start_completed",enteredPlay);diagnostics.addProperty("opening_asks",one.asked+two.asked);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
