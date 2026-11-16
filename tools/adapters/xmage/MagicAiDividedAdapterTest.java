package org.mage.test.magicai;
import com.google.gson.*;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import mage.abilities.Ability;
import mage.target.Target;
import mage.target.TargetAmount;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;
/** Original Pyrokinesis target-amount selection, payment and resolution. */
@RunWith(Parameterized.class)
public class MagicAiDividedAdapterTest extends CardTestPlayerBase {
    private final Path input;private JsonObject scenario,afterCast,targetRequest;private JsonArray assigned;
    public MagicAiDividedAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiDividedAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiDividedAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public boolean priority(mage.game.Game game){trace.capture(game);boolean r=super.priority(game);trace.capture(game);return r;}
        @Override public org.mage.test.player.TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean chooseTargetAmount(mage.constants.Outcome outcome,TargetAmount target,Ability source,mage.game.Game game){
            if(!source.getSourceObject(game).getName().equals("Pyrokinesis"))return super.chooseTargetAmount(outcome,target,source,game);
            target.prepareAmount(source,game);assertEquals(target.getAmountTotal(game,source),4);assertEquals(target.getMinNumberOfTargets(),0);assertEquals(target.getMaxNumberOfTargets(),4);
            Set<UUID> options=target.possibleTargets(getId(),source,game);
            if(target.getTargets().isEmpty()&&!options.isEmpty()){
                trace.targetRequest=new JsonObject();trace.targetRequest.addProperty("actor",getId().equals(trace.playerA.getId())?"One":"Two");trace.targetRequest.addProperty("minimum",target.getMinNumberOfTargets());trace.targetRequest.addProperty("maximum",target.getMaxNumberOfTargets());trace.targetRequest.addProperty("total",target.getAmountTotal(game,source));
                List<String> names=options.stream().map(id->{Permanent p=game.getPermanent(id);return p.getName()+"|"+(p.getControllerId().equals(trace.playerA.getId())?"One":"Two");}).sorted().collect(Collectors.toList());trace.targetRequest.add("candidates",new Gson().toJsonTree(names));
            }
            JsonArray allocations=trace.cast().getAsJsonArray("assignments");int index=target.getTargets().size();if(index==allocations.size())return false;
            JsonObject a=allocations.get(index).getAsJsonObject();JsonObject wanted=trace.scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(a.get("target").getAsInt()-1).getAsJsonObject();UUID owner=wanted.get("owner").getAsString().equals("One")?trace.playerA.getId():trace.playerB.getId();
            UUID id=options.stream().filter(i->{Permanent p=game.getPermanent(i);return !target.contains(i)&&p.getName().equals(wanted.get("card").getAsString())&&p.getControllerId().equals(owner);}).findFirst().orElseThrow(()->new AssertionError("Original target not available"));
            target.addTarget(id,a.get("amount").getAsInt(),source,game);return true;
        }
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range){return new TracePlayer(name,range,this);}
    private JsonObject cast(){for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonElement a=e.getAsJsonObject().get("action");if(a.isJsonObject()&&a.getAsJsonObject().has("CastDividedDamage"))return a.getAsJsonObject().getAsJsonObject("CastDividedDamage");}throw new AssertionError();}
    private void capture(mage.game.Game game){
        if(scenario==null||afterCast!=null||game.getStack().size()!=1)return;
        for(mage.game.stack.StackObject item:game.getStack())if(item.getName().equals("Pyrokinesis")){
            afterCast=projection(game);List<String> allocations=new ArrayList<>();
            for(Target target:((mage.game.stack.Spell)item).getSpellAbility().getTargets())for(UUID id:target.getTargets()){Permanent p=game.getPermanent(id);allocations.add(p.getName()+"|"+(p.getControllerId().equals(playerA.getId())?"One":"Two")+"|"+target.getTargetAmount(id));}
            Collections.sort(allocations);assigned=new Gson().toJsonTree(allocations).getAsJsonArray();return;
        }
    }
    private JsonObject projection(mage.game.Game game){Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));r.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());r.add("library_sizes",sizes);r.addProperty("stack_size",game.getStack().size());return r;}
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("pyroAllGone","e98e153ac9c86529b64d559dfa767f4dacc8b87ed3f857aca724b177582fcb75");
        hashes.put("pyroCountered","cbb43f87fcb77ff6a1f071f5d8ecdd9b320db4fa637e274f45bebd3e91ae69e5");
        hashes.put("pyroFour","e3383bcaae4cf5331c06a870a8d625bcbe4c8f9ba0cff00fbded969f5fa92293");
        hashes.put("pyroFriendly","96b1b3db3c54b9e8e006e3084f3bfc6a16568e9d238466694e6dfb735da8a181");
        hashes.put("pyroMana","62384a95add4debd69618d86a394f1755edd675f81ddb0e619dad584592f2ec9");
        hashes.put("pyroNoCandidates","fc1ab806d5c98d5eeaa186990f13f05ae7c92625831c007a3a7237e497478db6");
        hashes.put("pyroOneTarget","7d17cd29e66755c215e5153d32314865b67977823ba87d11f4ced142cfcc153d");
        hashes.put("pyroOpponentTurn","b758a7365b9cedd98cb3272630aca85b45ee2b8652c7c05970c94a754692c67c");
        hashes.put("pyroPartialGone","0cd1a8cd6864aada4c593106433478f6ea8234df326ff6ad41121d5ffa59b8e8");
        hashes.put("pyroSplit","fe8984be34125aa8426d381ee2896dda49b8a062c6a3881f261b66e14e54dea1");
        hashes.put("pyroZeroTargets","a58edf03aa9ec7b4ef11c470a0859b09f56f326a294e48984c337dad3a424fc4");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase()),o.get("owner").getAsString().equals("One")?playerA:playerB,o.get("card").getAsString());}
        org.mage.test.player.TestPlayer caster=name.equals("pyroOpponentTurn")?playerB:playerA;
        if(name.equals("pyroMana"))for(int i=0;i<6;i++)activateAbility(1,PhaseStep.PRECOMBAT_MAIN,caster,"{T}: Add {R}");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,"Pyrokinesis");
        if(!name.equals("pyroMana")){setChoice(caster,"Cast with alternative cost:");setChoice(caster,"Lightning Bolt");}else setChoice(caster,"Cast with no alternative cost:");
        if(name.equals("pyroPartialGone")||name.equals("pyroAllGone"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Lightning Bolt","Grizzly Bears");
        if(name.equals("pyroCountered")){castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Force of Negation","Pyrokinesis");setChoice(playerB,"Cast with alternative cost:");setChoice(playerB,"Hydroblast");}
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull(afterCast);assertNotNull(assigned);JsonObject result=projection(currentGame);result.addProperty("scenario",name);result.add("after_cast",afterCast);result.add("allocations",assigned);result.add("target_request",targetRequest==null?JsonNull.INSTANCE:targetRequest);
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
