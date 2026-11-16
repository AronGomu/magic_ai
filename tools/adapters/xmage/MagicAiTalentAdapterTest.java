package org.mage.test.magicai;
import com.google.gson.*;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;

/** Exact-input Class, graveyard targeting and Otter token bridge. */
@RunWith(Parameterized.class)
public class MagicAiTalentAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject afterActivation, afterEntry, afterLevelTwo, targetRequest;
    public MagicAiTalentAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiTalentAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiTalentAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public boolean chooseTarget(mage.constants.Outcome outcome,mage.target.Target target,mage.abilities.Ability source,mage.game.Game game) {
            if(source.getSourceObject(game).getName().equals("Stormchaser's Talent") && target instanceof mage.target.common.TargetCardInYourGraveyard) {
                assertEquals(trace.playerA.getId(),getId());assertNull(trace.targetRequest);
                List<String> candidates=target.possibleTargets(getId(),source,game).stream().map(id->game.getCard(id).getName()).sorted().collect(Collectors.toList());
                boolean chosen=super.chooseTarget(outcome,target,source,game);assertTrue(chosen);assertEquals(1,target.getTargets().size());
                trace.targetRequest=new JsonObject();trace.targetRequest.addProperty("actor","One");trace.targetRequest.add("candidates",new Gson().toJsonTree(candidates));trace.targetRequest.addProperty("selected",game.getCard(target.getFirstTarget()).getName());return chosen;
            }
            return super.chooseTarget(outcome,target,source,game);
        }
    }

    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {
        return new TracePlayer(name,range,this);
    }
    private JsonObject projection(mage.game.Game game) {
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    private void capture(mage.game.Game game) {
        List<Permanent> classes=game.getBattlefield().getAllActivePermanents(playerA.getId()).stream().filter(p->p.getName().equals("Stormchaser's Talent")).collect(Collectors.toList());
        if(classes.isEmpty())return;
        int level=classes.get(0).getClassLevel();boolean entry=input.getFileName().toString().startsWith("talentEntry");
        if(entry && afterEntry==null && game.getStack().size()==1)afterEntry=projection(game);
        if(!entry && afterActivation==null && level==1 && game.getStack().size()==1)afterActivation=projection(game);
        if(!entry && afterLevelTwo==null && level==2 && (targetRequest!=null || game.getStack().isEmpty()))afterLevelTwo=projection(game);
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("talentEntry","b4697cac33acf87485b102dc3c94345efe9f437625165b8d11d74944634a2919");
        hashes.put("talentEntryStifled","44ec1afa2252d14204605939511628e16e15726391277628c8f383ffa697851b");
        hashes.put("talentLevelStifled","e5224817640deb45f07311921016cbb10a5edb0b735e5b3c695129e50c48cc37");
        hashes.put("talentLevelThree","c199167941d5e82254fd06cb4a426894301ed060410899ff7f6ea5d12c5f0f53");
        hashes.put("talentReturn","acfe5da1cdc6f56fc12507486871af38773b21ddca6fae6350bfd955d6d81fcc");
        hashes.put("talentReturnStifled","90b4415308e4e6bfaa01ce6c62a17a9c02218c29a3b79ee53f054567e6f0c377");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),object.get("owner").getAsString().equals("One")?playerA:playerB,object.get("card").getAsString());
        }
        if(name.startsWith("talentEntry")) {
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Stormchaser's Talent");
            if(name.equals("talentEntryStifled")) {
                waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerB,true);
                castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability (When {this} enters");
            }
        } else {
            for(int i=0;i<4;i++)activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {U}");
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{3}{U}: Level 2");
            if(name.equals("talentReturn") || name.equals("talentReturnStifled"))addTarget(playerA,name.equals("talentReturn")?"Ponder":"Lightning Bolt");
            if(name.equals("talentLevelStifled"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability ({3}{U}: Level 2");
            if(name.equals("talentReturnStifled")) {
                waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerB,true);
                castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability (When this Class becomes level 2");
            }
            if(name.equals("talentLevelThree")) {
                waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerA);
                for(int i=0;i<6;i++)activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {U}");
                activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{5}{U}: Level 3");
                waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerA);
                castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",playerB);
                waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerA);
                castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Mishra's Bauble");
            }
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);
        if(name.startsWith("talentEntry")) {assertNotNull(afterEntry);result.add("after_entry",afterEntry);}
        else {assertNotNull(afterActivation);result.add("after_activation",afterActivation);if(!name.equals("talentLevelStifled")) {assertNotNull(afterLevelTwo);result.add("after_level_two",afterLevelTwo);}}
        if(name.equals("talentReturn")||name.equals("talentReturnStifled"))assertNotNull(targetRequest);else assertNull(targetRequest);
        result.add("target_request",targetRequest==null?JsonNull.INSTANCE:targetRequest);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player) {return normalize(player,currentGame);}
    private JsonObject normalize(Player player,mage.game.Game game) {
        JsonObject result=new JsonObject();
        result.addProperty("life",player.getLife());
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>(),tokens=new ArrayList<>(),levels=new ArrayList<>();
        for(Card card:player.getHand().getCards(game))hand.add(card.getName());
        for(Card card:player.getGraveyard().getCards(game))graveyard.add(card.getName());
        for(Permanent permanent:game.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName()+"|"+permanent.isTapped());
            if(permanent.isToken())tokens.add(permanent.getName());
            if(permanent.getName().equals("Stormchaser's Talent"))levels.add(permanent.getName()+"|"+permanent.getClassLevel());
            if(permanent.isCreature(game))creatures.add(permanent.getName()+"|"+permanent.getPower().getValue()+"|"+permanent.getToughness().getValue()+"|"+permanent.getDamage());
        }
        Collections.sort(tokens);Collections.sort(levels);Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        result.add("tokens",gson.toJsonTree(tokens));result.add("levels",gson.toJsonTree(levels));
        return result;
    }
}
