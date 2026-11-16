package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.LobbyPlayerAi;
import forge.ai.PlayerControllerAi;
import forge.StaticData;
import forge.MulliganDefs;
import forge.deck.Deck;
import forge.game.*;
import forge.game.card.*;
import forge.game.player.*;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Start real games through native London mulligans and opening abilities. */
public class MagicAiLeylineOpeningAdapterTest extends AITest {
    private static final String LEYLINE="Leyline of the Void";
    private static final class OpeningDone extends RuntimeException {private static final long serialVersionUID=1L;}
    @DataProvider(name="cases")public Object[][] cases()throws Exception{try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).toArray(Object[][]::new);}}
    private List<String> names(Iterable<Card> cards){List<String> r=new ArrayList<>();for(Card c:cards)r.add(c.getName());Collections.sort(r);return r;}
    @Test(dataProvider="cases")public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("leylineAbsent","4b66b2fb0b52620eaeee10a0f6e934a8d9a6e0182a95475c86e562b698ce9784");
        hashes.put("leylineBothStartOne","86fd4fd665abcb6ee024485085d401d71a8a137236699bbeeaaa28d8a33f094e");
        hashes.put("leylineBothStartTwo","c27e9b46b94589005125ab6903153a7c064686a96ed154fec6b61468b749493d");
        hashes.put("leylineBottomStartOne","18a5fa6c2124caa6228de5ed271d025d1615ceb82fbd4331c9ffa7fc0a5a098c");
        hashes.put("leylineBottomStartTwo","0c1c7b07861805ea0f8ce50615941d84dc22c39f78e56bc09b855978291cc3dd");
        hashes.put("leylineDeclineAll","bb5656291744344ce275d2abd3fbb8a7759d77ba8118751e9539f1bd357d4b44");
        hashes.put("leylineMulliganRetained","df4e768659caf1dcb11113c41b825a6065970bf2c8d1a68b94e2d51f4bb2d23a");
        hashes.put("leylineOpponentOnly","3f106685897dd7c2eaf272193fa2f08a81445052e4c675e7849262413a09f5a1");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        List<RegisteredPlayer> registered=Arrays.asList(new RegisteredPlayer(new Deck()).setPlayer(new LobbyPlayerAi("One",null)),new RegisteredPlayer(new Deck()).setPlayer(new LobbyPlayerAi("Two",null)));
        GameRules rules=new GameRules(GameType.Constructed);Game game=new Game(registered,rules,new Match(rules,registered,"Opening test"));List<Player> players=game.getPlayers();assertEquals(players.size(),2);
        String starting=scenario.getAsJsonObject("opening").get("starting_player").getAsString();Player first=players.get(starting.equals("One")?0:1);
        Map<String,List<Boolean>> mulligans=new HashMap<>();Map<String,Integer> wanted=new HashMap<>();JsonObject mulliganCalls=new JsonObject();JsonArray openingCalls=new JsonArray(),bottomCalls=new JsonArray();int[] decisions={0,0};boolean[] kept={false,false};
        for(String seat:Arrays.asList("One","Two")){mulligans.put(seat,new ArrayList<>());wanted.put(seat,0);mulliganCalls.add(seat,new JsonArray());}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject(),a=d.getAsJsonObject("action");String seat=d.get("actor").getAsString();if(a.has("Mulligan"))mulligans.get(seat).add(a.getAsJsonObject("Mulligan").get("take").getAsBoolean());if(a.has("BeginOnBattlefield")&&!a.getAsJsonObject("BeginOnBattlefield").get("card").isJsonNull())wanted.put(seat,wanted.get(seat)+1);}
        for(int index=0;index<2;index++){
            final int i=index;Player player=players.get(i);String seat=i==0?"One":"Two";player.setLife(20,null);
            for(JsonElement e:scenario.getAsJsonObject("opening").getAsJsonArray("decks").get(i).getAsJsonArray())addCardToZone(e.getAsString(),player,ZoneType.Library);
            assertEquals(player.getCardsIn(ZoneType.Library).size(),7);
            player.dangerouslySetController(new PlayerControllerAi(game,player,player.getLobbyPlayer()){
                @Override public Player chooseStartingPlayer(boolean isFirstGame){return first;}
                @Override public boolean mulliganKeepHand(Player startingPlayer,int cardsToReturn){
                    assertSame(startingPlayer,first);assertTrue(decisions[i]<mulligans.get(seat).size());boolean take=mulligans.get(seat).get(decisions[i]++);JsonObject r=new JsonObject();r.addProperty("take",take);r.add("hand",new Gson().toJsonTree(names(player.getCardsIn(ZoneType.Hand))));mulliganCalls.getAsJsonArray(seat).add(r);if(!take)kept[i]=true;return !take;
                }
                @Override public CardCollectionView tuckCardsViaMulligan(CardCollectionView hand,int count){
                    assertEquals(count,1);String wanted=name.equals("leylineMulliganRetained")?"Swamp":LEYLINE;Card chosen=null;for(Card c:hand)if(c.getName().equals(wanted)){chosen=c;break;}assertNotNull(chosen);JsonObject r=new JsonObject();r.addProperty("actor",seat);r.add("candidates",new Gson().toJsonTree(names(hand)));r.add("selected",new Gson().toJsonTree(Collections.singletonList(wanted)));bottomCalls.add(r);return new CardCollection(chosen);
                }
                @Override public List<SpellAbility> chooseSaToActivateFromOpeningHand(List<SpellAbility> options){
                    assertTrue(kept[0]&&kept[1]);List<String> candidates=new ArrayList<>();for(SpellAbility sa:options){assertSame(sa.getActivatingPlayer(),player);assertEquals(sa.getHostCard().getName(),LEYLINE);assertTrue(player.getCardsIn(ZoneType.Hand).contains(sa.getHostCard()));candidates.add(LEYLINE);}Collections.sort(candidates);int count=wanted.get(seat);assertTrue(count<=options.size());List<SpellAbility> selected=new ArrayList<>(options.subList(0,count));JsonObject r=new JsonObject();r.addProperty("actor",seat);r.add("candidates",new Gson().toJsonTree(candidates));r.add("selected",new Gson().toJsonTree(Collections.nCopies(count,LEYLINE)));openingCalls.add(r);return selected;
                }
            });
        }
        MulliganDefs.MulliganRule oldRule=StaticData.instance().getMulliganRule();boolean oldFiltered=StaticData.instance().getFilteredHandsEnabled();boolean stopped=false;
        try{StaticData.instance().setMulliganRule(MulliganDefs.MulliganRule.London);StaticData.instance().setFilteredHandsEnabled(false);try{game.getAction().startGame(null,()->{throw new OpeningDone();});}catch(OpeningDone done){stopped=true;}}
        finally{StaticData.instance().setMulliganRule(oldRule);StaticData.instance().setFilteredHandsEnabled(oldFiltered);}
        assertTrue(stopped);assertSame(game.getStartingPlayer(),first);assertTrue(game.getStack().isEmpty());JsonObject result=new JsonObject();result.addProperty("scenario",name);result.addProperty("starting_player",starting);result.addProperty("stack_size",0);JsonArray shown=new JsonArray();
        for(int i=0;i<2;i++){
            Player p=players.get(i);String seat=i==0?"One":"Two";assertEquals(decisions[i],mulligans.get(seat).size());JsonObject r=new JsonObject();r.addProperty("life",p.getLife());r.add("hand",new Gson().toJsonTree(names(p.getCardsIn(ZoneType.Hand))));List<String> library=new ArrayList<>();for(Card c:p.getCardsIn(ZoneType.Library))library.add(c.getName());r.add("library",new Gson().toJsonTree(library));r.add("graveyard",new Gson().toJsonTree(names(p.getCardsIn(ZoneType.Graveyard))));r.add("exile",new Gson().toJsonTree(names(p.getCardsIn(ZoneType.Exile))));List<String> battlefield=new ArrayList<>();for(Card c:p.getCardsIn(ZoneType.Battlefield))battlefield.add(c.getName()+"|"+c.isTapped());Collections.sort(battlefield);assertEquals(battlefield.size(),wanted.get(seat).intValue());r.add("battlefield",new Gson().toJsonTree(battlefield));int[] mana=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int k=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;mana[k]++;}r.add("mana",new Gson().toJsonTree(mana));shown.add(r);
        }
        result.add("players",shown);result.add("opening_choices",openingCalls);result.add("bottom_choices",bottomCalls);result.add("mulligan_choices",mulliganCalls);JsonObject diagnostics=new JsonObject();diagnostics.addProperty("native_start_completed",stopped);diagnostics.addProperty("opening_menus",openingCalls.size());JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
