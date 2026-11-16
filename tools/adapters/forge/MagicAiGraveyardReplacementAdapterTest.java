package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.card.*;
import forge.game.phase.PhaseType;
import forge.game.player.*;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Scripted decisions only. Native card definitions and replacement handling are unchanged. */
public class MagicAiGraveyardReplacementAdapterTest extends AITest {
    private String name;private Player one,two;private Game game;
    private final List<Card> initial=new ArrayList<>();
    private final List<JsonObject> plannedReplacements=new ArrayList<>();
    private final JsonArray targets=new JsonArray(),replacements=new JsonArray(),discards=new JsonArray();
    private int replacementCalls;
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).toArray(Object[][]::new);}
    }
    private String seat(Player p){return p==one?"One":"Two";}
    private String label(GameEntity e){return e instanceof Player?"Player:"+seat((Player)e):((Card)e).getName()+"|"+seat(((Card)e).getOwner());}
    private String label(SpellAbility s){return s.getHostCard().getName()+"|"+seat(s.getActivatingPlayer())+"|"+(s.isSpell()?"spell":"trigger");}
    private List<SpellAbility> stack(){List<SpellAbility> result=new ArrayList<>();for(forge.game.spellability.SpellAbilityStackInstance i:game.getStack())result.add(i.getSpellAbility());return result;}
    private Card object(int id){return initial.get(id-1);}
    private List<String> names(Iterable<Card> cards){List<String> r=new ArrayList<>();for(Card c:cards)r.add(c.getName());Collections.sort(r);return r;}
    private JsonObject projection(){
        JsonObject r=new JsonObject();JsonArray players=new JsonArray(),mana=new JsonArray();
        for(Player p:Arrays.asList(one,two)){
            JsonObject v=new JsonObject();v.addProperty("life",p.getLife());
            for(ZoneType zone:Arrays.asList(ZoneType.Hand,ZoneType.Graveyard,ZoneType.Exile)){
                List<String> names=new ArrayList<>();for(Card c:p.getCardsIn(zone))names.add(c.getName());Collections.sort(names);v.add(zone.name().toLowerCase(Locale.ROOT),new Gson().toJsonTree(names));
            }
            List<String> battlefield=new ArrayList<>(),creatures=new ArrayList<>();
            for(Card c:p.getCardsIn(ZoneType.Battlefield)){battlefield.add(c.getName()+"|"+c.isTapped());if(c.isCreature())creatures.add(c.getName()+"|"+c.getNetPower()+"|"+c.getNetToughness()+"|"+c.getDamage());}
            Collections.sort(battlefield);Collections.sort(creatures);v.add("battlefield",new Gson().toJsonTree(battlefield));v.add("creatures",new Gson().toJsonTree(creatures));players.add(v);
            int[] pool=new int[6];for(forge.game.mana.Mana m:p.getManaPool()){byte c=m.getColor();int i=c==forge.card.MagicColor.WHITE?0:c==forge.card.MagicColor.BLUE?1:c==forge.card.MagicColor.BLACK?2:c==forge.card.MagicColor.RED?3:c==forge.card.MagicColor.GREEN?4:5;pool[i]++;}mana.add(new Gson().toJsonTree(pool));
        }
        r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());
        List<String> owners=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))owners.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));return r;
    }

    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("replaceLeylineDeaths","be97c5f8b19acfca8ccd7c22597397d4d6ebeb3b9cd75706a316f11f6fb4f3e3");
        hashes.put("replaceLeylineManaOpponent","19d7ffc804badac890b86760a11cfe02d3cc5faed91c03536c92eec4ddf2ef57");
        hashes.put("replaceLeylineManaOwn","4ac60775c84a7df673b0ab6469f06a32eaf0ce5c4e7d02e96f3297df59292857");
        hashes.put("replaceRipCounteredSpell","0afec42c18af10db863bdad53f76d3b4e60281372579de0703a45a7f29017aef");
        hashes.put("replaceRipDeaths","11840c4c2ba273cb8fe2d855a3ecf7f499ed4bdc639afdd86e67bf66cc7e0c27");
        hashes.put("replaceRipDiscard","6f1098e999d1840bf8aba17b65eefd2ceb034fd4260e58c4e78e842c5425bf57");
        hashes.put("replaceRipEntry","60a730f8344c258fc2a4827c6d156007eda86b183ed3d3f7121178ba926af57c");
        hashes.put("replaceRipEntryCounter","7975786a0c640f86534b0bf6eb4cf9abc997b560620bc9ad18b3e5d3a14503ec");
        hashes.put("replaceRipLeaves","f66c0ba240dd1b09746299bf1bede5ed4bc97547a3cb968f5e71f33004addd15");
        hashes.put("replaceRipMana","a320d1261786bc8bbb36a71918a20445d508df5b60d98c15333bc64fba5d4bf9");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        initial.clear();plannedReplacements.clear();replacementCalls=0;while(targets.size()>0)targets.remove(0);while(replacements.size()>0)replacements.remove(0);while(discards.size()>0)discards.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();initial.add(addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("ChooseReplacement"))plannedReplacements.add(d);}
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public byte chooseColor(String message,SpellAbility sa,forge.card.ColorSet options){assertEquals(sa.getHostCard().getName(),"Lotus Petal");assertTrue(options.hasBlue());return forge.card.MagicColor.BLUE;}
            @Override public int chooseNumberForKeywordCost(SpellAbility sa,forge.game.cost.Cost cost,forge.game.keyword.KeywordInterface keyword,String prompt,int maximum){assertEquals(keyword.getKeyword(),forge.game.keyword.Keyword.REPLICATE);return 0;}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){for(SpellAbility sa:abilities){assertEquals(sa.getHostCard().getName(),"Rest in Peace");assertFalse(sa.usesTargeting());assertTrue(ComputerUtil.playStack(sa,actor,game));}}
            @Override public forge.game.replacement.ReplacementEffect chooseSingleReplacementEffect(List<forge.game.replacement.ReplacementEffect> options){
                List<String> candidates=new ArrayList<>();for(forge.game.replacement.ReplacementEffect effect:options){assertTrue(effect.getHostCard().getName().equals("Rest in Peace")||effect.getHostCard().getName().equals("Leyline of the Void"));candidates.add(label(effect.getHostCard()));}Collections.sort(candidates);
                forge.game.replacement.ReplacementEffect selected=options.get(0);
                if(options.size()>1){assertEquals(options.size(),2);JsonObject d=plannedReplacements.get(replacementCalls++);assertEquals(d.get("actor").getAsString(),seat(actor));Card wanted=object(d.getAsJsonObject("action").getAsJsonObject("ChooseReplacement").getAsJsonObject("effect").get("source").getAsInt());selected=options.stream().filter(e->e.getHostCard().equals(wanted)).findFirst().orElseThrow();}
                JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",label(selected.getHostCard()));replacements.add(r);return selected;
            }
            @Override public CardCollection chooseCardsToDiscardFrom(Player owner,SpellAbility sa,CardCollection valid,int min,int max,CardCollectionView visible){
                assertEquals(sa.getHostCard().getName(),"Thoughtseize");assertSame(actor,one);assertSame(owner,two);assertEquals(min,1);assertEquals(max,1);assertEquals(names(visible),names(owner.getCardsIn(ZoneType.Hand)));
                Card selected=valid.stream().filter(c->c.getName().equals("Isamaru, Hound of Konda")).findFirst().orElseThrow();JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.add("candidates",new Gson().toJsonTree(names(valid)));r.addProperty("selected",selected.getName());discards.add(r);return new CardCollection(selected);
            }
        });
        JsonArray casts=new JsonArray(),resolutions=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){assertFalse(game.getStack().isEmpty());game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();resolutions.add(projection());passes=0;}continue;}
            passes=0;JsonObject action=raw.getAsJsonObject();if(action.has("ChooseReplacement")||action.has("Resolve"))continue;
            if(action.has("TapLand")){Card card=object(action.getAsJsonObject("TapLand").get("source").getAsInt());SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));game.getAction().checkStateEffects(false,new HashSet<>());continue;}
            String kind=action.has("CastReplicate")?"CastReplicate":action.has("Cast")?"Cast":"CastSpell";JsonObject spec=action.getAsJsonObject(kind);Card card=object(spec.get("spell").getAsInt());SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
            final GameEntity target;final SpellAbility stackTarget;
            if(!spec.has("target")){target=null;stackTarget=null;}
            else {JsonObject t=spec.getAsJsonObject("target");if(t.has("Player")){target=t.get("Player").getAsString().equals("One")?one:two;stackTarget=null;}
                else if(t.get("Object").getAsInt()<=initial.size()){target=object(t.get("Object").getAsInt());stackTarget=null;}
                else {target=null;String wanted=card.getName().equals("Counterspell")?"Lightning Bolt|One|spell":"Rest in Peace|One|trigger";stackTarget=stack().stream().filter(s->label(s).equals(wanted)).findFirst().orElseThrow();}}
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{
                if(target!=null||stackTarget!=null){List<String> candidates=new ArrayList<>();
                    if(stackTarget!=null){for(SpellAbility option:stack())if(playing.canTargetSpellAbility(option))candidates.add(label(option));}
                    else {for(GameEntity option:playing.getTargetRestrictions().getAllCandidates(playing))candidates.add(label(option));}
                    Collections.sort(candidates);JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("source",card.getName());r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",stackTarget!=null?label(stackTarget):label(target));targets.add(r);
                    playing.resetTargets();if(stackTarget!=null)playing.getTargets().add(stackTarget);else playing.getTargets().add(target);assertTrue(game.getStack().hasLegalTargeting(playing));
                }
            }));game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();casts.add(projection());
        }
        assertEquals(replacementCalls,plannedReplacements.size());assertTrue(game.getStack().isEmpty());JsonObject result=projection();result.addProperty("scenario",name);result.add("casts",casts);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("discard_calls",discards);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
