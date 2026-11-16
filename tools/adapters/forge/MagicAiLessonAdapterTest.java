package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import org.apache.commons.lang3.tuple.ImmutablePair;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Exact-input bounce and conditional selection bridge: original cards and effects. */
public class MagicAiLessonAdapterTest extends AITest {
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
    private void resolveTop(Game game) {
        game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
    }
    private void tap(Game game,Player actor,Card card) {
        SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("bounceGone","81c81a7a5839e4f70fd8e439ed4dd0091ab3c6f1c085077d251b48374df117d3");
        hashes.put("bounceOpponent","b1cb40a87f1b77962d3ee96b76b38abecdbe492c9ec16f99cba7734a418d83b6");
        hashes.put("bounceOwn","d275a95db003fc8de5aaab319fb5bd0dc1c156c8daf95d731bf9d205ebcf8dad");
        hashes.put("flowOne","660cfa5570f2e8088f0c57046b0ec3ac31d8ef217ad72781abcfddbc0b4a15c5");
        hashes.put("flowSurveil","f3ee9863470ed24e0d78f629f53e5d88f162b55d16a3008775f46d88a9343d5a");
        hashes.put("flowTwo","a9e0a4963a55ff1bc0ca4cd16958a94f07e0d50a613b6b799e6301b1c213b19f");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean flow=name.startsWith("flow"),trigger=name.equals("flowSurveil"),gone=name.equals("bounceGone");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Map<Integer,Card> objects=new HashMap<>();int id=1;
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();Player owner=object.get("owner").getAsString().equals("One")?one:two;
            Card card=addCardToZone(object.get("card").getAsString(),owner,ZoneType.valueOf(object.get("zone").getAsString()));
            card.setSickness(false);objects.put(id++,card);
        }
        game.getAction().checkStateEffects(false,new HashSet<>());
        final JsonObject[] surveil={null},selection={null};
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()) {
            @Override public ImmutablePair<CardCollection,CardCollection> arrangeForSurveil(CardCollection top) {
                assertSame(actor,one);assertNull(surveil[0]);assertTrue(trigger);assertEquals(top.size(),1);assertEquals(top.get(0).getName(),"Ponder");
                surveil[0]=new JsonObject();surveil[0].addProperty("actor","One");JsonArray cards=new JsonArray();for(Card c:top)cards.add(c.getName());surveil[0].add("cards",cards);
                return new ImmutablePair<>(new CardCollection(),new CardCollection(top));
            }
            @Override public <T extends forge.game.GameEntity> List<T> chooseEntitiesForEffect(forge.util.collect.FCollectionView<T> options,int min,int max,forge.game.player.DelayedReveal reveal,SpellAbility sa,String title,Player related,Map<String,Object> params) {
                assertSame(actor,one);assertSame(related,one);assertEquals(sa.getHostCard().getName(),"Flow State");assertNull(selection[0]);assertEquals(min,max);
                selection[0]=new JsonObject();selection[0].addProperty("actor","One");selection[0].addProperty("count",max);JsonArray cards=new JsonArray();for(T c:options)cards.add(c.getName());selection[0].add("cards",cards);
                List<T> chosen=new ArrayList<>();
                for(String card:name.equals("flowOne")?Arrays.asList("Forest"):Arrays.asList("Forest","Mountain")) {
                    T match=null;for(T c:options)if(c.getName().equals(card))match=c;assertNotNull(match);chosen.add(match);
                }
                assertEquals(chosen.size(),max);return chosen;
            }
            @Override public forge.game.card.CardCollectionView orderMoveToZoneList(forge.game.card.CardCollectionView cards,ZoneType zone,SpellAbility source) {
                assertSame(actor,one);assertEquals(zone,ZoneType.Library);assertEquals(source.getHostCard().getName(),"Flow State");
                CardCollection result=new CardCollection();for(String name:Arrays.asList("Grizzly Bears","Mountain"))for(Card c:cards)if(c.getName().equals(name))result.add(c);
                assertEquals(result.size(),cards.size());return result;
            }
        });
        tap(game,one,objects.get(1));if(flow)tap(game,one,objects.get(2));
        SpellAbility spell=objects.get(flow?3:2).getFirstSpellAbility();spell.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,playing->{playing.resetTargets();if(!flow)playing.getTargets().add(objects.get(3));}));
        game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
        assertEquals(game.getStack().size(),trigger?2:1);assertNull(selection[0]);assertNull(surveil[0]);JsonObject afterCast=projection(game,one,two),afterInteraction=null;
        if(gone) {
            tap(game,two,objects.get(5));SpellAbility bolt=objects.get(6).getFirstSpellAbility();bolt.setActivatingPlayer(two);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(two,bolt,playing->{playing.resetTargets();playing.getTargets().add(objects.get(3));}));
        }
        if(trigger || gone) {resolveTop(game);assertEquals(game.getStack().size(),1);afterInteraction=projection(game,one,two);}
        resolveTop(game);assertEquals(game.getStack().size(),0);
        JsonObject result=projection(game,one,two);result.add("after_cast",afterCast);
        if(trigger || gone)result.add(trigger?"after_trigger":"after_response",afterInteraction);
        if(trigger)assertNotNull(surveil[0]);else assertNull(surveil[0]);
        if(flow) {
            assertNotNull(selection[0]);List<String> library=new ArrayList<>();for(Card c:one.getCardsIn(ZoneType.Library))library.add(c.getName());
            assertEquals(library,name.equals("flowOne")?Arrays.asList("Grizzly Bears","Mountain"):Arrays.asList("Grizzly Bears"));
        } else assertNull(selection[0]);
        result.add("surveil_request",surveil[0]==null?JsonNull.INSTANCE:surveil[0]);result.add("selection_request",selection[0]==null?JsonNull.INSTANCE:selection[0]);
        result.addProperty("scenario",name);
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
