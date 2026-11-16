package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import forge.game.spellability.*;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Original Charm mode selection and original spell execution over hash-pinned fixtures. */
public class MagicAiModalAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    private void tap(Game game,Card land,Player player) {
        SpellAbility mana=land.getManaAbilities().get(0);mana.setActivatingPlayer(player);assertTrue(ComputerUtil.playNoStack(player,mana,game,false));
    }
    private JsonObject projection(Game game,Player one,Player two) {
        JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));result.add("players",players);
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    @Test(dataProvider="cases") public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("abradeArtifact","b7c84b89fd2403b6be70544c76dd373464dbba71738dd68f0f161bd863f31bba");
        hashes.put("abradeCreature","6c1d6b6a155273a4f8534f2bb77b1c72a977af858b4171bd260f9697d92d1072");
        hashes.put("abradeLostTarget","3d19dc094aad67078fd744edf6d19eabc5eae9d7c963bf551f1349fead227da1");
        hashes.put("hydroCounterRed","1d9457fd719eac72c6d454f3cc14e9c66b620ea6887fa504574313b45f71a785");
        hashes.put("hydroCounterWrongColorCreature","9bd4d3e688e2c9569ca2c11511e5f6c15ccc28b94eb0b80a938f2504891d88f2");
        hashes.put("hydroDestroyRed","73574bfa968b004df75462a9e29c5d7770945b12ac98da7305d358ed87b96794");
        hashes.put("hydroDestroyWrongColorArtifact","b68c02d0496344bf9f8e4985d02342f94d30cf8421e7c5758545d4beb11d69a0");
        hashes.put("pyroCounterBlue","5f4189dddfec8a3d115b9439fecb238da99fc3e93431a808ae5fbddd1bd75fae");
        hashes.put("pyroCounterWrongColor","42daf13d46e1725d8229fdad5c48c0df56a2fd8b5916679b6212227e4d3d33f9");
        hashes.put("pyroDestroyBlue","de6325f3904d1296a1021df7d5c9f6b2a9dc07a9aecf2c3e22a172e3c7c9f6e7");
        hashes.put("pyroDestroyWrongColorLand","9fd99988575424962ac8cd41ff8422ade486fac3716fe8a302fc629088bdbc20");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {JsonObject o=e.getAsJsonObject();cards.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        final JsonObject[] choice={null};JsonObject castProjection=null;
        for(Player player:Arrays.asList(one,two)) player.dangerouslySetController(new PlayerControllerAi(game,player,player.getLobbyPlayer()) {
            @Override public List<AbilitySub> chooseModeForAbility(SpellAbility sa,List<AbilitySub> possible,int min,int num,boolean repeat) {
                JsonObject action=null;
                for(JsonElement e:scenario.getAsJsonArray("decisions")) {JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("CastMode"))action=d.getAsJsonObject("action").getAsJsonObject("CastMode");}
                assertNotNull(action);int mode=action.get("mode").getAsInt();List<AbilitySub> printed=sa.getAdditionalAbilityList("Choices");
                AbilitySub selected=printed.get(mode);assertTrue(possible.contains(selected),"Requested printed mode not offered by Forge");assertEquals(min,1);assertEquals(num,1);
                choice[0]=new JsonObject();choice[0].addProperty("actor",player==one?"One":"Two");choice[0].addProperty("mode",printed.indexOf(selected));return Collections.singletonList(selected);
            }
        });
        for(JsonElement e:scenario.getAsJsonArray("decisions")) {
            JsonObject d=e.getAsJsonObject();if(!d.get("action").isJsonObject())continue;
            JsonObject a=d.getAsJsonObject("action");Player player=d.get("actor").getAsString().equals("One")?one:two;
            if(a.has("TapForMana")) {tap(game,cards.get(a.getAsJsonObject("TapForMana").get("source").getAsInt()-1),player);continue;}
            String kind=a.has("CastMode")?"CastMode":a.has("Cast")?"Cast":a.has("CastSpell")?"CastSpell":"CastCreature";
            JsonObject spec=a.getAsJsonObject(kind);Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(player);
            SpellAbility stackTarget=game.getStack().isEmpty()?null:game.getStack().peekAbility();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(player,spell,playing->{
                for(SpellAbility part=playing;part!=null;part=part.getSubAbility())if(part.usesTargeting()) {
                    part.resetTargets();JsonObject target=spec.getAsJsonObject("target");
                    if(target.has("Player"))part.getTargets().add(target.get("Player").getAsString().equals("One")?one:two);
                    else {int id=target.get("Object").getAsInt();if(id>cards.size())part.getTargets().add(stackTarget);else part.getTargets().add(cards.get(id-1));}
                }
                assertTrue(game.getStack().hasLegalTargeting(playing),"Illegal target in original Forge engine");
            }));
            if(kind.equals("CastMode"))castProjection=projection(game,one,two);
        }
        assertNotNull(castProjection);assertNotNull(choice[0]);GameSimulator.resolveStack(game,two);
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_cast",castProjection);result.add("mode_choice",choice[0]);
        result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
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
