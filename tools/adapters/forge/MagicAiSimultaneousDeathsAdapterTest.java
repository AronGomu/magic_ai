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
public class MagicAiSimultaneousDeathsAdapterTest extends AITest {
    private String name;private Player one,two;private Game game;
    private final List<Card> initial=new ArrayList<>();
    private final List<JsonObject> plannedReplacements=new ArrayList<>();
    private final JsonArray targets=new JsonArray(),replacements=new JsonArray(),discards=new JsonArray();
    private int replacementCalls,triggerCalls;
    private final JsonArray dividedTargets=new JsonArray();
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
        hashes.put("deathBatchBothPlayers","e6a3a07560bdd724a0570fa2fce670892cb2b5578a65d2ae7ae6bd6f7910e039");
        hashes.put("deathBatchBothPlayersActiveTwo","bb6cf263831c2c2ad39fc2f9873226bde93ccc6a8ab3ca731e39462128f6dc33");
        hashes.put("deathBatchBothPlayersLeyline","f94a37aa53191319465c9e19bdb594f5a175dc81489a2d46ee81892b9444f36a");
        hashes.put("deathBatchBothPlayersRip","07a1ec9bfa4f24a95045bfd422eaa2e853fe9495d8e32062ec9a48a519a08abf");
        hashes.put("deathBatchLeyline","17839717d669ee3dee04c0057362e5ca445652ac8e448c149226debed9b364e4");
        hashes.put("deathBatchOpponentToken","5a27f2d32dbc59b753558e94a9036467f7e2578e2c748f8b28e404b56ed82dc2");
        hashes.put("deathBatchOverlap","bb710b9f7c8f998f765dcf6aa2dc945fae544ffa786a580ed8139191f689ca44");
        hashes.put("deathBatchRip","584ec55f1c5cdcb60c6881bd8659b376cef19deca5dad099c1240038ea7a23b1");
        hashes.put("deathBatchSelfToken","09d164809b155e1a55000fd140e9fcf3de44b7771aa9ce403ecd92b7526c3aec");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b&255));assertEquals(hashes.get(name),digest.toString());
        while(dividedTargets.size()>0)dividedTargets.remove(0);initial.clear();plannedReplacements.clear();plannedTriggers.clear();replacementCalls=0;triggerCalls=0;while(sacrifices.size()>0)sacrifices.remove(0);while(nameChoices.size()>0)nameChoices.remove(0);while(targets.size()>0)targets.remove(0);while(replacements.size()>0)replacements.remove(0);while(discards.size()>0)discards.remove(0);
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,scenario.getAsJsonObject("setup").get("active").getAsString().equals("One")?one:two);
        for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();initial.add(o.get("card").getAsString().equals("Goblin Token")?addToken("r_1_1_goblin",o.get("owner").getAsString().equals("One")?one:two):addCardToZone(o.get("card").getAsString(),o.get("owner").getAsString().equals("One")?one:two,ZoneType.valueOf(o.get("zone").getAsString())));}
        JsonArray initialLibraries=new JsonArray();for(Player actor:Arrays.asList(one,two)){List<String> expected=new ArrayList<>();for(JsonElement e:scenario.getAsJsonObject("setup").getAsJsonArray("objects")){JsonObject o=e.getAsJsonObject();if(o.get("zone").getAsString().equals("Library")&&o.get("owner").getAsString().equals(seat(actor)))expected.add(o.get("card").getAsString());}List<String> actual=new ArrayList<>();for(Card c:actor.getCardsIn(ZoneType.Library))actual.add(c.getName());assertEquals(actual,expected);initialLibraries.add(new Gson().toJsonTree(actual));}
        for(JsonElement e:scenario.getAsJsonArray("decisions")){JsonObject d=e.getAsJsonObject();if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("ChooseReplacement"))plannedReplacements.add(d);if(d.get("action").isJsonObject()&&d.getAsJsonObject("action").has("ChooseTriggerTarget"))plannedTriggers.add(d);}
        for(Player actor:Arrays.asList(one,two))actor.dangerouslySetController(new PlayerControllerAi(game,actor,actor.getLobbyPlayer()){
            @Override public byte chooseColor(String message,SpellAbility sa,forge.card.ColorSet options){assertEquals(sa.getHostCard().getName(),"Lotus Petal");assertTrue(options.hasBlue());return forge.card.MagicColor.BLUE;}
            @Override public int chooseNumberForKeywordCost(SpellAbility sa,forge.game.cost.Cost cost,forge.game.keyword.KeywordInterface keyword,String prompt,int maximum){assertEquals(keyword.getKeyword(),forge.game.keyword.Keyword.REPLICATE);return 0;}
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities){for(SpellAbility sa:abilities){
                assertEquals(sa.getHostCard().getName(),"Pashalik Mons");assertTrue(sa.usesTargeting());JsonObject d=plannedTriggers.get(triggerCalls++);assertEquals(d.get("actor").getAsString(),seat(actor));
                Player selected=d.getAsJsonObject("action").getAsJsonObject("ChooseTriggerTarget").getAsJsonObject("target").get("Player").getAsString().equals("One")?one:two;
                List<String> candidates=new ArrayList<>();for(GameEntity option:sa.getTargetRestrictions().getAllCandidates(sa))candidates.add(label(option));Collections.sort(candidates);
                JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("source",sa.getHostCard().getName());r.addProperty("minimum",sa.getTargetRestrictions().getMinTargets(sa.getHostCard(),sa));r.add("candidates",new Gson().toJsonTree(candidates));r.addProperty("selected",label(selected));targets.add(r);
                sa.resetTargets();sa.getTargets().add(selected);assertTrue(game.getStack().hasLegalTargeting(sa));assertTrue(ComputerUtil.playStack(sa,actor,game));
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
            passes=0;JsonObject action=raw.getAsJsonObject();if(action.has("ChooseReplacement")||action.has("Resolve")||action.has("ChooseTriggerTarget")||action.has("OrderTriggers"))continue;
            if(action.has("CastDividedDamage")){
                JsonObject spec=action.getAsJsonObject("CastDividedDamage");Card card=object(spec.get("spell").getAsInt());SpellAbility sa=card.getFirstSpellAbility();sa.setActivatingPlayer(actor);assertTrue(sa.canPlay());assertTrue(sa.checkRestrictions(card,actor));
                assertTrue(ComputerUtil.handlePlayingSpellAbility(actor,sa,playing->{
                    playing.clearTargets();List<String> candidates=new ArrayList<>();for(GameEntity option:playing.getTargetRestrictions().getAllCandidates(playing))candidates.add(label(option));Collections.sort(candidates);
                    JsonObject r=new JsonObject();r.addProperty("actor",seat(actor));r.addProperty("minimum",playing.getMinTargets());r.addProperty("maximum",playing.getMaxTargets());r.addProperty("total",playing.getDividedValue());r.add("candidates",new Gson().toJsonTree(candidates));
                    List<String> allocations=new ArrayList<>();for(JsonElement rawPart:spec.getAsJsonArray("assignments")){JsonObject part=rawPart.getAsJsonObject();Card selected=object(part.get("target").getAsInt());assertTrue(playing.canTarget(selected));playing.getTargets().add(selected);playing.addDividedAllocation(selected,part.get("amount").getAsInt());allocations.add(label(selected)+"|"+part.get("amount").getAsInt());}Collections.sort(allocations);r.add("allocations",new Gson().toJsonTree(allocations));dividedTargets.add(r);assertEquals(playing.getStillToDivide(),0);assertTrue(game.getStack().hasLegalTargeting(playing));
                }));game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();casts.add(projection());continue;
            }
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
        JsonObject result=projection();result.addProperty("scenario",name);result.add("casts",casts);result.add("activations",activations);result.add("sacrifices",sacrifices);result.add("name_choices",nameChoices);result.add("resolutions",resolutions);result.add("targets",targets);result.add("divided_targets",dividedTargets);result.addProperty("outcome",game.isGameOver()?"Ended":"Active");JsonObject diagnostics=new JsonObject();diagnostics.add("replacement_calls",replacements);diagnostics.add("discard_calls",discards);diagnostics.add("initial_libraries",initialLibraries);JsonObject envelope=new JsonObject();envelope.add("projection",result);envelope.add("native_diagnostics",diagnostics);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve(input.getFileName()),new GsonBuilder().setPrettyPrinting().create().toJson(envelope),StandardOpenOption.CREATE_NEW);
    }
}
