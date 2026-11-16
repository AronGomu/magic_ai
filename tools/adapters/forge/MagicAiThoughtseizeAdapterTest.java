package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.*;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import forge.game.spellability.*;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Observe original native reveal/choice callbacks; execute native spell costs and effects. */
public class MagicAiThoughtseizeAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private void resolveTop(Game game){game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();}
    private List<String> names(Iterable<Card> cards){List<String> result=new ArrayList<>();for(Card card:cards)result.add(card.getName());Collections.sort(result);return result;}
    private JsonObject projection(Game game,Player one,Player two){
        JsonObject result=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));result.add("players",players);JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Card p:game.getCardsIn(ZoneType.Battlefield))owners.add(p.getName()+"|"+(p.getOwner()==one?"One":"Two")+"|"+(p.getController()==one?"One":"Two"));Collections.sort(owners);result.add("permanent_owners",new Gson().toJsonTree(owners));return result;
    }

    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("seizeArtifact","61ba99e74af5c984fa4e640d4c9391442cd640180a215c00e19177a6e0948fe3");
        hashes.put("seizeChoosePonder","d520a2ded55b922f503f0fc3ed36366d0365825e23d4d6b281eb9551887ee578");
        hashes.put("seizeCountered","bfe7e575cfda6570122283f56a32f9285ac378817d196ec4d9f2e3a45b1ebf7a");
        hashes.put("seizeCreature","afa300b8e2468e0e9084dfc63c1d9ceab7c11e710150dcc87e1ac1291455fe8e");
        hashes.put("seizeEmpty","14067f6a3ae6a5e79f26989024b8d71eda259192f63f883e61e20422bb813589");
        hashes.put("seizeLands","99779bbde0275b7540f111557755857be63ca9db73762e98999b99d9bad7f271");
        hashes.put("seizeOpponent","f59b75e553330ff33488590a6257c36258c90b0fc5e51783a4b11e285873ea00");
        hashes.put("seizeSelf","08dc70f0e1fa5955d63cafab906f1ccf9d762d2419e05cf85056a5682f5bcdb6");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();cards.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        final String[] selected={null};for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonElement raw=e.getAsJsonObject().get("action");if(raw.isJsonObject()&&raw.getAsJsonObject().has("Resolve")){JsonElement id=raw.getAsJsonObject().getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("Discard").get("card");if(!id.isJsonNull())selected[0]=cards.get(id.getAsInt()-1).getName();}}
        final JsonObject[] reveal={null},choice={null};
        for(Player viewer:Arrays.asList(one,two))viewer.dangerouslySetController(new forge.ai.PlayerControllerAi(game,viewer,viewer.getLobbyPlayer()){
            @Override public void reveal(CardCollectionView shown,ZoneType zone,Player owner,String message,boolean suffix){
                if(zone==ZoneType.Hand && reveal[0]==null){JsonObject r=new JsonObject();r.addProperty("player",owner==one?"One":"Two");r.add("cards",new Gson().toJsonTree(names(shown)));reveal[0]=r;}
                super.reveal(shown,zone,owner,message,suffix);
            }
            @Override public CardCollection chooseCardsToDiscardFrom(Player owner,SpellAbility sa,CardCollection valid,int min,int max,CardCollectionView visible){
                assertEquals(sa.getHostCard().getName(),"Thoughtseize");assertSame(viewer,one);assertNull(choice[0]);assertEquals(min,1);assertEquals(max,1);assertEquals(names(visible),names(owner.getCardsIn(ZoneType.Hand)));
                Card chosen=valid.stream().filter(c->c.getName().equals(selected[0])).findFirst().orElseThrow();JsonObject r=new JsonObject();r.addProperty("actor",viewer==one?"One":"Two");r.addProperty("player",owner==one?"One":"Two");r.addProperty("minimum",min);r.addProperty("maximum",max);r.addProperty("life_before",viewer.getLife());r.add("candidates",new Gson().toJsonTree(names(valid)));r.addProperty("selected",chosen.getName());choice[0]=r;return new CardCollection(chosen);
            }
        });
        JsonObject after=null;int index=0,passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){resolveTop(game);passes=0;}}
            else {passes=0;JsonObject a=raw.getAsJsonObject();
                if(a.has("TapLand")){Card c=cards.get(a.getAsJsonObject("TapLand").get("source").getAsInt()-1);SpellAbility ability=c.getManaAbilities().get(0);ability.setActivatingPlayer(actor);assertTrue(ComputerUtil.playNoStack(actor,ability,game,false));}
                else if(a.has("Cast")){JsonObject spec=a.getAsJsonObject("Cast");Card c=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=c.getFirstSpellAbility();spell.setActivatingPlayer(actor);assertTrue(spell.canPlay());
                    assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{playing.resetTargets();JsonObject target=spec.getAsJsonObject("target");if(target.has("Player"))playing.getTargets().add(target.get("Player").getAsString().equals("One")?one:two);else playing.getTargets().add(game.getStack().peekAbility());assertTrue(game.getStack().hasLegalTargeting(playing));}));
                }else assertTrue(a.has("Resolve")); // Selection is consumed by the original synchronous native callback.
            }
            if(++index==2)after=projection(game,one,two);
        }
        assertEquals(choice[0]!=null,selected[0]!=null);assertEquals(reveal[0]!=null,!name.equals("seizeEmpty")&&!name.equals("seizeCountered"));
        JsonObject result=projection(game,one,two);result.add("after_cast",after);result.add("reveal_request",reveal[0]);result.add("discard_request",choice[0]);result.addProperty("scenario",name);result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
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
