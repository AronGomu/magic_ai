package org.mage.test.magicai;
import com.google.gson.*;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.*;
import mage.game.Game;
import mage.target.Target;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import static org.junit.Assert.*;

/** Diagnostic: use the unmodified native TestPlayer choice-skip command. */
@RunWith(Parameterized.class)
public class MagicAiDauthiChoiceProbeTest extends CardTestPlayerBase {
    private final boolean skip;private boolean started;private JsonObject choice,finished;
    private TestPlayer one,two;
    public MagicAiDauthiChoiceProbeTest(boolean skip){this.skip=skip;}
    @Parameterized.Parameters(name="skip={0}") public static Collection<Object[]> cases(){return Arrays.asList(new Object[]{false},new Object[]{true});}
    private static class Scripted extends TestPlayer {
        private final MagicAiDauthiChoiceProbeTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiDauthiChoiceProbeTest trace){super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean choose(Outcome outcome,Target target,Ability source,Game game,Map<String,java.io.Serializable> options){
            if(!trace.started||source==null||!source.getSourceObject(game).getName().equals("Dauthi Voidwalker"))return super.choose(outcome,target,source,game,options);
            assertNull(trace.choice);JsonObject row=new JsonObject();row.addProperty("minimum",target.getMinNumberOfTargets());row.addProperty("maximum",target.getMaxNumberOfTargets());
            Set<UUID> candidates=target.possibleTargets(getId(),source,game);assertEquals(1,candidates.size());Card card=game.getCard(candidates.iterator().next());assertEquals("Balduvian Bears",card.getName());assertEquals(trace.two.getId(),card.getOwnerId());assertEquals(1,card.getCounters(game).getCount(mage.counters.CounterType.VOID));
            row.addProperty("candidate_count",candidates.size());row.addProperty("candidate_void_counters",card.getCounters(game).getCount(mage.counters.CounterType.VOID));
            boolean returned=super.choose(outcome,target,source,game,options);
            row.addProperty("native_choice_returned",returned);row.addProperty("selected_count",target.getTargets().size());row.addProperty("skip_requested",trace.skip);trace.choice=row;return returned;
        }
        @Override public boolean priority(Game game){
            if(trace.started&&trace.choice!=null&&trace.finished==null&&game.getStack().isEmpty()&&game.getTurnStepType()==PhaseStep.PRECOMBAT_MAIN){
                JsonObject row=new JsonObject();row.addProperty("stack_size",0);row.addProperty("source_in_graveyard",game.getPlayer(trace.one.getId()).getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Dauthi Voidwalker")));
                Card card=game.getExile().getCardsOwned(game,trace.two.getId()).stream().filter(c->c.getName().equals("Balduvian Bears")).findFirst().orElseThrow(()->new AssertionError("missing exiled bear"));
                row.addProperty("void_counters",card.getCounters(game).getCount(mage.counters.CounterType.VOID));Game probe=game.copy();Card copy=probe.getCard(card.getId());
                row.addProperty("permission_granted",!probe.getContinuousEffects().asThough(copy.getId(),AsThoughEffectType.PLAY_FROM_NOT_OWN_HAND_ZONE,copy.getSpellAbility(),trace.one.getId(),probe).isEmpty());
                trace.finished=row;
            }
            return super.priority(game);
        }
    }
    @Override protected TestPlayer createNewPlayer(String name,RangeOfInfluence range){return new Scripted(name,range,this);}
    @Test public void nativeChoiceBoundary()throws Exception {
        one=playerA;two=playerB;removeAllCardsFromLibrary(one);removeAllCardsFromLibrary(two);skipInitShuffling();
        addCard(Zone.BATTLEFIELD,one,"Dauthi Voidwalker");addCard(Zone.BATTLEFIELD,two,"Balduvian Bears");addCard(Zone.HAND,one,"Lightning Bolt");addCard(Zone.BATTLEFIELD,one,"Mountain");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,one,"Lightning Bolt","Balduvian Bears");waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN);
        activateAbility(1,PhaseStep.PRECOMBAT_MAIN,one,"{T}, Sacrifice");setChoice(one,skip?TestPlayer.CHOICE_SKIP:"Balduvian Bears");waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN);
        started=true;setStrictChooseMode(true);setStopAt(1,PhaseStep.BEGIN_COMBAT);execute();
        assertNotNull(choice);assertNotNull(finished);assertEquals(0,choice.get("minimum").getAsInt());assertEquals(1,choice.get("maximum").getAsInt());assertEquals(skip?0:1,choice.get("selected_count").getAsInt());assertTrue(finished.get("source_in_graveyard").getAsBoolean());assertEquals(!skip,finished.get("permission_granted").getAsBoolean());
        JsonObject result=new JsonObject();result.add("choice",choice);result.add("after_resolution",finished);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(skip?"skip.json":"choose.json"),new GsonBuilder().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
    }
}
