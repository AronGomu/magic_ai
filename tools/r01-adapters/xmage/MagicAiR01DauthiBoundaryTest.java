package org.mage.test.magicai;

import com.google.gson.*;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.constants.*;
import mage.counters.CounterType;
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

/** Paired pinned/patched native chooser boundary. No manual target insertion. */
@RunWith(Parameterized.class)
public class MagicAiR01DauthiBoundaryTest extends CardTestPlayerBase {
    private final int eligible;
    private final boolean skip;
    private final boolean patched = Boolean.getBoolean("magicai.patched");
    private TestPlayer one, two;
    private boolean started;
    private JsonObject choice, finished;

    public MagicAiR01DauthiBoundaryTest(int eligible, boolean skip) {
        this.eligible = eligible;
        this.skip = skip;
    }
    @Parameterized.Parameters(name="eligible={0},skip={1}")
    public static Collection<Object[]> cases() {
        return Arrays.asList(new Object[]{0,false}, new Object[]{1,false},
                new Object[]{2,false}, new Object[]{1,true}, new Object[]{2,true});
    }
    private static class Scripted extends TestPlayer {
        private final MagicAiR01DauthiBoundaryTest trace;
        Scripted(String name, RangeOfInfluence range, MagicAiR01DauthiBoundaryTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range)); this.trace=trace;
        }
        Scripted(Scripted other) { super(other); trace=other.trace; }
        @Override public TestPlayer copy() { return new Scripted(this); }
        @Override public boolean choose(Outcome outcome, Target target, Ability source,
                                        Game game, Map<String,java.io.Serializable> options) {
            if (!trace.started || source==null || !source.getSourceObject(game).getName().equals("Dauthi Voidwalker"))
                return super.choose(outcome,target,source,game,options);
            assertNull(trace.choice);
            JsonObject row=new JsonObject(); trace.choice=row;
            row.addProperty("minimum",target.getMinNumberOfTargets());
            row.addProperty("maximum",target.getMaxNumberOfTargets());
            Set<UUID> candidates=target.possibleTargets(getId(),source,game);
            assertEquals(trace.eligible,candidates.size());
            List<String> labels=new ArrayList<>();
            for(UUID id:candidates) {
                Card card=game.getCard(id);
                assertEquals(trace.two.getId(),card.getOwnerId());
                assertEquals(1,card.getCounters(game).getCount(CounterType.VOID));
                labels.add(card.getName());
            }
            Collections.sort(labels); row.add("candidates",new Gson().toJsonTree(labels));
            assertEquals(trace.patched?1:0,target.getMinNumberOfTargets());
            assertEquals(1,target.getMaxNumberOfTargets());
            boolean returned=super.choose(outcome,target,source,game,options);
            row.addProperty("returned",returned);
            List<String> selected=new ArrayList<>();
            for(UUID id:target.getTargets())selected.add(game.getCard(id).getName());
            row.add("selected",new Gson().toJsonTree(selected));
            return returned;
        }
        @Override public boolean priority(Game game) {
            if(trace.started && trace.choice!=null && trace.finished==null && game.getStack().isEmpty()
                    && game.getTurnStepType()==PhaseStep.PRECOMBAT_MAIN) {
                JsonObject row=new JsonObject(); row.addProperty("stack_size",0);
                row.addProperty("source_in_graveyard",game.getPlayer(trace.one.getId()).getGraveyard().getCards(game)
                        .stream().anyMatch(c->c.getName().equals("Dauthi Voidwalker")));
                List<String> permissions=new ArrayList<>(),voidCards=new ArrayList<>();
                Game probe=game.copy();
                for(Card card:game.getExile().getCardsOwned(game,trace.two.getId())) {
                    if(card.getCounters(game).getCount(CounterType.VOID)>0)voidCards.add(card.getName());
                    Card copy=probe.getCard(card.getId());
                    if(!probe.getContinuousEffects().asThough(copy.getId(),AsThoughEffectType.PLAY_FROM_NOT_OWN_HAND_ZONE,
                            copy.getSpellAbility(),trace.one.getId(),probe).isEmpty())permissions.add(copy.getName());
                }
                Collections.sort(permissions); Collections.sort(voidCards);
                row.add("permissions",new Gson().toJsonTree(permissions));
                row.add("void_cards",new Gson().toJsonTree(voidCards)); trace.finished=row;
            }
            return super.priority(game);
        }
    }
    @Override protected TestPlayer createNewPlayer(String name,RangeOfInfluence range) {
        return new Scripted(name,range,this);
    }
    @Test public void nativeChoiceBoundary() throws Exception {
        one=playerA; two=playerB;
        removeAllCardsFromLibrary(one); removeAllCardsFromLibrary(two); skipInitShuffling();
        addCard(Zone.BATTLEFIELD,one,"Dauthi Voidwalker");
        // An opponent-owned card without a void counter is never eligible.
        addCard(Zone.EXILED,two,"Memnite");
        if(eligible>0) {
            addCard(Zone.BATTLEFIELD,two,"Balduvian Bears");
            addCard(Zone.HAND,one,"Lightning Bolt"); addCard(Zone.BATTLEFIELD,one,"Mountain");
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,one,"Lightning Bolt","Balduvian Bears");
            waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN);
        }
        if(eligible>1) {
            addCard(Zone.BATTLEFIELD,two,"Grizzly Bears");
            addCard(Zone.HAND,one,"Lightning Bolt"); addCard(Zone.BATTLEFIELD,one,"Mountain");
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,one,"Lightning Bolt","Grizzly Bears");
            waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN);
        }
        activateAbility(1,PhaseStep.PRECOMBAT_MAIN,one,"{T}, Sacrifice");
        if(eligible>0)setChoice(one,skip?TestPlayer.CHOICE_SKIP:"Balduvian Bears");
        waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN);
        started=true; setStrictChooseMode(true); setStopAt(1,PhaseStep.BEGIN_COMBAT);
        boolean rejected=false;
        try { execute(); }
        catch(AssertionError error) {
            // Only TestPlayer's explicit rejection of skip on a mandatory range
            // is expected. A setup, card, timing or other assertion must fail JUnit.
            if(!(patched && skip && choice!=null && error.getMessage()!=null
                    && error.getMessage().contains("Wrong skip command found")))throw error;
            rejected=true;
        }
        assertNotNull(choice);
        assertEquals(patched && skip,rejected);
        if(!rejected) {
            assertNotNull(finished); assertTrue(finished.get("source_in_graveyard").getAsBoolean());
            assertEquals(eligible,finished.getAsJsonArray("void_cards").size());
            int selected=eligible==0||skip?0:1;
            assertEquals(selected,choice.getAsJsonArray("selected").size());
            assertEquals(selected,finished.getAsJsonArray("permissions").size());
            if(selected==1)assertEquals("Balduvian Bears",finished.getAsJsonArray("permissions").get(0).getAsString());
        }
        JsonObject result=new JsonObject(); result.addProperty("eligible",eligible);
        result.addProperty("skip",skip); result.addProperty("patched",patched);
        result.addProperty("skip_rejected",rejected); result.add("choice",choice);
        result.add("after_resolution",finished==null?JsonNull.INSTANCE:finished);
        Path output=Paths.get(System.getProperty("magicai.output")); Files.createDirectories(output);
        Files.write(output.resolve("eligible-"+eligible+"-skip-"+skip+".json"),
                new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8),
                StandardOpenOption.CREATE_NEW);
    }
}
