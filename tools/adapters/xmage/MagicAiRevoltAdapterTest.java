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

/** Project-owned scripted actions; all targets, mana, destruction and revolt use native rules. */
@RunWith(Parameterized.class)
public class MagicAiRevoltAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private TestPlayer one,two;private JsonObject finished;
    private JsonArray casts=new JsonArray(),resolutions=new JsonArray(),targets=new JsonArray();
    private Set<UUID> seen=new HashSet<>(),previous=new HashSet<>();
    public MagicAiRevoltAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private String label(Permanent p){return p.getName()+"|"+(p.getOwnerId().equals(one.getId())?"One":"Two")+"|"+(p.getControllerId().equals(one.getId())?"One":"Two");}
    private static class TracePlayer extends TestPlayer {
        private final MagicAiRevoltAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiRevoltAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}

    }
    @Override protected TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range){return new TracePlayer(name,range,this);}
    private JsonObject projection(mage.game.Game game){
        Player a=game.getPlayer(one.getId()),b=game.getPlayer(two.getId());JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(a,game));players.add(normalize(b,game));r.add("players",players);r.add("library_sizes",new Gson().toJsonTree(new int[]{a.getLibrary().size(),b.getLibrary().size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents())owners.add(label(p));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));
        mage.watchers.common.RevoltWatcher watcher=game.getState().getWatcher(mage.watchers.common.RevoltWatcher.class);
        r.add("revolt",new Gson().toJsonTree(new boolean[]{watcher!=null&&watcher.revoltActive(one.getId()),watcher!=null&&watcher.revoltActive(two.getId())}));
        JsonArray mana=new JsonArray();for(Player p:Arrays.asList(a,b)){mage.players.ManaPool pool=p.getManaPool();mana.add(new Gson().toJsonTree(new int[]{pool.getWhite(),pool.getBlue(),pool.getBlack(),pool.getRed(),pool.getGreen(),pool.getColorless()}));}r.add("mana",mana);return r;
    }
    private void capture(mage.game.Game game){
        if(name==null||finished!=null||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject spell:game.getStack())now.add(spell.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell){mage.game.stack.StackObject spell=game.getStack().peek();if(seen.add(spell.getId())){
            mage.abilities.SpellAbility ability=((mage.game.stack.Spell)spell).getSpellAbility();mage.target.Target selected=ability.getTargets().get(0),fresh=selected.copy();fresh.clearChosen();
            List<String> candidates=fresh.possibleTargets(ability.getControllerId(),ability,game).stream().map(game::getPermanent).filter(Objects::nonNull).map(this::label).sorted().collect(Collectors.toList());
            JsonObject request=new JsonObject();request.addProperty("spell",spell.getName());request.addProperty("actor",spell.getControllerId().equals(one.getId())?"One":"Two");request.add("candidates",new Gson().toJsonTree(candidates));request.addProperty("selected",label(game.getPermanent(selected.getFirstTarget())));targets.add(request);
            casts.add(projection(game));
        }}
        previous=now;
        if(casts.size()>0&&now.isEmpty())finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("pushBears","ef54408e9472c045c1a533378811b885f4e6b80707fbb88f8bcdafbaef100e65");
        hashes.put("pushFourNoRevolt","b502ba47034eb5df14d587278eebeddc5c5b1385360b0096fde6f1338a92701c");
        hashes.put("pushFourRevolt","048aa8dee6740c519355939c4490cfd602b16481f493e04ad2a41cb55539022b");
        hashes.put("pushFourRevoltResponse","ca95961a9798f1802a52d6802f6e8ffac61f697a384dfe10c10a8f3d9d9b2296");
        hashes.put("pushOpponentDeparture","8a11060903dbec264c0eed5b79ca413fc48014039afb6b8541e887139db90151");
        hashes.put("pushOwnBears","07225231b9e43d81e7efc96fadd5a3eb84e7efea4b844ff8729c8086a61b75ce");
        hashes.put("pushSixRevolt","c4ee19ef40bdc81b7d6cd873b46c39712e3779b24b61a68fce81f179d3977fe2");
        hashes.put("pushTargetGone","ea203e131665748e7e29a9e590a8b981a9ca729348ef0915847d9f3f2e685ab8");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        String target=scenario.getAsJsonObject("setup").getAsJsonArray("objects").get(2).getAsJsonObject().get("card").getAsString();PhaseStep phase=PhaseStep.PRECOMBAT_MAIN;
        if(name.equals("pushFourRevolt")||name.equals("pushSixRevolt")){activateAbility(1,phase,one,"{T}, Sacrifice");setChoice(one,"Blue");}
        castSpell(1,phase,one,"Fatal Push",target);
        if(name.equals("pushFourRevoltResponse")||name.equals("pushOpponentDeparture")){TestPlayer actor=name.equals("pushOpponentDeparture")?two:one;activateAbility(1,phase,actor,"{T}, Sacrifice");setChoice(actor,"Blue");}
        if(name.equals("pushTargetGone"))castSpell(1,phase,two,"Lightning Bolt",target);
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();assertNotNull("Final priority checkpoint missing",finished);
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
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
