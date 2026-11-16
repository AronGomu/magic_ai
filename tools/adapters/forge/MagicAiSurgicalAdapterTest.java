package forge.ai.simulation;
import com.google.gson.*;
import com.google.common.eventbus.Subscribe;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.cost.CostPartMana;
import forge.game.event.GameEventShuffle;
import forge.game.mana.ManaCostBeingPaid;
import forge.game.mana.ManaConversionMatrix;
import forge.game.phase.PhaseType;
import forge.game.player.*;
import forge.game.zone.ZoneType;
import forge.game.spellability.SpellAbility;
import forge.card.mana.ManaCost;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Scripted controller choices using native payment, target and resolution APIs.
 * The human payment entry point permits a deliberate last-life payment that the
 * AI conservatively declines. No card definition, cost, life total or effect is patched.
 * Compulsory native graveyard exile is retained in the observed output.
 */
public class MagicAiSurgicalAdapterTest extends AITest {
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    public static class ShuffleTrace {
        public final int[] counts={0,0};
        private final int one;
        ShuffleTrace(Player one){this.one=one.getId();}
        @Subscribe public void onShuffle(GameEventShuffle event){counts[event.player().getId()==one?0:1]++;}
    }
    private String label(Card c,Player one){return c.getName()+"|"+(c.getOwner()==one?"One":"Two");}
    private JsonObject projection(Game game,Player one,Player two){
        JsonObject r=new JsonObject();JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));r.add("players",players);
        r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>(),named=new ArrayList<>();for(Card p:game.getCardsIn(ZoneType.Battlefield)){
            String seats=(p.getOwner()==one?"One":"Two")+"|"+(p.getController()==one?"One":"Two");owners.add(p.getName()+"|"+seats);
            if(p.getName().equals("Disruptor Flute"))for(String name:p.getNamedCards())named.add(p.getName()+"|"+name+"|"+seats);
        }Collections.sort(owners);Collections.sort(named);r.add("permanent_owners",new Gson().toJsonTree(owners));r.add("named_permanents",new Gson().toJsonTree(named));
        JsonArray mana=new JsonArray();for(Player p:Arrays.asList(one,two)){int[] amounts=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;amounts[i]++;}mana.add(new Gson().toJsonTree(amounts));}r.add("mana",mana);return r;
    }

    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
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
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(scenario.getAsJsonObject("setup").getAsJsonArray("life").get(0).getAsInt(),null);
        two.setLife(scenario.getAsJsonObject("setup").getAsJsonArray("life").get(1).getAsInt(),null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        List<Card> cards=new ArrayList<>();
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){
            JsonObject o=e.getAsJsonObject();cards.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));
        }
        Set<Integer> selected=new HashSet<>();
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonElement a=e.getAsJsonObject().get("action");
            if(a.isJsonObject()&&a.getAsJsonObject().has("Resolve")){
                JsonObject choice=a.getAsJsonObject().getAsJsonObject("Resolve").getAsJsonObject("choice");
                if(choice.has("ExileNamed"))for(JsonElement i:choice.getAsJsonObject("ExileNamed").getAsJsonArray("cards"))selected.add(cards.get(i.getAsInt()-1).getId());
            }
        }
        JsonArray searches=new JsonArray(),payments=new JsonArray();final boolean[] payLife={false};final int[] names={0};
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public boolean payManaCost(ManaCost toPay,CostPartMana part,SpellAbility ability,String prompt,ManaConversionMatrix matrix,boolean effect){
                return PlaySpellAbility.payManaCost(this,toPay,part,ability,actor,prompt,matrix,effect);
            }
            @Override public boolean applyManaToCost(ManaCostBeingPaid cost,SpellAbility ability,String prompt,ManaConversionMatrix matrix,boolean effect){
                JsonObject payment=new JsonObject();payment.addProperty("actor",actor==one?"One":"Two");payment.addProperty("spell",ability.getHostCard().getName());payment.addProperty("adjusted_cost",cost.toString());
                int before=actor.getLife();boolean life=ability.getHostCard().getName().equals("Surgical Extraction")&&payLife[0];
                if(life){assertTrue(cost.containsPhyrexianMana());assertTrue(actor.canPayLife(2,effect,ability));assertTrue(cost.payPhyrexian());ability.setSpendPhyrexianMana(true);}
                actor.getManaPool().applyCardMatrix(matrix);
                assertTrue(actor.getManaPool().payManaCostFromPool(cost,ability,false,ability.getPayingMana()));assertTrue(cost.isPaid());
                if(life)actor.payLife(2,ability,effect);
                payment.addProperty("life_paid",before-actor.getLife());payments.add(payment);return true;
            }
            @Override public String chooseCardName(SpellAbility ability,java.util.function.Predicate<forge.card.ICardFace> predicate,String valid,String message){
                assertEquals(ability.getHostCard().getName(),"Disruptor Flute");names[0]++;
                assertTrue(forge.StaticData.instance().getCommonCards().streamAllFaces().anyMatch(f->f.getName().equals("Surgical Extraction")&&(predicate==null||predicate.test(f))));return "Surgical Extraction";
            }
            @Override public Card chooseSingleCardForZoneChange(ZoneType destination,List<ZoneType> origin,SpellAbility ability,CardCollection options,DelayedReveal reveal,String title,boolean optional,Player decider){
                assertEquals(ability.getHostCard().getName(),"Surgical Extraction");assertSame(decider,actor);
                List<String> candidates=new ArrayList<>(),visible=new ArrayList<>();for(Card c:options)candidates.add(label(c,one));
                if(reveal!=null)for(forge.game.card.CardView c:reveal.getCards())visible.add(c.getName()+"|"+(c.getOwner().getId()==one.getId()?"One":"Two"));
                Card chosen=options.stream().filter(c->selected.contains(c.getId())).findFirst().orElse(null);
                Collections.sort(candidates);Collections.sort(visible);
                JsonObject request=new JsonObject();request.addProperty("actor",actor==one?"One":"Two");request.add("origins",new Gson().toJsonTree(origin));request.addProperty("optional",optional);
                request.add("visible",new Gson().toJsonTree(visible));request.add("candidates",new Gson().toJsonTree(candidates));request.add("selected",chosen==null?JsonNull.INSTANCE:new JsonPrimitive(label(chosen,one)));searches.add(request);return chosen;
            }
            @Override public boolean confirmAction(SpellAbility ability,PlayerActionConfirmMode mode,String message,List<String> options,Card card,Map<String,Object> params){
                if(mode==PlayerActionConfirmMode.ChangeZoneGeneral)return true;
                return super.confirmAction(ability,mode,message,options,card,params);
            }
        });
        ShuffleTrace shuffle=new ShuffleTrace(one);game.subscribeToEvents(shuffle);
        JsonArray casts=new JsonArray(),resolutions=new JsonArray(),targets=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){
                assertEquals(raw.getAsString(),"Pass");if(++passes==2){assertFalse(game.getStack().isEmpty());game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();resolutions.add(projection(game,one,two));passes=0;}continue;
            }
            passes=0;JsonObject action=raw.getAsJsonObject();
            if(action.has("Resolve"))continue; // Native resolution already called the scripted controller choices.
            if(action.has("TapLand")){
                JsonObject spec=action.getAsJsonObject("TapLand");Card card=cards.get(spec.get("source").getAsInt()-1);SpellAbility ability=card.getManaAbilities().get(0);ability.setActivatingPlayer(actor);
                assertTrue(ability.isManaAbility());assertTrue(ability.canPlay());assertTrue(ability.checkRestrictions(card,actor));assertTrue(ComputerUtil.playNoStack(actor,ability,game,false));game.getAction().checkStateEffects(false,new HashSet<>());continue;
            }
            String kind=action.has("CastPaid")?"CastPaid":action.has("CastSpell")?"CastSpell":"Cast";
            JsonObject spec=action.getAsJsonObject(kind);Card card=cards.get(spec.get("spell").getAsInt()-1);SpellAbility spell=card.getFirstSpellAbility();spell.setActivatingPlayer(actor);
            payLife[0]=kind.equals("CastPaid");assertTrue(spell.canPlay());assertTrue(spell.checkRestrictions(card,actor));
            Card target=spec.has("target")?cards.get(spec.getAsJsonObject("target").get("Object").getAsInt()-1):null;
            if(target!=null){
                List<String> candidates=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Graveyard))if(spell.canTarget(c))candidates.add(label(c,one));Collections.sort(candidates);
                JsonObject request=new JsonObject();request.addProperty("spell",card.getName());request.addProperty("actor",actor==one?"One":"Two");request.add("candidates",new Gson().toJsonTree(candidates));request.addProperty("selected",label(target,one));targets.add(request);
            }
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,spell,playing->{if(target!=null){playing.resetTargets();playing.setTargetCard(target);}assertTrue(game.getStack().hasLegalTargeting(playing));}));
            game.getAction().checkStateEffects(false,new HashSet<>());casts.add(projection(game,one,two));
        }
        assertEquals(names[0],name.equals("surgicalTax")?1:0);
        JsonObject result=projection(game,one,two);result.addProperty("scenario",name);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);
        result.addProperty("outcome",one.hasWon()?"Winner:One":two.hasWon()?"Winner:Two":game.isGameOver()?"Draw":"Active");
        JsonObject diagnostics=new JsonObject();diagnostics.add("search_calls",searches);diagnostics.add("shuffles",new Gson().toJsonTree(shuffle.counts));diagnostics.add("payments",payments);
        JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(envelope));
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
