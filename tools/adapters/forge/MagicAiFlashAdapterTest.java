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

/** Original Thrull/Drake triggers, target candidates and exchange/sacrifice execution. */
public class MagicAiFlashAdapterTest extends AITest {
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
        hashes.put("thrullDoesNotStopTalent","6ba377f5b13a2bec2373eddb292614df1f24b352f005e360b841b00d47bf60c9");
        hashes.put("thrullFlashAfterEntry","3becb07a09d38b5b9762fda358f88073bb00830ad2afeee35db5ecb35655ee2a");
        hashes.put("thrullFlashBeforeEntry","aa690880307137ba626a8bb7d4aeefbc76dc0746572bcc9a5b8f8645de1e07eb");
        hashes.put("thrullRemovedAfterEntry","6ddd2801c4d63706e411d98463e927a6ec02be4cf966b3d7f41bf45d998cd898");
        hashes.put("thrullRemovedBeforeEntry","7460442338c61dfb52c9ca6dc40f73d302c13ae49155243c1f13c63b126fdd8a");
        hashes.put("thrullSuppressesOpponent","6d88e91a6949ed3a3a83d62e455db836095d1d36682b8bf57c590de0ca8e52ce");
        hashes.put("thrullSuppressesOwn","edeb9837ccfcce924ac3a621ef73cf6d996ed0b227ce98de2a7e2b2d1bd9b203");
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
                    assertTrue(spell.canPlay(), "Native cast legality: " + card.getName());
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
