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

/** Observe the real public reveal and filtered mandatory choice without altering native effects. */
@RunWith(Parameterized.class)
public class MagicAiThoughtseizeAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private JsonObject after,reveal,choice;
    public MagicAiThoughtseizeAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private List<String> names(Collection<UUID> cards,mage.game.Game game){List<String> result=new ArrayList<>();for(UUID id:cards)result.add(game.getCard(id).getName());Collections.sort(result);return result;}
    private static class TracePlayer extends TestPlayer {
        private final MagicAiThoughtseizeAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiThoughtseizeAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game){trace.capture(game);return super.priority(game);}
        @Override public void revealCards(String title,mage.cards.Cards cards,mage.game.Game game){
            assertNull(trace.reveal);JsonObject r=new JsonObject();r.addProperty("player",getId().equals(trace.playerA.getId())?"One":"Two");r.add("cards",new Gson().toJsonTree(trace.names(cards,game)));trace.reveal=r;super.revealCards(title,cards,game);
        }
        @Override public boolean choose(mage.constants.Outcome outcome,mage.cards.Cards cards,mage.target.TargetCard target,mage.abilities.Ability source,mage.game.Game game){
            if(!game.getCard(source.getSourceId()).getName().equals("Thoughtseize"))return super.choose(outcome,cards,target,source,game);
            assertNull(trace.choice);List<UUID> valid=new ArrayList<>();for(UUID id:cards)if(target.canTarget(getId(),id,source,cards,game))valid.add(id);
            JsonObject r=new JsonObject();r.addProperty("actor",getId().equals(trace.playerA.getId())?"One":"Two");r.addProperty("player",game.getCard(cards.iterator().next()).getOwnerId().equals(trace.playerA.getId())?"One":"Two");r.addProperty("minimum",target.getMinNumberOfTargets());r.addProperty("maximum",target.getMaxNumberOfTargets());r.addProperty("life_before",getLife());r.add("candidates",new Gson().toJsonTree(trace.names(valid,game)));
            boolean result=super.choose(outcome,cards,target,source,game);assertEquals(1,target.getTargets().size());r.addProperty("selected",game.getCard(target.getFirstTarget()).getName());trace.choice=r;return result;
        }
    }
    @Override protected TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range){return new TracePlayer(name,range,this);}
    private JsonObject projection(mage.game.Game game){
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));result.add("players",players);
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(p.getName()+"|"+(p.getOwnerId().equals(playerA.getId())?"One":"Two")+"|"+(p.getControllerId().equals(playerA.getId())?"One":"Two"));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));return result;
    }

    private void capture(mage.game.Game game){
        if(name==null||after!=null||game.getStack().size()!=1)return;
        if(game.getStack().peek().getName().equals("Thoughtseize"))after=projection(game);
    }
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("seizeArtifact","61ba99e74af5c984fa4e640d4c9391442cd640180a215c00e19177a6e0948fe3");
        hashes.put("seizeChoosePonder","d520a2ded55b922f503f0fc3ed36366d0365825e23d4d6b281eb9551887ee578");
        hashes.put("seizeCountered","bfe7e575cfda6570122283f56a32f9285ac378817d196ec4d9f2e3a45b1ebf7a");
        hashes.put("seizeCreature","afa300b8e2468e0e9084dfc63c1d9ceab7c11e710150dcc87e1ac1291455fe8e");
        hashes.put("seizeEmpty","14067f6a3ae6a5e79f26989024b8d71eda259192f63f883e61e20422bb813589");
        hashes.put("seizeLands","99779bbde0275b7540f111557755857be63ca9db73762e98999b99d9bad7f271");
        hashes.put("seizeOpponent","f59b75e553330ff33488590a6257c36258c90b0fc5e51783a4b11e285873ea00");
        hashes.put("seizeSelf","08dc70f0e1fa5955d63cafab906f1ccf9d762d2419e05cf85056a5682f5bcdb6");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?playerA:playerB,o.get("card").getAsString());}
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Thoughtseize",name.equals("seizeSelf")?playerA:playerB);
        String selected=null;for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonElement raw=e.getAsJsonObject().get("action");if(raw.isJsonObject()&&raw.getAsJsonObject().has("Resolve")){JsonElement id=raw.getAsJsonObject().getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("Discard").get("card");if(!id.isJsonNull())selected=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(id.getAsInt()-1).getAsJsonObject().get("card").getAsString();}}
        if(selected!=null)setChoice(playerA,selected);
        if(name.equals("seizeCountered"))castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Counterspell","Thoughtseize");
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();assertNotNull(after);assertEquals(selected!=null,choice!=null);assertEquals(!name.equals("seizeEmpty")&&!name.equals("seizeCountered"),reveal!=null);
        JsonObject result=projection(currentGame);result.add("after_cast",after);result.add("reveal_request",reveal);result.add("discard_request",choice);result.addProperty("scenario",name);Player one=currentGame.getPlayer(playerA.getId()),two=currentGame.getPlayer(playerB.getId());result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":currentGame.hasEnded()?"Draw":"Active");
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
