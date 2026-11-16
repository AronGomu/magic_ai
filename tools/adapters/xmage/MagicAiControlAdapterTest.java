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
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;

/** Original Drake/Orb implementation with scripted optional targets and response timing.
 * Empty target candidate sets have no cross-engine prompt equivalence claim. */
@RunWith(Parameterized.class)
public class MagicAiControlAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject afterEntry,targetRequest;
    public MagicAiControlAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private static class TracePlayer extends TestPlayer {
        private final MagicAiControlAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiControlAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}
        @Override public boolean chooseTarget(mage.constants.Outcome outcome,mage.target.Target target,mage.abilities.Ability source,mage.game.Game game){
            if(source.getSourceObject(game).getName().equals("Gilded Drake")&&target instanceof mage.target.common.TargetOpponentsCreaturePermanent){
                assertEquals(getId(),trace.playerA.getId());assertEquals(0,target.getMinNumberOfTargets());assertEquals(1,target.getMaxNumberOfTargets());
                Set<UUID> options=target.possibleTargets(getId(),source,game);List<String> candidates=options.stream().map(id->game.getPermanent(id).getName()).sorted().collect(Collectors.toList());
                boolean choose=!trace.name.equals("drakeNoTarget")&&!trace.name.equals("drakeNoCandidates");
                if(choose){UUID selected=options.stream().filter(id->game.getPermanent(id).getName().equals("Grizzly Bears")).findFirst().orElseThrow(()->new AssertionError("No legal bear"));target.addTarget(selected,source,game);}
                if(!candidates.isEmpty()){
                    trace.targetRequest=new JsonObject();trace.targetRequest.addProperty("actor","One");trace.targetRequest.addProperty("minimum",target.getMinNumberOfTargets());trace.targetRequest.add("candidates",new Gson().toJsonTree(candidates));
                    trace.targetRequest.add("selected",target.getTargets().isEmpty()?JsonNull.INSTANCE:new JsonPrimitive(game.getPermanent(target.getFirstTarget()).getName()));
                }
                return true;
            }
            return super.chooseTarget(outcome,target,source,game);
        }
    }
    @Override protected TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range){return new TracePlayer(name,range,this);}
    private JsonObject projection(mage.game.Game game){
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));result.add("players",players);
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+(p.getOwnerId().equals(playerA.getId())?"One":"Two")+"|"+(p.getControllerId().equals(playerA.getId())?"One":"Two"));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));return result;
    }
    private void capture(mage.game.Game game){
        if(afterEntry!=null||name==null)return;
        String card=name.equals("orbDoesNotStopTalent")?"Stormchaser's Talent":"Gilded Drake";
        boolean exists=false;for(Permanent p:game.getBattlefield().getAllActivePermanents())if(p.getName().equals(card))exists=true;
        if(!exists)return;
        boolean suppressed=name.startsWith("orb")&&!name.equals("orbRemovedBeforeEntry")&&!name.equals("orbDoesNotStopTalent");
        if(suppressed&&game.getStack().isEmpty())afterEntry=projection(game);
        if(!suppressed&&game.getStack().size()==1&&!(game.getStack().iterator().next() instanceof mage.game.stack.Spell))afterEntry=projection(game);
    }
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("drakeExchange","8ba06d253d71c1515e1eecb6bde8fa46f378957ff28f9ed163d9859c2202f785");
        hashes.put("drakeNoCandidates","eea6a5338705519e1fd6d41a05e384ae1bd269ec3927a49f07a254bd739a65f7");
        hashes.put("drakeNoTarget","44e0aa5ebde99a925a0e611a63576a432d1804a0885ce54356b56479a9e09c5d");
        hashes.put("drakeSourceDies","e108b4ca02e992217f053a4be2a437f83fcdf781f179bfd58f0ede9ec77311ae");
        hashes.put("drakeStifled","04e83b390e057676ed35bac6a2d5e57af34880d3139559cc6c3ff29d856c8dad");
        hashes.put("drakeTargetDies","775d5dc697eb11f0e9e356393c8176c71a3ec77026f24e91bea8d866fe0a087c");
        hashes.put("orbDoesNotStopTalent","d496e78788e1adc8878c3c98fbbbe2ea2ab084d41eb389d3217f576e1beab51e");
        hashes.put("orbRemovedAfterEntry","fb0104346fcd071bec9714f4b74a1942703953665f836ef6af1d6cbe2f70f5a4");
        hashes.put("orbRemovedBeforeEntry","25cb98abb2798d49a69c930f410c5e71f4c599fc2f28d3a77c2263d46a43bb9f");
        hashes.put("orbSuppressesOpponent","69ad06a19389ce6aba2d580dc3bddf83fcb96602efbda4a7b9f608ccfa2106ba");
        hashes.put("orbSuppressesOwn","357359d118f1f06ce1d821940f93e3ad1e95683804b952e2785eb1e1b22e2057");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?playerA:playerB,o.get("card").getAsString());}
        for(int i=0;i<(name.equals("orbDoesNotStopTalent")?1:2);i++)activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {U}");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,name.equals("orbDoesNotStopTalent")?"Stormchaser's Talent":"Gilded Drake");
        if(name.equals("drakeTargetDies")||name.equals("drakeSourceDies"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Lightning Bolt",name.equals("drakeSourceDies")?"Gilded Drake":"Grizzly Bears","When");
        if(name.equals("drakeStifled")){waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerB,true);castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability (When {this} enters");}
        if(name.equals("orbRemovedBeforeEntry")){setModeChoice(playerA,"2");castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Abrade","Torpor Orb","Gilded Drake");}
        if(name.equals("orbRemovedAfterEntry")){setModeChoice(playerA,"2");castSpell(1,PhaseStep.BEGIN_COMBAT,playerA,"Abrade","Torpor Orb");}
        setStrictChooseMode(true);setStopAt(1,name.equals("orbRemovedAfterEntry")?PhaseStep.DECLARE_ATTACKERS:PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull("Entry checkpoint missing",afterEntry);JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_entry",afterEntry);result.add("nonempty_target_request",targetRequest==null?JsonNull.INSTANCE:targetRequest);
        Player one=currentGame.getPlayer(playerA.getId()),two=currentGame.getPlayer(playerB.getId());result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":currentGame.hasEnded()?"Draw":"Active");
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player) {return normalize(player,currentGame);}
    private JsonObject normalize(Player player,mage.game.Game game) {
        JsonObject result=new JsonObject();
        result.addProperty("life",player.getLife());
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getHand().getCards(game))hand.add(card.getName());
        for(Card card:player.getGraveyard().getCards(game))graveyard.add(card.getName());
        for(Permanent permanent:game.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName()+"|"+permanent.isTapped());
            if(permanent.isCreature(game))creatures.add(permanent.getName()+"|"+permanent.getPower().getValue()+"|"+permanent.getToughness().getValue()+"|"+permanent.getDamage());
        }
        List<String> exile=new ArrayList<>();
        for(Card card:game.getExile().getCardsOwned(game,player.getId()))exile.add(card.getName());
        Collections.sort(exile);result.add("exile",new Gson().toJsonTree(exile));
        Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        return result;
    }
}
