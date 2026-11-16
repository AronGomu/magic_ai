package org.mage.test.magicai;
import com.google.gson.*;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.*;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.players.Player;
import mage.target.Target;
import mage.target.TargetCard;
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

/** Script choices only. Native target legality, payment, search/exile and shuffle remain unchanged.
 * UUIDs are mapped once from the frozen setup so the response targets the same original card.
 * Callback diagnostics are retained separately from the common cast/resolution projection.
 */
@RunWith(Parameterized.class)
public class MagicAiSurgicalAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private String name;
    private JsonObject scenario, finished;
    private TestPlayer one,two;
    private final Map<Integer,UUID> objects=new HashMap<>();
    private final Set<Integer> selected=new HashSet<>();
    private final Set<UUID> seen=new HashSet<>();
    private Set<UUID> previous=new HashSet<>();
    private final JsonArray casts=new JsonArray(), resolutions=new JsonArray(), targets=new JsonArray(), searches=new JsonArray();
    private final int[] shuffles={0,0};
    private int expectedCasts;
    public MagicAiSurgicalAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private String seat(UUID id){return id.equals(one.getId())?"One":"Two";}
    private String label(Card c){return c.getName()+"|"+seat(c.getOwnerId());}
    private void mapObjects(Game game){
        if(!objects.isEmpty())return;
        Set<UUID> assigned=new HashSet<>();int index=0;
        for(JsonElement raw:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=raw.getAsJsonObject();Player owner=game.getPlayer(o.get("owner").getAsString().equals("One")?one.getId():two.getId());
            Collection<? extends Card> cards;
            switch(o.get("zone").getAsString()){
                case "Hand":cards=owner.getHand().getCards(game);break;
                case "Graveyard":cards=owner.getGraveyard().getCards(game);break;
                case "Library":cards=owner.getLibrary().getCards(game);break;
                case "Battlefield":cards=game.getBattlefield().getAllActivePermanents(owner.getId());break;
                default:throw new AssertionError("Unmapped setup zone");
            }
            Card card=cards.stream().filter(c->c.getName().equals(o.get("card").getAsString())&&!assigned.contains(c.getId())).findFirst().orElseThrow(()->new AssertionError("Missing setup card"));
            objects.put(++index,card.getId());assigned.add(card.getId());
        }
    }
    private int targetIndex(){return name.equals("surgicalTax")?8:2;}
    private static class TracePlayer extends TestPlayer {
        private final MagicAiSurgicalAdapterTest trace;
        TracePlayer(String name,RangeOfInfluence range,MagicAiSurgicalAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(Game game){trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;}
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            if(source.getSourceObject(game).getName().equals("Surgical Extraction")){
                UUID chosen=trace.objects.get(trace.targetIndex());
                List<String> candidates=target.possibleTargets(getId(),source,game).stream().map(game::getCard).map(trace::label).sorted().collect(Collectors.toList());
                assertTrue(target.canTarget(getId(),chosen,source,game));target.addTarget(chosen,source,game);
                assertEquals(Collections.singletonList(chosen),target.getTargets());
                JsonObject request=new JsonObject();request.addProperty("actor",trace.seat(getId()));request.addProperty("spell","Surgical Extraction");
                request.add("candidates",new Gson().toJsonTree(candidates));request.addProperty("selected",trace.label(game.getCard(chosen)));trace.targets.add(request);return true;
            }
            return super.chooseTarget(outcome,target,source,game);
        }
        @Override public boolean choose(Outcome outcome,Cards cards,TargetCard target,Ability source,Game game){
            if(source.getSourceObject(game).getName().equals("Surgical Extraction")){
                List<String> visible=new ArrayList<>(),candidates=new ArrayList<>(),chosen=new ArrayList<>();
                for(UUID id:cards){Card c=game.getCard(id);visible.add(trace.label(c));if(target.canTarget(getId(),id,source,game))candidates.add(trace.label(c));}
                for(int index:trace.selected){UUID id=trace.objects.get(index);if(cards.contains(id)){
                    assertTrue(target.canTarget(getId(),id,source,game));target.addTarget(id,source,game);assertTrue(target.getTargets().contains(id));chosen.add(trace.label(game.getCard(id)));
                }}
                Collections.sort(visible);Collections.sort(candidates);Collections.sort(chosen);
                JsonObject request=new JsonObject();request.addProperty("actor",trace.seat(getId()));request.addProperty("zone",target.getZone().toString());
                request.addProperty("minimum",target.getMinNumberOfTargets());request.addProperty("maximum",target.getMaxNumberOfTargets());
                request.add("visible",new Gson().toJsonTree(visible));request.add("candidates",new Gson().toJsonTree(candidates));request.add("selected",new Gson().toJsonTree(chosen));
                trace.searches.add(request);return true;
            }
            return super.choose(outcome,cards,target,source,game);
        }
        @Override public void shuffleLibrary(Ability source,Game game){
            super.shuffleLibrary(source,game);
            if(source!=null&&source.getSourceObject(game).getName().equals("Surgical Extraction"))trace.shuffles[trace.seat(getId()).equals("One")?0:1]++;
        }
    }
    @Override protected TestPlayer createNewPlayer(String name,RangeOfInfluence range){return new TracePlayer(name,range,this);}
    private JsonObject projection(mage.game.Game game){
        Player a=game.getPlayer(one.getId()),b=game.getPlayer(two.getId());JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(a,game));players.add(normalize(b,game));r.add("players",players);r.add("library_sizes",new Gson().toJsonTree(new int[]{a.getLibrary().size(),b.getLibrary().size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>(),named=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents()){
            String seats=(p.getOwnerId().equals(one.getId())?"One":"Two")+"|"+(p.getControllerId().equals(one.getId())?"One":"Two");owners.add(p.getName()+"|"+seats);
            if(p.getName().equals("Disruptor Flute")){Object selected=game.getState().getValue(p.getId().toString()+mage.abilities.effects.common.ChooseACardNameEffect.INFO_KEY);assertNotNull(selected);named.add(p.getName()+"|"+selected+"|"+seats);}
        }Collections.sort(owners);Collections.sort(named);r.add("permanent_owners",new Gson().toJsonTree(owners));r.add("named_permanents",new Gson().toJsonTree(named));
        JsonArray mana=new JsonArray();for(Player p:Arrays.asList(a,b)){mage.players.ManaPool pool=p.getManaPool();mana.add(new Gson().toJsonTree(new int[]{pool.getWhite(),pool.getBlue(),pool.getBlack(),pool.getRed(),pool.getGreen(),pool.getColorless()}));}r.add("mana",mana);return r;
    }

    private void capture(Game game){
        if(name==null||finished!=null||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;
        mapObjects(game);
        Set<UUID> now=new HashSet<>();for(mage.game.stack.StackObject spell:game.getStack())now.add(spell.getId());
        if(!now.containsAll(previous))resolutions.add(projection(game));
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell){
            mage.game.stack.StackObject spell=game.getStack().peek();if(seen.add(spell.getId()))casts.add(projection(game));
        }
        previous=now;
        if(casts.size()==expectedCasts&&now.isEmpty())finished=projection(game);
    }
    @Test public void runScenario()throws Exception{
        scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("surgicalAllBlack","2ee64181e8253296aa40a1bae64a3d1d107ac8499fe34894c88f124a467c4212");
        hashes.put("surgicalLastLife","a379ed2856517c0056b981e8363f24fe2440abec8499abb1094c02a6f35a0b93");
        hashes.put("surgicalNonbasic","4a9cc954a37f9b8055d48956e6e98012462b546134b834ff6b440064fa6967e0");
        hashes.put("surgicalPartial","9c980f6d98c0ab792a1e928c32e163e7b589171ddac97e8fce4b57fa027f23ac");
        hashes.put("surgicalSelf","2e6a951d3f40fa1aee12b641e241797959f1708fc148bbefa7b2b0f4235dd8fb");
        hashes.put("surgicalSingleZero","80b5f2c123b9e0e02bfe5b2a0c6000e7937bdfb5590432655e1f611d3476a1a0");
        hashes.put("surgicalTargetGone","f57a5ae385e29ea4e4edf94d34631dcde1718e36166ff819273ad7be7d3ddca3");
        hashes.put("surgicalTax","4994e029ba3d045bc9229d1cdd7264060ae08a53972ed00c9679a6c28f70c761");
        hashes.put("surgicalZero","e31e860699cb0b4ff9c91a98fdba55809c7f69fd88982da9198ba0d6b8d82032");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        setLife(one,scenario.getAsJsonObject("setup").getAsJsonArray("life").get(0).getAsInt());
        setLife(two,scenario.getAsJsonObject("setup").getAsJsonArray("life").get(1).getAsInt());
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());
        }
        PhaseStep phase=PhaseStep.PRECOMBAT_MAIN;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();TestPlayer actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");if(!raw.isJsonObject())continue;
            JsonObject a=raw.getAsJsonObject();
            if(a.has("TapLand")){activateAbility(1,phase,actor,a.getAsJsonObject("TapLand").get("mana").getAsString().equals("Blue")?"{T}: Add {U}":"{T}: Add {B}");}
            else if(a.has("CastSpell")){castSpell(1,phase,actor,"Disruptor Flute");expectedCasts++;}
            else if(a.has("Cast")||a.has("CastPaid")){castSpell(1,phase,actor,"Surgical Extraction");setChoice(actor,a.has("CastPaid")?"Yes":"No");expectedCasts++;}
            else if(a.has("Resolve")){
                JsonObject choice=a.getAsJsonObject("Resolve").getAsJsonObject("choice");
                if(choice.has("NameCard")){setChoice(actor,choice.getAsJsonObject("NameCard").get("name").getAsString());waitStackResolved(1,phase);}
                else for(JsonElement id:choice.getAsJsonObject("ExileNamed").getAsJsonArray("cards"))selected.add(id.getAsInt());
            }else throw new AssertionError("Unsupported decision");
        }
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        if(name.equals("surgicalLastLife")){capture(currentGame);finished=projection(currentGame);}else assertNotNull("Final priority checkpoint missing",finished);
        assertEquals("All cast checkpoints observed",expectedCasts,casts.size());
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);
        Player a=currentGame.getPlayer(one.getId()),b=currentGame.getPlayer(two.getId());result.addProperty("outcome",a.hasWon()?"Winner:One":b.hasWon()?"Winner:Two":currentGame.hasEnded()?"Draw":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("search_calls",searches);diagnostics.add("shuffles",new Gson().toJsonTree(shuffles));
        JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope).getBytes(StandardCharsets.UTF_8));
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
