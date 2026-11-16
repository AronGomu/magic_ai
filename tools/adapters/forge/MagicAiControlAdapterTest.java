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

/** Original Drake/Orb triggers, target candidates and exchange/sacrifice execution. */
public class MagicAiControlAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private void resolveTop(Game game){game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
    private JsonObject projection(Game game,Player one,Player two){
        JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));result.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Card p:game.getCardsIn(ZoneType.Battlefield))owners.add(p.getName()+"|"+(p.getOwner()==one?"One":"Two")+"|"+(p.getController()==one?"One":"Two"));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));return result;
    }
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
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
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();Card card=addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString()));card.setSickness(false);cards.add(card);}
        final JsonObject[] targetRequest={null};
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public List<AbilitySub> chooseModeForAbility(SpellAbility sa,List<AbilitySub> possible,int min,int num,boolean repeat){assertEquals(sa.getHostCard().getName(),"Abrade");AbilitySub destroy=sa.getAdditionalAbilityList("Choices").get(1);assertTrue(possible.contains(destroy));return Collections.singletonList(destroy);}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){
                for(SpellAbility sa:abilities){
                    if(!sa.getHostCard().getName().equals("Gilded Drake")){super.orderAndPlaySimultaneousSa(Collections.singletonList(sa));continue;}
                    assertSame(actor,one);assertEquals(sa.getMinTargets(),0);assertEquals(sa.getMaxTargets(),1);
                    List<forge.game.GameEntity> options=sa.getTargetRestrictions().getAllCandidates(sa);List<String> candidates=new ArrayList<>();Card selected=null;
                    for(forge.game.GameEntity option:options){candidates.add(option.getName());if(option.getName().equals("Grizzly Bears"))selected=(Card)option;}Collections.sort(candidates);
                    boolean choose=!name.equals("drakeNoTarget")&&!name.equals("drakeNoCandidates");sa.resetTargets();
                    if(choose){assertNotNull(selected);assertTrue(sa.canTarget(selected));sa.getTargets().add(selected);}
                    if(!candidates.isEmpty()){targetRequest[0]=new JsonObject();targetRequest[0].addProperty("actor","One");targetRequest[0].addProperty("minimum",sa.getMinTargets());targetRequest[0].add("candidates",new Gson().toJsonTree(candidates));targetRequest[0].add("selected",choose?new JsonPrimitive(selected.getName()):JsonNull.INSTANCE);}
                    assertTrue(ComputerUtil.playStack(sa,actor,game));
                }
            }
        });
        int entry=scenario.getAsJsonArray("assertions").get(0).getAsJsonObject().get("checkpoint").getAsInt();int index=0,passes=0;JsonObject afterEntry=null;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");passes++;if(passes==2){resolveTop(game);passes=0;}}
            else {
                passes=0;JsonObject a=raw.getAsJsonObject();
                if(a.has("TapForMana")){Card land=cards.get(a.getAsJsonObject("TapForMana").get("source").getAsInt()-1);SpellAbility mana=land.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));}
                else if(!a.has("ChooseTriggerTarget")){
                    String kind=a.has("CastMode")?"CastMode":a.has("Cast")?"Cast":a.has("CastSpell")?"CastSpell":"CastCreature";JsonObject spec=a.getAsJsonObject(kind);Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(actor);SpellAbility stackTarget=game.getStack().isEmpty()?null:game.getStack().peekAbility();
                    assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{
                        for(SpellAbility part=playing;part!=null;part=part.getSubAbility())if(part.usesTargeting()){
                            part.resetTargets();int id=spec.getAsJsonObject("target").get("Object").getAsInt();
                            if(card.getName().equals("Stifle"))part.getTargets().add(stackTarget);
                            else if(id<=cards.size())part.getTargets().add(cards.get(id-1));
                            else {Card drake=null;for(Card c:game.getCardsIn(ZoneType.Battlefield))if(c.getName().equals("Gilded Drake"))drake=c;assertNotNull(drake);part.getTargets().add(drake);}
                        }
                        assertTrue(game.getStack().hasLegalTargeting(playing));
                    }));
                }
            }
            index++;if(index==entry)afterEntry=projection(game,one,two);
        }
        assertNotNull(afterEntry);assertEquals(game.getStack().size(),0);JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_entry",afterEntry);result.add("nonempty_target_request",targetRequest[0]==null?JsonNull.INSTANCE:targetRequest[0]);result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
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
