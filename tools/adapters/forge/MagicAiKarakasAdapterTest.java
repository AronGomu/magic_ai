package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.ability.ApiType;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.player.DelayedReveal;
import forge.game.zone.ZoneType;
import forge.game.spellability.*;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Native Karakas activation, payment, legend callbacks and state-based actions. */
public class MagicAiKarakasAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private String actor(Player p,Player one){return p==one?"One":"Two";}
    private String label(Card p,Player one){return p.getName()+"|"+actor(p.getOwner(),one)+"|"+actor(p.getController(),one);}
    private JsonObject projection(Game game,Player one,Player two){
        JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));result.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Card p:game.getCardsIn(ZoneType.Battlefield))owners.add(label(p,one));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));
        JsonArray mana=new JsonArray();for(Player p:Arrays.asList(one,two)){int[] amounts=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;amounts[i]++;}mana.add(new Gson().toJsonTree(amounts));}result.add("mana",mana);return result;
    }
    private void stateActions(Game game){game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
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
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();Card card=addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString()));card.setSickness(false);cards.add(card);}
        JsonArray activationRequests=new JsonArray(),legendRequests=new JsonArray();
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public <T extends GameEntity> T chooseSingleEntityForEffect(FCollectionView<T> options,DelayedReveal reveal,SpellAbility sa,String title,boolean optional,Player targeted,Map<String,Object> params){
                if(sa.getApi()!=ApiType.InternalLegendaryRule)return super.chooseSingleEntityForEffect(options,reveal,sa,title,optional,targeted,params);
                List<T> choices=new ArrayList<>();for(T o:options)choices.add(o);choices.sort(Comparator.comparingLong(o->((Card)o).getGameTimestamp()));assertEquals(choices.size(),2);
                int selected=name.equals("karakasLegendNew")?1:0;Card keep=(Card)choices.get(selected);
                JsonObject request=new JsonObject();request.addProperty("actor",actor(actor,one));request.addProperty("name",keep.getName());JsonArray labels=new JsonArray();
                for(int i=0;i<choices.size();i++){Card p=(Card)choices.get(i);labels.add(label(p,one)+"|"+p.isTapped()+"|"+(i==0?"older":"newer"));}
                request.add("candidates",labels);request.add("selected",labels.get(selected));request.add("before",projection(game,one,two));legendRequests.add(request);return choices.get(selected);
            }
        });
        int passes=0;JsonObject afterActivation=null;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");passes++;if(passes==2){assertFalse(game.getStack().isEmpty());game.getStack().resolveStack();stateActions(game);passes=0;}continue;}
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("KeepLegend")){assertFalse(legendRequests.isEmpty());continue;}
            if(a.has("PlayLand")){
                int index=a.getAsJsonObject("PlayLand").get("land").getAsInt()-1;Card land=cards.get(index);assertTrue(actor.canPlayLand(land,false,null));Card moved=actor.playLand(land,null);assertNotNull(moved);cards.set(index,moved);stateActions(game);continue;
            }
            if(a.has("TapForMana")||a.has("TapLand")){
                JsonObject spec=a.getAsJsonObject(a.has("TapForMana")?"TapForMana":"TapLand");int id=spec.get("source").getAsInt();Card land;
                if(id<=cards.size())land=cards.get(id-1);else land=actor.getCardsIn(ZoneType.Battlefield).stream().filter(c->c.getName().equals("Karakas")&&!c.isTapped()).findFirst().orElseThrow();
                SpellAbility mana=land.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));continue;
            }
            if(a.has("ActivateLand")){
                JsonObject spec=a.getAsJsonObject("ActivateLand");Card land=cards.get(spec.get("source").getAsInt()-1);Card target=cards.get(spec.getAsJsonObject("target").get("Object").getAsInt()-1);
                SpellAbility activation=land.getSpellAbilities().stream().filter(sa->!sa.isSpell()&&sa.usesTargeting()).findFirst().orElseThrow();activation.setActivatingPlayer(actor);
                assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,activation,playing->{
                    playing.resetTargets();List<String> choices=new ArrayList<>();for(GameEntity option:playing.getTargetRestrictions().getAllCandidates(playing))choices.add(label((Card)option,one));Collections.sort(choices);
                    assertTrue(playing.canTarget(target));JsonObject request=new JsonObject();request.addProperty("actor",actor(actor,one));request.addProperty("source",land.getName());request.add("candidates",new Gson().toJsonTree(choices));request.addProperty("selected",label(target,one));activationRequests.add(request);playing.getTargets().add(target);assertTrue(game.getStack().hasLegalTargeting(playing));
                }));
                if(land.getName().equals("Karakas")){assertNull(afterActivation);afterActivation=projection(game,one,two);}continue;
            }
            String kind=a.has("Cast")?"Cast":"CastCreature";JsonObject spec=a.getAsJsonObject(kind);Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(actor);SpellAbility stackTarget=game.getStack().isEmpty()?null:game.getStack().peekAbility();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{
                if(spec.has("target")){playing.resetTargets();if(card.getName().equals("Stifle"))playing.getTargets().add(stackTarget);else playing.getTargets().add(cards.get(spec.getAsJsonObject("target").get("Object").getAsInt()-1));assertTrue(game.getStack().hasLegalTargeting(playing));}
            }));
        }
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("after_activation",afterActivation==null?JsonNull.INSTANCE:afterActivation);result.add("activation_requests",activationRequests);result.add("legend_requests",legendRequests);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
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
