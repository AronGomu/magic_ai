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

/** Capture native choice callbacks and priority-boundary states; no native effect is replaced. */
@RunWith(Parameterized.class)
public class MagicAiFluteAdapterTest extends CardTestPlayerBase {
    private final Path input;private String name;private TestPlayer one,two;private JsonObject finished;
    private JsonArray choices=new JsonArray(),casts=new JsonArray(),entries=new JsonArray();private Set<UUID> spellsSeen=new HashSet<>(),entriesSeen=new HashSet<>();private Boolean before;
    public MagicAiFluteAdapterTest(Path input){this.input=input;}
    @Parameterized.Parameters(name="{0}") public static Collection<Object[]> cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());}
    }
    private static class TracePlayer extends TestPlayer {
        private final MagicAiFluteAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiFluteAdapterTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        TracePlayer(TracePlayer other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game){
            trace.capture(game);
            // The shared input starts with Two passing to the flash caster, and
            // keeps passing until Flute finishes. These are scripted player choices.
            if("fluteAlternativeForce".equals(trace.name)&&getId().equals(trace.two.getId())&&trace.entries.size()==0){getComputerPlayer().pass(game);return true;}
            boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public boolean choose(mage.constants.Outcome outcome,mage.choices.Choice choice,mage.game.Game game){
            boolean result=super.choose(outcome,choice,game);
            if(choice.getHintType()==mage.choices.ChoiceHintType.CARD&&choice.getMessage().equals("Choose a card name")){
                assertTrue(choice.isRequired());assertTrue(choice.getChoices().contains(choice.getChoice()));
                JsonObject request=new JsonObject();request.addProperty("actor",getId().equals(trace.one.getId())?"One":"Two");request.addProperty("selected",choice.getChoice());request.addProperty("admitted",choice.getChoices().contains(choice.getChoice()));
                boolean onBattlefield=false;for(Permanent p:game.getBattlefield().getAllActivePermanents())if(p.getName().equals("Disruptor Flute")&&!trace.entriesSeen.contains(p.getId()))onBattlefield=true;request.addProperty("source_on_battlefield",onBattlefield);trace.choices.add(request);
            }return result;
        }
    }
    @Override protected TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range){return new TracePlayer(name,range,this);}
    private JsonObject projection(mage.game.Game game){
        Player a=game.getPlayer(one.getId()),b=game.getPlayer(two.getId());JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(a,game));players.add(normalize(b,game));r.add("players",players);r.add("library_sizes",new Gson().toJsonTree(new int[]{a.getLibrary().size(),b.getLibrary().size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>(),named=new ArrayList<>();for(Permanent p:game.getBattlefield().getAllActivePermanents()){
            String seats=(p.getOwnerId().equals(one.getId())?"One":"Two")+"|"+(p.getControllerId().equals(one.getId())?"One":"Two");owners.add(p.getName()+"|"+seats);
            if(p.getName().equals("Disruptor Flute")){Object selected=game.getState().getValue(p.getId().toString()+mage.abilities.effects.common.ChooseACardNameEffect.INFO_KEY);assertNotNull(selected);named.add(p.getName()+"|"+selected+"|"+seats);}
        }Collections.sort(owners);Collections.sort(named);r.add("permanent_owners",new Gson().toJsonTree(owners));r.add("named_permanents",new Gson().toJsonTree(named));
        JsonArray mana=new JsonArray();for(Player p:Arrays.asList(a,b)){mage.players.ManaPool pool=p.getManaPool();mana.add(new Gson().toJsonTree(new int[]{pool.getWhite(),pool.getBlue(),pool.getBlack(),pool.getRed(),pool.getGreen(),pool.getColorless()}));}r.add("mana",mana);return r;
    }
    private boolean wastelandPlayable(mage.game.Game game){
        Player p=game.getPlayer(one.getId());for(mage.abilities.ActivatedAbility ability:p.getPlayable(game,true))if(!ability.isManaAbility()&&game.getObject(ability.getSourceId()).getName().equals("Wasteland"))return true;return false;
    }
    private void capture(mage.game.Game game){
        if(name==null||finished!=null||game.getTurnStepType()!=PhaseStep.PRECOMBAT_MAIN)return;
        Player a=game.getPlayer(one.getId()),b=game.getPlayer(two.getId());
        if(before==null&&name.equals("fluteStopsWasteland")&&entries.size()==0){before=wastelandPlayable(game);assertTrue(before);}
        if(!game.getStack().isEmpty()&&game.getStack().peek() instanceof mage.game.stack.Spell){mage.game.stack.StackObject spell=game.getStack().peek();if(spellsSeen.add(spell.getId()))casts.add(projection(game));}
        for(Permanent p:game.getBattlefield().getAllActivePermanents())if(p.getName().equals("Disruptor Flute")&&entriesSeen.add(p.getId()))entries.add(projection(game));
        if(entries.size()==0||!game.getStack().isEmpty())return;
        boolean done;
        if(name.equals("fluteTaxesBolt")||name.equals("fluteDoubleTax")||name.equals("fluteRemoved"))done=b.getLife()==17;
        else if(name.equals("fluteTaxesOpponent"))done=a.getLife()==15;
        else if(name.equals("fluteAlternativeForce"))done=a.getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Force of Will"));
        else if(name.equals("fluteManaPetal"))done=a.getManaPool().getBlue()==1&&a.getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Lotus Petal"));
        else if(name.equals("fluteBoltUnpayable"))done=a.getManaPool().getRed()==1;
        else done=true;
        if(done){finished=projection(game);finished.addProperty("outcome",a.hasWon()?"Winner:One":b.hasWon()?"Winner:Two":game.hasEnded()?"Draw":"Active");if(before!=null)assertFalse(wastelandPlayable(game));}
    }
    @Test public void runScenario()throws Exception{
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("fluteAlternativeForce","bee6f2cbdc12e3ee1523a99ea1ade16f80061067ad5dcc2d19e1bc698f82c072");
        hashes.put("fluteBoltUnpayable","76fd289b16760df4768292ee04a8524c3dec2cd17af44b651a9c63fc77835758");
        hashes.put("fluteDoubleTax","87ad1b1e3d1a56c8bd83a7a0aeb3c9e23e89c199cb4aaa72e3bc699f401819a4");
        hashes.put("fluteManaPetal","b9ad6c0d65825507eb4fd91d4ecfb2d47a625dbd641eac726095cf801c17d675");
        hashes.put("fluteNamesFace","774bc081dae1718c86d9ef1b8426ec51984777f9a6b7c7da5c91427225e08c87");
        hashes.put("fluteNamesUnsupported","e0dcfe5fc275c810e6aa42d61668bd00700d83cf84423b5aa0ddae9f06226ca7");
        hashes.put("fluteRemoved","ff2f29be725412615d2efad1d32ab31bd4766cf5c6d283202610d60a23358163");
        hashes.put("fluteStopsWasteland","69c7a13c4af87a98d519f7b14b81cc9ac6a9460447aafbb16a30e03da6d0529a");
        hashes.put("fluteTaxesBolt","48f15726515a1b02037c447b233f75c93b7ba25fee95e3a3caffd47d9901c742");
        hashes.put("fluteUnderOrb","5c025e2ee45a6c822b199ba658bd8a3bc7d67570dd9642d6332480f830817c97");
        hashes.put("fluteUnderThrull","b72cca7306a3d0574305d1ccc8b2b9e9a2d1d0d62453f9b145b766c5c24de297");
        hashes.put("fluteTaxesOpponent","228dd7c67d6083d0ac740500e0f6410385924b3c2d35c29cb1061fc3a331e019");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        boolean activeTwo=scenario.getAsJsonObject("setup").get("active").getAsString().equals("Two");one=activeTwo?playerB:playerA;two=activeTwo?playerA:playerB;
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();addCard(Zone.valueOf(o.get("zone").getAsString().toUpperCase(Locale.ROOT)),o.get("owner").getAsString().equals("One")?one:two,o.get("card").getAsString());}
        List<String> names=new ArrayList<>();for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonElement a=e.getAsJsonObject().get("action");if(a.isJsonObject()&&a.getAsJsonObject().has("Resolve"))names.add(a.getAsJsonObject().getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("NameCard").get("name").getAsString());}
        PhaseStep phase=PhaseStep.PRECOMBAT_MAIN;
        activateAbility(1,phase,one,"{T}: Add {C}{C}");castSpell(1,phase,one,"Disruptor Flute");setChoice(one,names.get(0));if(name.equals("fluteAlternativeForce"))waitStackResolved(1,phase,one,true);else waitStackResolved(1,phase);
        if(name.equals("fluteDoubleTax")){activateAbility(1,phase,one,"{T}: Add {C}{C}");castSpell(1,phase,one,"Disruptor Flute");setChoice(one,names.get(1));waitStackResolved(1,phase);}
        if(name.equals("fluteRemoved")){castSpell(1,phase,one,"Boomerang Basics","Disruptor Flute");waitStackResolved(1,phase);}
        if(name.equals("fluteTaxesBolt")||name.equals("fluteDoubleTax")||name.equals("fluteRemoved"))castSpell(1,phase,one,"Lightning Bolt",two);
        if(name.equals("fluteTaxesOpponent"))castSpell(1,phase,two,"Lightning Bolt",one);
        if(name.equals("fluteAlternativeForce")){castSpell(1,phase,two,"Lightning Bolt",one);castSpell(1,phase,one,"Force of Will","Lightning Bolt","Lightning Bolt");setChoice(one,"Cast with alternative cost:");setChoice(one,"Ponder");}
        if(name.equals("fluteManaPetal")){activateAbility(1,phase,one,"{T}, Sacrifice");setChoice(one,"Blue");}
        if(name.equals("fluteBoltUnpayable")){activateAbility(1,phase,one,"{T}: Add {R}");checkPlayableAbility("Flute tax prevents casting Bolt",1,phase,one,"Cast Lightning Bolt",false);}
        setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();assertNotNull("Final priority checkpoint missing",finished);assertEquals(names.size(),choices.size());
        JsonObject result=finished.deepCopy();result.addProperty("scenario",name);result.add("casts",casts);result.add("entries",entries);result.add("name_choices",choices);result.add("activation_before",before==null?JsonNull.INSTANCE:new JsonPrimitive(before));result.add("activation_after",before==null?JsonNull.INSTANCE:new JsonPrimitive(wastelandPlayable(currentGame)));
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
