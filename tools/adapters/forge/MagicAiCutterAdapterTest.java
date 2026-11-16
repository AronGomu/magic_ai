package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Exact-input Cutter bridge: original flurry, tokens, prowess and equip. */
public class MagicAiCutterAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    private JsonObject projection(Game game,Player one,Player two) {
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());
        JsonArray counts=new JsonArray();counts.add(one.getSpellsCastThisTurn());counts.add(two.getSpellsCastThisTurn());
        JsonObject result=new JsonObject();result.add("cast_counts",counts);result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    private void resolveTop(Game game) {
        game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
    }
    private void tap(Game game,Player actor,Card card) {
        SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));
    }
    private void bolt(Game game,Player one,Player two,Card card,Card land) {
        tap(game,one,land);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,playing->{playing.resetTargets();playing.getTargets().add(two);}));
        game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("cutterAttach","6ea55aa662eb368a4df228ffb2bb192f464b207b8321a22c2181d04bf74ea12a");
        hashes.put("cutterBounceToken","00a6bc0e1e2b35d63f020d569d9cb14064232c78c1245e684454dc9cc54983f7");
        hashes.put("cutterDecline","67fe1d026652e74c8f0f9a2768acc3eff9c3cad082970dd8fff5df1596c00590");
        hashes.put("cutterEquip","9be6c99c57e574877a071eb859b27be40c424cab5f4901dc4f27add8e862aa26");
        hashes.put("cutterProwess","e1cb86ed53dda2bb975733a83670f64eccff84d2183c664230b4600f8cae1a8f");
        hashes.put("cutterStifled","1d9417f5823c2cab7b582b0636a23173a59d71e1eb62160ae3716ce8e472c316");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Map<Integer,Card> objects=new TreeMap<>();int id=1;
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();Player owner=object.get("owner").getAsString().equals("One")?one:two;
            Card card=addCardToZone(object.get("card").getAsString(),owner,ZoneType.valueOf(object.get("zone").getAsString()));
            card.setSickness(false);objects.put(id++,card);
        }
        game.getAction().checkStateEffects(false,new HashSet<>());
        final JsonObject[] attachRequest={null};final Card[] target={null};
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()) {
            @Override public <T extends forge.game.GameEntity> T chooseSingleEntityForEffect(forge.util.collect.FCollectionView<T> options,forge.game.player.DelayedReveal reveal,SpellAbility sa,String title,boolean optional,Player related,Map<String,Object> params) {
                assertSame(actor,one);assertEquals(sa.getHostCard().getName(),"Cori-Steel Cutter");assertEquals(options.size(),1);assertTrue(options.get(0) instanceof Card);
                target[0]=(Card)options.get(0);assertEquals(target[0].getName(),"Monk Token");assertTrue(target[0].isToken());return options.get(0);
            }
            @Override public boolean confirmAction(SpellAbility sa,forge.game.player.PlayerActionConfirmMode mode,String message,List<String> options,Card shown,Map<String,Object> params) {
                assertSame(actor,one);assertEquals(sa.getHostCard().getName(),"Cori-Steel Cutter");assertTrue(sa.hasParam("Optional"));assertNull(attachRequest[0]);assertNotNull(target[0]);
                attachRequest[0]=new JsonObject();attachRequest[0].addProperty("actor","One");attachRequest[0].addProperty("equipment",sa.getHostCard().getName());attachRequest[0].addProperty("creature",target[0].getName());
                return !name.equals("cutterDecline") && !name.equals("cutterEquip");
            }
        });
        List<Card> bolts=new ArrayList<>();for(Card c:objects.values())if(c.getName().equals("Lightning Bolt"))bolts.add(c);
        bolt(game,one,two,bolts.get(0),objects.get(2));assertEquals(game.getStack().size(),1);resolveTop(game);
        bolt(game,one,two,bolts.get(1),objects.get(3));assertEquals(game.getStack().size(),2);JsonObject afterSecondCast=projection(game,one,two);
        if(name.equals("cutterStifled")) {
            SpellAbility flurry=game.getStack().peekAbility();tap(game,two,objects.get(6));SpellAbility stifle=objects.get(7).getFirstSpellAbility();stifle.setActivatingPlayer(two);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(two,stifle,playing->{playing.resetTargets();playing.getTargets().add(flurry);}));
        }
        resolveTop(game);assertEquals(game.getStack().size(),1);JsonObject afterFlurry=projection(game,one,two);resolveTop(game);
        JsonObject afterThirdCast=null,afterProwess=null;
        Card monk=null;for(Card c:one.getCardsIn(ZoneType.Battlefield))if(c.isToken())monk=c;
        if(name.equals("cutterProwess") || name.equals("cutterBounceToken")) {
            assertNotNull(monk);
            if(name.equals("cutterProwess"))bolt(game,one,two,bolts.get(2),objects.get(4));
            else {
                tap(game,one,objects.get(4));SpellAbility bounce=objects.get(7).getFirstSpellAbility();bounce.setActivatingPlayer(one);final Card token=monk;
                assertTrue(ComputerUtil.handlePlayingSpellAbility(one,bounce,playing->{playing.resetTargets();playing.getTargets().add(token);}));
                game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
            }
            assertEquals(game.getStack().size(),2);afterThirdCast=projection(game,one,two);resolveTop(game);assertEquals(game.getStack().size(),1);afterProwess=projection(game,one,two);resolveTop(game);
        }
        if(name.equals("cutterEquip")) {
            assertNotNull(monk);tap(game,one,objects.get(4));tap(game,one,objects.get(5));
            SpellAbility equip=null;for(SpellAbility ability:objects.get(1).getSpellAbilities())if(ability.isEquip())equip=ability;assertNotNull(equip);equip.setActivatingPlayer(one);final Card token=monk;
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one,equip,playing->{playing.resetTargets();playing.getTargets().add(token);}));resolveTop(game);
        }
        assertEquals(game.getStack().size(),0);JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_second_cast",afterSecondCast);result.add("after_flurry",afterFlurry);
        if(afterThirdCast!=null) {result.add("after_third_cast",afterThirdCast);result.add("after_prowess",afterProwess);}
        if(name.equals("cutterStifled"))assertNull(attachRequest[0]);else assertNotNull(attachRequest[0]);result.add("attach_request",attachRequest[0]==null?JsonNull.INSTANCE:attachRequest[0]);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
    }
    private JsonObject normalize(Player player) {
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>(),tokens=new ArrayList<>(),attachments=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Hand))hand.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Graveyard))graveyard.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Battlefield)) {
            battlefield.add(card.getName()+"|"+card.isTapped());
            if(card.isToken())tokens.add(card.getName());
            if(card.getAttachedTo()!=null)attachments.add(card.getName()+"|"+card.getAttachedTo().getName());
            if(card.isCreature())creatures.add(card.getName()+"|"+card.getNetPower()+"|"+card.getNetToughness()+"|"+card.getDamage());
        }
        Collections.sort(tokens);Collections.sort(attachments);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);Collections.sort(creatures);
        Gson gson=new Gson();JsonObject result=new JsonObject();result.addProperty("life",player.getLife());
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));result.add("tokens",gson.toJsonTree(tokens));result.add("attachments",gson.toJsonTree(attachments));return result;
    }
}
