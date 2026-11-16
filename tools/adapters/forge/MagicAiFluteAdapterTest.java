package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.zone.ZoneType;
import forge.game.spellability.SpellAbility;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Frozen scripted choices through native entry replacements, cost payment and ability legality. */
public class MagicAiFluteAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);}
    }
    private JsonObject projection(Game game,Player one,Player two){
        JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));r.add("players",players);
        r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>(),named=new ArrayList<>();for(Card p:game.getCardsIn(ZoneType.Battlefield)){
            String seats=(p.getOwner()==one?"One":"Two")+"|"+(p.getController()==one?"One":"Two");owners.add(p.getName()+"|"+seats);
            if(p.getName().equals("Disruptor Flute"))for(String name:p.getNamedCards())named.add(p.getName()+"|"+name+"|"+seats);
        }Collections.sort(owners);Collections.sort(named);r.add("permanent_owners",new Gson().toJsonTree(owners));r.add("named_permanents",new Gson().toJsonTree(named));
        JsonArray mana=new JsonArray();for(Player p:Arrays.asList(one,two)){int[] amounts=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;amounts[i]++;}mana.add(new Gson().toJsonTree(amounts));}r.add("mana",mana);return r;
    }
    private boolean wastelandPlayable(Game game,Player one){
        Card card=one.getCardsIn(ZoneType.Battlefield).stream().filter(c->c.getName().equals("Wasteland")).findFirst().orElseThrow();
        SpellAbility ability=card.getSpellAbilities().stream().filter(a->!a.isSpell()&&!a.isManaAbility()&&a.usesTargeting()).findFirst().orElseThrow();ability.setActivatingPlayer(one);boolean payable=ability.canPlay(),permitted=ability.checkRestrictions(card,one);System.out.println("ACTIVATION_LEGALITY Wasteland canPlay="+payable+" checkRestrictions="+permitted);return payable&&permitted;
    }
    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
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
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,scenario.getAsJsonObject("setup").get("active").getAsString().equals("One")?one:two);
        List<Card> cards=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();cards.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        List<String> names=new ArrayList<>();for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonElement a=e.getAsJsonObject().get("action");if(a.isJsonObject()&&a.getAsJsonObject().has("Resolve"))names.add(a.getAsJsonObject().getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("NameCard").get("name").getAsString());}
        JsonArray choices=new JsonArray(),casts=new JsonArray(),entries=new JsonArray();final int[] chosen={0};
        one.dangerouslySetController(new forge.ai.PlayerControllerAi(game,one,one.getLobbyPlayer()){
            @Override public String chooseCardName(SpellAbility sa,java.util.function.Predicate<forge.card.ICardFace> predicate,String valid,String message){
                assertEquals(sa.getHostCard().getName(),"Disruptor Flute");String selected=names.get(chosen[0]++);
                boolean admitted=forge.StaticData.instance().getCommonCards().streamAllFaces().anyMatch(face->face.getName().equals(selected)&&(predicate==null||predicate.test(face)));assertTrue(admitted,"Native naming catalogue rejected "+selected);
                JsonObject request=new JsonObject();request.addProperty("actor","One");request.addProperty("selected",selected);request.addProperty("admitted",admitted);request.addProperty("source_on_battlefield",game.getCardsIn(ZoneType.Battlefield).stream().anyMatch(c->c.getId()==sa.getHostCard().getId()));choices.add(request);return selected;
            }
            @Override public byte chooseColor(String message,SpellAbility sa,forge.card.ColorSet options){assertEquals(sa.getHostCard().getName(),"Lotus Petal");assertTrue(options.hasAnyColor(forge.card.MagicColor.BLUE));return forge.card.MagicColor.BLUE;}
        });
        Boolean before=name.equals("fluteStopsWasteland")?wastelandPlayable(game,one):null;if(before!=null)assertTrue(before);
        int passes=0,acknowledged=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){
                assertEquals(raw.getAsString(),"Pass");if(++passes==2){assertFalse(game.getStack().isEmpty());int previous=chosen[0];game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();if(chosen[0]>previous)entries.add(projection(game,one,two));passes=0;}continue;
            }
            passes=0;JsonObject a=raw.getAsJsonObject();
            if(a.has("Resolve")){assertTrue(acknowledged<choices.size());assertEquals(a.getAsJsonObject("Resolve").getAsJsonObject("choice").getAsJsonObject("NameCard").get("name").getAsString(),choices.get(acknowledged++).getAsJsonObject().get("selected").getAsString());continue;}
            if(a.has("TapLand")){
                JsonObject spec=a.getAsJsonObject("TapLand");Card card=cards.get(spec.get("source").getAsInt()-1);SpellAbility ability=card.getManaAbilities().get(0);ability.setActivatingPlayer(actor);assertTrue(ability.isManaAbility());assertTrue(ability.canPlay());assertTrue(ability.checkRestrictions(card,actor));assertTrue(ComputerUtil.playNoStack(actor,ability,game,false));game.getAction().checkStateEffects(false,new HashSet<>());continue;
            }
            String kind=a.has("CastPaid")?"CastPaid":a.has("CastSpell")?"CastSpell":"Cast";JsonObject spec=a.getAsJsonObject(kind);Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(actor);
            if(kind.equals("CastPaid")){List<SpellAbility> alternatives=forge.game.GameActionUtil.getAlternativeCosts(spell,actor,true);assertEquals(alternatives.size(),1);spell=alternatives.get(0);spell.setActivatingPlayer(actor);}
            assertTrue(spell.canPlay());assertTrue(spell.checkRestrictions(card,actor));SpellAbility target=game.getStack().isEmpty()?null:game.getStack().peekAbility();
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{
                if(spec.has("target")){playing.resetTargets();JsonObject t=spec.getAsJsonObject("target");if(t.has("Player"))playing.getTargets().add(t.get("Player").getAsString().equals("One")?one:two);
                    else if(card.getName().equals("Force of Will"))playing.getTargets().add(target);
                    else playing.getTargets().add(game.getCardsIn(ZoneType.Battlefield).stream().filter(c->c.getName().equals("Disruptor Flute")).findFirst().orElseThrow());}
                assertTrue(game.getStack().hasLegalTargeting(playing));
            }));casts.add(projection(game,one,two));
        }
        assertEquals(acknowledged,names.size());assertEquals(choices.size(),names.size());
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("casts",casts);result.add("entries",entries);result.add("name_choices",choices);
        result.add("activation_before",before==null?JsonNull.INSTANCE:new JsonPrimitive(before));result.add("activation_after",before==null?JsonNull.INSTANCE:new JsonPrimitive(wastelandPlayable(game,one)));
        if(before!=null)assertFalse(wastelandPlayable(game,one));
        if(name.equals("fluteBoltUnpayable")){SpellAbility bolt=cards.get(2).getFirstSpellAbility();bolt.setActivatingPlayer(one);assertFalse(forge.ai.ComputerUtilCost.canPayCost(bolt,one,false));}
        result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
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
