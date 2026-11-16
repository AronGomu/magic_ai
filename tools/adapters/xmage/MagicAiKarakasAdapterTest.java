package org.mage.test.magicai;
import com.google.gson.*;
import mage.cards.Card;
import mage.constants.*;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.players.Player;
import mage.abilities.Ability;
import mage.target.Target;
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

/** Pinned original Karakas/legend-rule execution; all choices captured from native callbacks. */
@RunWith(Parameterized.class)
public class MagicAiKarakasAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;
    private JsonObject afterActivation,finalState;
    private JsonArray activationRequests=new JsonArray(),legendRequests=new JsonArray();
    public MagicAiKarakasAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private String actor(UUID id){return id.equals(playerA.getId())?"One":"Two";}
    private String label(Permanent p){return p.getName()+"|"+actor(p.getOwnerId())+"|"+actor(p.getControllerId());}
    private JsonObject projection(Game game){
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));result.add("players",players);
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(label(p));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));
        JsonArray mana=new JsonArray();for(Player p:Arrays.asList(one,two)){mage.players.ManaPool pool=p.getManaPool();mana.add(new Gson().toJsonTree(new int[]{pool.getWhite(),pool.getBlue(),pool.getBlack(),pool.getRed(),pool.getGreen(),pool.getColorless()}));}result.add("mana",mana);return result;
    }
    private void capture(Game game){
        if(name!=null&&afterActivation==null&&game.getStack().size()==1){
            mage.game.stack.StackObject top=game.getStack().iterator().next();
            if(!(top instanceof mage.game.stack.Spell)&&game.getObject(top.getSourceId())!=null&&game.getObject(top.getSourceId()).getName().equals("Karakas"))afterActivation=projection(game);
        }
    }
    private static class TracePlayer extends TestPlayer {
        private final MagicAiKarakasAdapterTest trace;
        TracePlayer(String name,RangeOfInfluence range,MagicAiKarakasAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}
        @Override public boolean choose(Outcome outcome,Target target,Ability source,Game game,Map<String,java.io.Serializable> options){
            if(target.getTargetName().contains("Legendary Rule")){
                List<Permanent> choices=target.possibleTargets(getId(),source,game).stream().map(game::getPermanent).sorted(Comparator.comparingInt(Permanent::getCreateOrder)).collect(Collectors.toList());assertEquals(2,choices.size());
                int selected=trace.name.equals("karakasLegendNew")?1:0;Permanent keep=choices.get(selected);
                JsonObject request=new JsonObject();request.addProperty("actor",trace.actor(getId()));request.addProperty("name",keep.getName());JsonArray labels=new JsonArray();
                for(int i=0;i<choices.size();i++){Permanent p=choices.get(i);labels.add(trace.label(p)+"|"+p.isTapped()+"|"+(i==0?"older":"newer"));}
                request.add("candidates",labels);request.add("selected",labels.get(selected));request.add("before",trace.projection(game));trace.legendRequests.add(request);
                target.addTarget(keep.getId(),source,game);return true;
            }
            return super.choose(outcome,target,source,game,options);
        }
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            if(source!=null&&source.getSourceObject(game)!=null&&Arrays.asList("Karakas","Wasteland").contains(source.getSourceObject(game).getName())){
                String sourceName=source.getSourceObject(game).getName();List<UUID> ids=new ArrayList<>(target.possibleTargets(getId(),source,game));
                List<String> choices=ids.stream().map(id->trace.label(game.getPermanent(id))).sorted().collect(Collectors.toList());
                String wanted=sourceName.equals("Karakas")?"Isamaru, Hound of Konda":"Karakas";
                UUID selected=ids.stream().filter(id->game.getPermanent(id).getName().equals(wanted)).findFirst().orElseThrow(()->new AssertionError("target missing"));
                JsonObject request=new JsonObject();request.addProperty("actor",trace.actor(getId()));request.addProperty("source",sourceName);request.add("candidates",new Gson().toJsonTree(choices));request.addProperty("selected",trace.label(game.getPermanent(selected)));trace.activationRequests.add(request);
                target.addTarget(selected,source,game);return true;
            }
            return super.chooseTarget(outcome,target,source,game);
        }
    }
    @Override protected TestPlayer createNewPlayer(String name,RangeOfInfluence range){return new TracePlayer(name,range,this);}
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("karakasBothControllers","1cab2cc7d834afd3817b81175a6688d2e9b1c38b915c4cfc86912047e31ca1be");
        hashes.put("karakasBounceEnemy","1c788880d9e716cd849e6b46a523068a285d708ed9cfd5881fa4a553b235a3d1");
        hashes.put("karakasBounceOwn","ee77f92dab5bee3eb452074395aa84194a43f60ecfa14c44589477233b066d38");
        hashes.put("karakasLegendNew","8dc7ec586f33a1f26a5c8faedaa6d30fc96c9fab9e0a0dc0e02345235cdb3dd4");
        hashes.put("karakasLegendOld","708d9cf686e52baf361ca04242c3de2fb9ac85193d6938a28e374a9cc3223ff0");
        hashes.put("karakasMana","1b501e5c6280da94550055de04f99092d7a3c49488ad4424442bc7dc3cc634b6");
        hashes.put("karakasSourceGone","2d3ba7fff428cae339826df01a9160483b88e04699913c75a7e4fd85642cbf98");
        hashes.put("karakasStifled","55c2eee6569beca53a2329661d43268e231e5a5087168aa0c6e054eb1ba4e344");
        hashes.put("karakasTargetGone","194c7a762991c3947782aeeb061bcb786b609a9230bed8b5a26cd06d0a9b8af9");
        hashes.put("legendCreatures","3a158fa822f8605971fef028557a1ecf813fae667227f4b4149095a93965c5b3");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?playerA:playerB,o.get("card").getAsString());}
        if(name.equals("karakasMana")){playLand(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Karakas");activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {W}");}
        else if(name.startsWith("karakasLegend")){
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {W}");playLand(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Karakas");
            if(name.equals("karakasLegendNew"))activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {W}");
        }else if(name.equals("karakasBothControllers")){
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {W}");activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerB,"{T}: Add {W}");
        }else if(name.equals("legendCreatures")){
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {W}");castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Isamaru, Hound of Konda");waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerA);
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Add {W}");castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Isamaru, Hound of Konda");
        }else{
            // Choice supplied by the actual target callback above.
            activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"{T}: Return target legendary creature");
            if(name.equals("karakasSourceGone"))activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerB,"{T}, Sacrifice");
            if(name.equals("karakasTargetGone"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Swords to Plowshares","Isamaru, Hound of Konda","{T}: Return target legendary creature");
            if(name.equals("karakasStifled"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability ({T}: Return target legendary creature");
        }
        waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,playerA);
        // Native playerB mana action must occur before this capture in that one case.
        TestPlayer capturePlayer=name.equals("karakasBothControllers")?playerB:playerA;
        runCode("capture final before mana empties",1,PhaseStep.PRECOMBAT_MAIN,capturePlayer,(info,player,game)->{finalState=projection(game);});
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();assertNotNull(finalState);
        JsonObject result=finalState;result.addProperty("scenario",name);result.add("after_activation",afterActivation==null?JsonNull.INSTANCE:afterActivation);result.add("activation_requests",activationRequests);result.add("legend_requests",legendRequests);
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
