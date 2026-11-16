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
public class MagicAiPashalikAdapterTest extends AITest {
    private String name;private Player one,two;private Game game;
    private final List<Card> initial=new ArrayList<>();
    private final List<JsonObject> plannedReplacements=new ArrayList<>();
    private final JsonArray targets=new JsonArray(),replacements=new JsonArray(),discards=new JsonArray();
    private int replacementCalls,triggerCalls;
    private final List<JsonObject> plannedTriggers=new ArrayList<>();
    private final JsonArray sacrifices=new JsonArray(),nameChoices=new JsonArray();
    private SpellAbility activation(Card source,Player actor){
        SpellAbility result=source.getSpellAbilities().stream().filter(sa->!sa.isSpell()&&!sa.isTrigger()&&!sa.isManaAbility()&&sa.getPayCosts()!=null&&sa.getPayCosts().getCostParts().stream().anyMatch(c->c instanceof forge.game.cost.CostSacrifice)).findFirst().orElseThrow();
        result.setActivatingPlayer(actor);return result;
    }
    private void activate(JsonObject spec,Player actor){
        Card source=object(spec.get("source").getAsInt()),victim=object(spec.get("sacrifice").getAsInt());
        SpellAbility sa=activation(source,actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(source,actor));
        sa.resetPaidHash();sa.setPaidLife(0);game.getStack().freezeStack(sa);
        forge.game.cost.CostPayment payment=new forge.game.cost.CostPayment(sa.getPayCosts(),sa);
        assertTrue(payment.payComputerCosts(new forge.ai.AiCostDecision(actor,sa,false){
            @Override public forge.game.cost.PaymentDecision visit(forge.game.cost.CostSacrifice cost){
                assertEquals(cost.getAbilityAmount(sa),1);assertTrue(cost.canPay(sa,actor,false));
                CardCollection candidates=CardLists.getValidCards(actor.getCardsIn(ZoneType.Battlefield),cost.getType().split(";"),actor,source,sa);
                candidates=CardLists.filter(candidates,CardPredicates.canBeSacrificedBy(sa,false));assertTrue(candidates.contains(victim));
                List<String> labels=new ArrayList<>();for(Card c:candidates)labels.add(label(c));Collections.sort(labels);
                JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("source",source.getName());r.addProperty("targeting",false);r.add("candidates",new Gson().toJsonTree(labels));r.addProperty("selected",label(victim));sacrifices.add(r);
                return forge.game.cost.PaymentDecision.card(victim);
            }
        }));game.getStack().addAndUnfreeze(sa);game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
    }
    @DataProvider(name="cases") public Object[][] cases()throws Exception{
        try(java.util.stream.Stream<Path> p=Files.list(Paths.get(System.getProperty("magicai.scenarios")))){return p.filter(f->f.toString().endsWith(".json")).sorted().map(f->new Object[]{f}).toArray(Object[][]::new);}
    }
    private String seat(Player p){return p==one?"One":"Two";}
    private String label(GameEntity e){return e instanceof Player?"Player:"+seat((Player)e):((Card)e).getName()+"|"+seat(((Card)e).getOwner());}
    private String label(SpellAbility s){return s.getHostCard().getName()+"|"+seat(s.getActivatingPlayer())+"|"+(s.isSpell()?"spell":s.isTrigger()?"trigger":"ability");}
    private List<SpellAbility> stack(){List<SpellAbility> result=new ArrayList<>();for(forge.game.spellability.SpellAbilityStackInstance i:game.getStack())result.add(i.getSpellAbility());return result;}
    private Card object(int id){if(id<=initial.size())return initial.get(id-1);assertEquals(name,"pashalikCastThenSacrifice");return one.getCardsIn(ZoneType.Battlefield).stream().filter(c->c.getName().equals("Pashalik Mons")).findFirst().orElseThrow();}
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
        r.add("players",players);r.add("mana",mana);r.add("library_sizes",new Gson().toJsonTree(new int[]{one.getCardsIn(ZoneType.Library).size(),two.getCardsIn(ZoneType.Library).size()}));r.addProperty("stack_size",game.getStack().size());List<String> stackLabels=new ArrayList<>();for(SpellAbility sa:stack())stackLabels.add(label(sa));r.add("stack",new Gson().toJsonTree(stackLabels));
        List<String> owners=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))owners.add(c.getName()+"|"+seat(c.getOwner())+"|"+seat(c.getController()));Collections.sort(owners);r.add("permanent_owners",new Gson().toJsonTree(owners));
        List<String> tokens=new ArrayList<>();for(Card c:game.getCardsIn(ZoneType.Battlefield))if(c.isToken()){assertEquals(c.getName(),"Goblin Token");assertTrue(c.getColor().isMonoColor()&&c.getColor().hasRed());assertTrue(c.getType().hasCreatureType("Goblin"));assertEquals(c.getNetPower(),1);assertEquals(c.getNetToughness(),1);tokens.add(label(c));}Collections.sort(tokens);r.add("tokens",new Gson().toJsonTree(tokens));return r;
    }

    @Test(dataProvider="cases") public void runScenario(Path input)throws Exception{
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();name=scenario.get("name").getAsString();Map<String,String> hashes=new HashMap<>();
        hashes.put("pashalikCastThenSacrifice","73dc0779487fbb353d06b31ca844bebed7fd51e488dbba59bca51c26bba3bd9c");
        hashes.put("pashalikCounterActivation","814ef0b9a586d14e0c366f9346185b52de102dfb1b5522459832f1af10155fd8");
        hashes.put("pashalikCounterDeath","b1f2a59a4a1566ba3980b3d242b4b678ef3ca598135088758b91d2b73539ca8b");
        hashes.put("pashalikNamedActivationDisabled","6cf3d7033fa14306feb37fa4fed556b44147bccdcc1c81421a56eeda88d6a94a");
        hashes.put("pashalikNonGoblinDies","7c640fae3164dc0eb066a9152cac67186dd0d60cc46946c0d6bac961a51b47cb");
        hashes.put("pashalikOpponentGoblinDies","32334d91b740ed51c21f6f79937d1526aaf0386ae1cb29e9f76c3be9b3d02874");
        hashes.put("pashalikOverlap","3154b398a02a15405e6357d2127983fb2f45df0ffb093c3a803f5b3e5a918764");
        hashes.put("pashalikSelf","18302a29461e36cf932a8875fae827a7f5aee98c1f693d42ba8762f0d2cab5fe");
        hashes.put("pashalikSelfLeyline","02542cba6899b13298d48cb52d03b95218c9d5294851fc171ea2cdf5c5988787");
        hashes.put("pashalikSelfRip","e129f5ac3bbf17f8c7b3afa7f5771b931f0fab6c07f98b5bb70fd453f7248984");
        hashes.put("pashalikSourceDies","577e1753198039ca47e580843ff3f0423ddd54310689caf2bbcf1bed802fa6b5");
        hashes.put("pashalikToken","2092e46aecba3e7d408895e5548a1a9f5b0990e5826163d8c4dc0464db44132c");
        hashes.put("pashalikTokenLeyline","f0a8f6f1e1a1b78d28766713469bfaa6329ac10be86ca64761dad9f4661d0af4");
        hashes.put("pashalikTokenRip","617cf8c3aad93acf6ef1c3dc7beb7ca45bd616af8224c79b6901bc4ebc73e54c");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        initial.clear();plannedReplacements.clear();plannedTriggers.clear();replacementCalls=0;triggerCalls=0;while(sacrifices.size()>0)sacrifices.remove(0);while(nameChoices.size()>0)nameChoices.remove(0);while(targets.size()>0)targets.remove(0);while(replacements.size()>0)replacements.remove(0);while(discards.size()>0)discards.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();initial.add(o.get("card").getAsString().equals("Goblin Token")?addToken("r_1_1_goblin",o.get("owner").getAsString().equals("One")?one:two):addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        JsonArray initialLibraries=new JsonArray();for(Player actor:Arrays.asList(one,two)){List<String> expected=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")&&o.get("owner").getAsString().equals(seat(actor)))expected.add(o.get("card").getAsString());}List<String> actual=new ArrayList<>();for(Card c:actor.getCardsIn(ZoneType.Library))actual.add(c.getName());assertEquals(actual,expected);initialLibraries.add(new Gson().toJsonTree(actual));}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("ChooseReplacement"))plannedReplacements.add(d);if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("ChooseTriggerTarget"))plannedTriggers.add(d);}
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public byte chooseColor(String message,SpellAbility sa,forge.card.ColorSet options){assertEquals(sa.getHostCard().getName(),"Lotus Petal");assertTrue(options.hasBlue());return forge.card.MagicColor.BLUE;}
            @Override public int chooseNumberForKeywordCost(SpellAbility sa,forge.game.cost.Cost cost,forge.game.keyword.KeywordInterface keyword,String prompt,int maximum){assertEquals(keyword.getKeyword(),forge.game.keyword.Keyword.REPLICATE);return 0;}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){for(SpellAbility sa:abilities){
                assertEquals(sa.getHostCard().getName(),"Pashalik Mons");assertTrue(sa.usesTargeting());JsonObject d=plannedTriggers.get(triggerCalls++);assertEquals(d.get("actor").getAsString(),seat(actor));
                assertEquals(d.getAsJsonObject("action").getAsJsonObject("ChooseTriggerTarget").getAsJsonObject("target").get("Player").getAsString(),"Two");
                List<String> candidates=new ArrayList<>();for(GameEntity option:sa.getTargetRestrictions().getAllCandidates(sa))candidates.add(label(option));Collections.sort(candidates);
                JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("source",sa.getHostCard().getName());r.addProperty("minimum",sa.getTargetRestrictions().getMinTargets(sa.getHostCard(),sa));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",label(two));targets.add(r);
                sa.resetTargets();sa.getTargets().add(two);assertTrue(game.getStack().hasLegalTargeting(sa));assertTrue(ComputerUtil.playStack(sa,actor,game));
            }}
            @Override public String chooseCardName(SpellAbility sa,java.util.function.Predicate<forge.card.ICardFace> predicate,String valid,String message){
                assertEquals(name,"pashalikNamedActivationDisabled");assertEquals(sa.getHostCard().getName(),"Disruptor Flute");String selected="Pashalik Mons";
                boolean admitted=forge.StaticData.instance().getCommonCards().streamAllFaces().anyMatch(face->face.getName().equals(selected)&&(predicate==null||predicate.test(face)));assertTrue(admitted);
                JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("selected",selected);r.addProperty("admitted",admitted);nameChoices.add(r);return selected;
            }
            @Override public forge.game.replacement.ReplacementEffect chooseSingleReplacementEffect(List<forge.game.replacement.ReplacementEffect> options){
                List<String> candidates=new ArrayList<>();for(forge.game.replacement.ReplacementEffect effect:options){assertTrue(effect.getHostCard().getName().equals("Rest in Peace")||effect.getHostCard().getName().equals("Leyline of the Void")||effect.getHostCard().getName().equals("Disruptor Flute"));candidates.add(label(effect.getHostCard()));}Collections.sort(candidates);
                forge.game.replacement.ReplacementEffect selected=options.get(0);
                if(options.size()>1){assertEquals(options.size(),2);JsonObject d=plannedReplacements.get(replacementCalls++);assertEquals(d.get("actor").getAsString(),seat(actor));Card wanted=object(d.getAsJsonObject("action").getAsJsonObject("ChooseReplacement").getAsJsonObject("effect").get("source").getAsInt());selected=options.stream().filter(e->e.getHostCard().equals(wanted)).findFirst().orElseThrow();}
                JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",label(selected.getHostCard()));replacements.add(r);return selected;
            }

        });
        JsonArray casts=new JsonArray(),resolutions=new JsonArray(),activations=new JsonArray();int passes=0;
        for(JsonElement e:scenario.getAsJsonArray("decisions")){
            JsonObject d=e.getAsJsonObject();Player actor=d.get("actor").getAsString().equals("One")?one:two;JsonElement raw=d.get("action");
            if(raw.isJsonPrimitive()){assertEquals(raw.getAsString(),"Pass");if(++passes==2){assertFalse(game.getStack().isEmpty());game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();resolutions.add(projection());passes=0;}continue;}
            passes=0;JsonObject action=raw.getAsJsonObject();if(action.has("ChooseReplacement")||action.has("Resolve")||action.has("ChooseTriggerTarget"))continue;
            if(action.has("ActivateSacrifice")){activate(action.getAsJsonObject("ActivateSacrifice"),actor);activations.add(projection());continue;}
            if(action.has("TapLand")){Card card=object(action.getAsJsonObject("TapLand").get("source").getAsInt());SpellAbility mana=card.getManaAbilities().get(0);mana.setActivatingPlayer(actor);assertTrue(mana.canPlay());assertTrue(ComputerUtil.playNoStack(actor,mana,game,false));game.getAction().checkStateEffects(false,new HashSet<>());continue;}
            String kind=action.has("CastReplicate")?"CastReplicate":action.has("Cast")?"Cast":action.has("CastCreature")?"CastCreature":"CastSpell";JsonObject spec=action.getAsJsonObject(kind);Card card=object(spec.get("spell").getAsInt());SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
            final GameEntity target;final SpellAbility stackTarget;
            if(!spec.has("target")){target=null;stackTarget=null;}
            else {JsonObject t=spec.getAsJsonObject("target");if(t.has("Player")){target=t.get("Player").getAsString().equals("One")?one:two;stackTarget=null;}
                else if(t.get("Object").getAsInt()<=initial.size()){target=object(t.get("Object").getAsInt());stackTarget=null;}
                else if(card.getName().equals("Lightning Bolt")){throw new AssertionError("Unexpected dynamic Bolt target");}
                else {target=null;String wanted="Pashalik Mons|One|"+(name.equals("pashalikCounterActivation")?"ability":"trigger");stackTarget=stack().stream().filter(s->label(s).equals(wanted)).findFirst().orElseThrow();}}
            assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{
                if(target!=null||stackTarget!=null){List<String> candidates=new ArrayList<>();
                    if(stackTarget!=null){for(SpellAbility option:stack())if(playing.canTargetSpellAbility(option))candidates.add(label(option));}
                    else {for(GameEntity option:playing.getTargetRestrictions().getAllCandidates(playing))candidates.add(label(option));}
                    Collections.sort(candidates);JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("source",card.getName());r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",stackTarget!=null?label(stackTarget):label(target));targets.add(r);
                    playing.resetTargets();if(stackTarget!=null)playing.getTargets().add(stackTarget);else playing.getTargets().add(target);assertTrue(game.getStack().hasLegalTargeting(playing));
                }
            }));game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();casts.add(projection());
        }
        assertEquals(replacementCalls,plannedReplacements.size());assertEquals(triggerCalls,plannedTriggers.size());assertTrue(game.getStack().isEmpty());
        if(name.equals("pashalikNamedActivationDisabled")){assertEquals(nameChoices.size(),1);SpellAbility restricted=activation(object(1),one);assertTrue(restricted.canPlay());assertFalse(restricted.checkRestrictions(restricted.getHostCard(),one));}else assertEquals(nameChoices.size(),0);
        JsonObject result=projection();result.addProperty("scenario",name);result.add("casts",casts);result.add("activations",activations);result.add("sacrifices",sacrifices);result.add("name_choices",nameChoices);result.add("resolutions",resolutions);result.add("targets",targets);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("discard_calls",discards);diagnostics.add("initial_libraries",initialLibraries);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
