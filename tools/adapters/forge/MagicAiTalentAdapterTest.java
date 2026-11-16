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

/** Exact-input Class, graveyard targeting and Otter token bridge. */
public class MagicAiTalentAdapterTest extends AITest {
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
    private void bolt(Game game,Player one,Player two,Card card,Card land) {
        tap(game,one,land);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,playing->{playing.resetTargets();playing.getTargets().add(two);}));
        game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("talentEntry","b4697cac33acf87485b102dc3c94345efe9f437625165b8d11d74944634a2919");
        hashes.put("talentEntryStifled","44ec1afa2252d14204605939511628e16e15726391277628c8f383ffa697851b");
        hashes.put("talentLevelStifled","e5224817640deb45f07311921016cbb10a5edb0b735e5b3c695129e50c48cc37");
        hashes.put("talentLevelThree","c199167941d5e82254fd06cb4a426894301ed060410899ff7f6ea5d12c5f0f53");
        hashes.put("talentReturn","acfe5da1cdc6f56fc12507486871af38773b21ddca6fae6350bfd955d6d81fcc");
        hashes.put("talentReturnStifled","90b4415308e4e6bfaa01ce6c62a17a9c02218c29a3b79ee53f054567e6f0c377");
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
        final JsonObject[] targetRequest={null};
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()) {
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                for(SpellAbility sa:abilities) {
                    if(!sa.getHostCard().getName().equals("Stormchaser's Talent") || !sa.usesTargeting()) {super.orderAndPlaySimultaneousSa(Collections.singletonList(sa));continue;}
                    assertSame(actor,one);assertNull(targetRequest[0]);
                    List<forge.game.GameEntity> options=sa.getTargetRestrictions().getAllCandidates(sa);
                    if(options.isEmpty())continue;
                    List<String> candidates=new ArrayList<>();for(forge.game.GameEntity option:options)candidates.add(option.getName());Collections.sort(candidates);
                    String selected=name.equals("talentReturn")?"Ponder":"Lightning Bolt";
                    Card target=null;for(forge.game.GameEntity option:options)if(option.getName().equals(selected))target=(Card)option;
                    assertNotNull(target);assertTrue(sa.canTarget(target));sa.resetTargets();sa.getTargets().add(target);
                    targetRequest[0]=new JsonObject();targetRequest[0].addProperty("actor","One");targetRequest[0].add("candidates",new Gson().toJsonTree(candidates));targetRequest[0].addProperty("selected",target.getName());
                    assertTrue(ComputerUtil.playStack(sa,actor,game));
                }
            }

        });
        JsonObject afterActivation=null,afterEntry=null,afterLevelTwo=null;
        if(name.startsWith("talentEntry")) {
            tap(game,one,objects.get(2));SpellAbility spell=objects.get(1).getFirstSpellAbility();spell.setActivatingPlayer(one);assertTrue(ComputerUtil.handlePlayingSpellAbility(one,spell,null));
            resolveTop(game);assertEquals(game.getStack().size(),1);afterEntry=projection(game,one,two);
            if(name.equals("talentEntryStifled"))stifle(game,two,objects.get(4),objects.get(3));
            resolveTop(game);
        } else {
            int first=name.equals("talentReturn")?6:name.equals("talentLevelThree")?5:3;
            for(int i=first;i<first+4;i++)tap(game,one,objects.get(i));
            level(game,one,objects.get(1));afterActivation=projection(game,one,two);
            if(name.equals("talentLevelStifled")) {stifle(game,two,objects.get(7),objects.get(8));resolveTop(game);}
            else {
                resolveTop(game);afterLevelTwo=projection(game,one,two);
                if(name.equals("talentReturnStifled"))stifle(game,two,objects.get(7),objects.get(8));
                if(!name.equals("talentLevelThree"))resolveTop(game);
                else {
                    assertEquals(game.getStack().size(),0);
                    for(int i=9;i<15;i++)tap(game,one,objects.get(i));level(game,one,objects.get(1));resolveTop(game);
                    assertEquals(objects.get(1).getClassLevel(),3);
                    bolt(game,one,two,objects.get(2),objects.get(3));assertEquals(game.getStack().size(),2);resolveTop(game);resolveTop(game);
                    SpellAbility bauble=objects.get(4).getFirstSpellAbility();bauble.setActivatingPlayer(one);assertTrue(ComputerUtil.handlePlayingSpellAbility(one,bauble,null));
                    game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();assertEquals(game.getStack().size(),2);resolveTop(game);resolveTop(game);
                }
            }
        }
        assertEquals(game.getStack().size(),0);JsonObject result=projection(game,one,two);result.addProperty("scenario",name);
        if(afterEntry!=null)result.add("after_entry",afterEntry);if(afterActivation!=null)result.add("after_activation",afterActivation);if(afterLevelTwo!=null)result.add("after_level_two",afterLevelTwo);
        if(name.equals("talentReturn")||name.equals("talentReturnStifled"))assertNotNull(targetRequest[0]);else assertNull(targetRequest[0]);
        result.add("target_request",targetRequest[0]==null?JsonNull.INSTANCE:targetRequest[0]);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
    }
    private void level(Game game,Player actor,Card source) {
        SpellAbility level=null;for(SpellAbility ability:source.getSpellAbilities())if(ability.getApi()==forge.game.ability.ApiType.ClassLevelUp && ability.isClassLevelNAbility(source.getClassLevel()))level=ability;
        assertNotNull(level);level.setActivatingPlayer(actor);assertTrue(level.canPlay());assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,level,null));
    }
    private void stifle(Game game,Player actor,Card card,Card land) {
        SpellAbility target=game.getStack().peekAbility();tap(game,actor,land);SpellAbility stifle=card.getFirstSpellAbility();stifle.setActivatingPlayer(actor);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,stifle,playing->{playing.resetTargets();playing.getTargets().add(target);}));
    }
    private JsonObject normalize(Player player) {
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>(),tokens=new ArrayList<>(),levels=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Hand))hand.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Graveyard))graveyard.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Battlefield)) {
            battlefield.add(card.getName()+"|"+card.isTapped());
            if(card.isToken())tokens.add(card.getName());
            if(card.getName().equals("Stormchaser's Talent"))levels.add(card.getName()+"|"+card.getClassLevel());
            if(card.isCreature())creatures.add(card.getName()+"|"+card.getNetPower()+"|"+card.getNetToughness()+"|"+card.getDamage());
        }
        Collections.sort(tokens);Collections.sort(levels);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);Collections.sort(creatures);
        Gson gson=new Gson();JsonObject result=new JsonObject();result.addProperty("life",player.getLife());
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));result.add("tokens",gson.toJsonTree(tokens));result.add("levels",gson.toJsonTree(levels));return result;
    }
}
