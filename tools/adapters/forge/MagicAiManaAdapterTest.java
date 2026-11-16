package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import forge.game.spellability.*;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Project-owned exact-input mana activation scenarios. Native costs and effects execute unchanged. */
public class MagicAiManaAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private void resolveTop(Game game){game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
    private JsonObject projection(Game game,Player one,Player two){
        JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));result.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Card p:game.getCardsIn(ZoneType.Battlefield))owners.add(p.getName()+"|"+(p.getOwner()==one?"One":"Two")+"|"+(p.getController()==one?"One":"Two"));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));List<String> controllers=new ArrayList<>();for(forge.game.spellability.SpellAbilityStackInstance item:game.getStack())controllers.add(item.getSpellAbility().getActivatingPlayer()==one?"One":"Two");Collections.reverse(controllers);result.add("stack_controllers",new Gson().toJsonTree(controllers));JsonArray mana=new JsonArray();for(Player p:Arrays.asList(one,two)){int[] amounts=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;amounts[i]++;}mana.add(new Gson().toJsonTree(amounts));}result.add("mana",mana);return result;
    }
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();
        String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("petalBlack","e6df9edda28ac395ebe89c4e7665125f38e0ed0da6b0b18a0691d2615f69e354");
        hashes.put("petalBlue","cabb5dda60df4e587d719b2984f12a3918d3a47068e763874abaa31ecff66b26");
        hashes.put("petalCastsBolt","f0bc0dbc2e55583c2bb0fde88bc3136fc996c8745ea341ad5ad5c06c85b336b9");
        hashes.put("petalGreen","8e9364caa6780a8cd0ac73ed95a1d9793ab355f4c935a7e6004e238e60bfb916");
        hashes.put("petalRed","84168429405cb7dfc423bfda223739a7e125de896053cf9c1e104185a860d23b");
        hashes.put("petalWhite","5e5472e5f84aaed1832dc82f894db615b8698990c006c88d6afdf89dce9f6954");
        hashes.put("tombCastsOrb","65f4eced155f9c00c58de078d2677a7e16311297f5974789052f45557335e11d");
        hashes.put("tombTwoColorless","81d771749290fa320d2c35849a81bdcdd6b78175b160e46c745e2948a6ea0b3e");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();Card card=addCardToZone(o.get("card").getAsString(),one,ZoneType.valueOf(o.get("zone").getAsString()));cards.add(card);}
        final byte[] selected={0};final int[] calls={0};
        one.dangerouslySetController(new forge.ai.PlayerControllerAi(game,one,one.getLobbyPlayer()){
            @Override public byte chooseColor(String message,SpellAbility ability,forge.card.ColorSet options){assertEquals(ability.getHostCard().getName(),"Lotus Petal");assertEquals(options.countColors(),5);assertTrue(options.hasAnyColor(selected[0]));calls[0]++;return selected[0];}
        });
        JsonObject after=null;int index=0,passes=0,event=scenario.getAsJsonArray("assertions").get(0).getAsJsonObject().get("checkpoint").getAsInt();
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){resolveTop(game);passes=0;}}
            else{
                passes=0;JsonObject a=raw.getAsJsonObject();
                if(a.has("TapLand")){
                    JsonObject spec=a.getAsJsonObject("TapLand");int id=spec.get("source").getAsInt();Card card=id<=cards.size()?cards.get(id-1):one.getCardsIn(ZoneType.Battlefield).stream().filter(c->c.getName().equals("Lotus Petal")).findFirst().orElseThrow();
                    String color=spec.get("mana").getAsString();selected[0]=color.equals("White")?forge.card.MagicColor.WHITE:color.equals("Blue")?forge.card.MagicColor.BLUE:color.equals("Black")?forge.card.MagicColor.BLACK:color.equals("Red")?forge.card.MagicColor.RED:color.equals("Green")?forge.card.MagicColor.GREEN:0;
                    SpellAbility ability=card.getManaAbilities().get(0);ability.setActivatingPlayer(one);assertTrue(ability.isManaAbility());assertTrue(ComputerUtil.playNoStack(one,ability,game,false));game.getAction().checkStateEffects(false,new HashSet<>());assertEquals(game.getStack().size(),0);
                }else{
                    JsonObject spec=a.getAsJsonObject(a.has("CastSpell")?"CastSpell":"Cast");Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(one);assertTrue(spell.canPlay());
                    assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,playing->{if(playing.usesTargeting()){playing.resetTargets();playing.getTargets().add(two);}assertTrue(game.getStack().hasLegalTargeting(playing));}));
                }
            }
            if(++index==event)after=projection(game,one,two);
        }
        assertEquals(calls[0],name.startsWith("petal")?1:0);assertNotNull(after);
        JsonObject result=projection(game,one,two);result.add("after_activation",after);result.addProperty("scenario",name);result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result));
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
        List<String> exile=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Exile))exile.add(card.getName());
        Collections.sort(exile);result.add("exile",gson.toJsonTree(exile));
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));return result;
    }
}
