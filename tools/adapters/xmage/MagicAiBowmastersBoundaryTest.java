package org.mage.test.magicai;

import mage.abilities.Ability;
import mage.constants.*;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.target.Target;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.util.UUID;
import static org.junit.Assert.*;

/** Reference probes for timing and non-target amass choices, before Rust implementation. */
public class MagicAiBowmastersBoundaryTest extends CardTestPlayerBase {
    private static final String BOW = "Orcish Bowmasters";
    private String damageCreature, chosenArmy;
    private int damageChoices, armyChoices;
    private static class Scripted extends TestPlayer {
        private final MagicAiBowmastersBoundaryTest trace;
        Scripted(String name,RangeOfInfluence range,MagicAiBowmastersBoundaryTest trace){super(new TestComputerPlayer(name,range));this.trace=trace;}
        Scripted(Scripted other){super(other);trace=other.trace;}
        @Override public TestPlayer copy(){return new Scripted(this);}
        @Override public boolean chooseTarget(Outcome outcome,Target target,Ability source,Game game){
            if(source!=null&&source.getSourceObject(game)!=null&&source.getSourceObject(game).getName().equals(BOW)){
                assertFalse(target.isNotTarget());
                UUID id=trace.playerB.getId();
                if(trace.damageCreature!=null)id=game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p->p.getName().equals(trace.damageCreature)).findFirst().get().getId();
                assertTrue(target.canTarget(getId(),id,source,game));target.addTarget(id,source,game);
                assertTrue(target.getTargets().contains(id));trace.damageChoices++;return true;
            }
            return super.chooseTarget(outcome,target,source,game);
        }
        @Override public boolean choose(Outcome outcome,Target target,Ability source,Game game){
            if(source!=null&&source.getSourceObject(game)!=null&&source.getSourceObject(game).getName().equals(BOW)&&trace.chosenArmy!=null){
                assertTrue("Amass chooses without targeting",target.isNotTarget());
                assertEquals(2,target.possibleTargets(getId(),source,game).size());
                UUID id=game.getBattlefield().getAllActivePermanents().stream()
                    .filter(p->p.getName().equals(trace.chosenArmy)).findFirst().get().getId();
                assertTrue(target.canTarget(getId(),id,source,game));target.addTarget(id,source,game);
                assertTrue(target.getTargets().contains(id));trace.armyChoices++;return true;
            }
            return super.choose(outcome,target,source,game);
        }
    }
    @Override protected TestPlayer createNewPlayer(String name,RangeOfInfluence range){return new Scripted(name,range,this);}
    private void bowInHand(){addCard(Zone.BATTLEFIELD,playerA,"Swamp",2);addCard(Zone.HAND,playerA,BOW);}
    private void finish(int turn,PhaseStep phase){setStrictChooseMode(true);setStopAt(turn,phase);execute();}
    @Test public void entryCreatesAndGrowsArmyBeforeStateActions(){
        bowInHand();castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,BOW);finish(1,PhaseStep.BEGIN_COMBAT);
        assertLife(playerB,19);assertPowerToughness(playerA,"Orc Army Token",1,1);assertEquals(1,damageChoices);
    }
    @Test public void upkeepDrawDoesNotConsumeFirstDrawStepExemption(){
        addCard(Zone.BATTLEFIELD,playerA,BOW);addCard(Zone.BATTLEFIELD,playerB,"Island");addCard(Zone.HAND,playerB,"Reach Through Mists");
        castSpell(2,PhaseStep.UPKEEP,playerB,"Reach Through Mists");finish(2,PhaseStep.PRECOMBAT_MAIN);
        assertLife(playerB,19);assertHandCount(playerB,2);assertPowerToughness(playerA,"Orc Army Token",1,1);assertEquals(1,damageChoices);
    }
    @Test public void firstDrawStepDrawCountsBeforeBowmastersEnters(){
        bowInHand();addCard(Zone.BATTLEFIELD,playerB,"Island");addCard(Zone.HAND,playerB,"Reach Through Mists");
        castSpell(2,PhaseStep.DRAW,playerA,BOW);waitStackResolved(2,PhaseStep.DRAW);
        castSpell(2,PhaseStep.DRAW,playerB,"Reach Through Mists");finish(2,PhaseStep.PRECOMBAT_MAIN);
        assertLife(playerB,18);assertPowerToughness(playerA,"Orc Army Token",2,2);assertEquals(2,damageChoices);
    }
    @Test public void eachCardInOneDrawInstructionTriggersSeparately(){
        addCard(Zone.BATTLEFIELD,playerA,BOW);addCard(Zone.BATTLEFIELD,playerB,"Island",3);addCard(Zone.HAND,playerB,"Divination");
        castSpell(2,PhaseStep.PRECOMBAT_MAIN,playerB,"Divination");setChoice(playerA,"When ");finish(2,PhaseStep.BEGIN_COMBAT);
        assertLife(playerB,18);assertPowerToughness(playerA,"Orc Army Token",2,2);assertEquals(2,damageChoices);
    }
    @Test public void ownDrawsDoNotTrigger(){
        addCard(Zone.BATTLEFIELD,playerA,BOW);addCard(Zone.BATTLEFIELD,playerA,"Island",3);addCard(Zone.HAND,playerA,"Divination");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Divination");finish(1,PhaseStep.BEGIN_COMBAT);
        assertLife(playerB,20);assertPermanentCount(playerA,"Orc Army Token",0);assertEquals(0,damageChoices);
    }
    @Test public void armyDamagedByTheTriggerGrowsBeforeLethalStateAction(){
        bowInHand();damageCreature="Changeling Outcast";addCard(Zone.BATTLEFIELD,playerA,damageCreature);
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,BOW);finish(1,PhaseStep.BEGIN_COMBAT);
        assertPowerToughness(playerA,damageCreature,2,2);assertDamageReceived(playerA,damageCreature,1);
        assertPermanentCount(playerA,"Orc Army Token",0);assertLife(playerB,20);
    }
    @Test public void amassChoosesAmongArmiesWithoutTargetingProtection(){
        bowInHand();chosenArmy="Chameleon Colossus";addCard(Zone.BATTLEFIELD,playerA,chosenArmy);addCard(Zone.BATTLEFIELD,playerA,"Changeling Outcast");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,BOW);finish(1,PhaseStep.BEGIN_COMBAT);
        assertPowerToughness(playerA,chosenArmy,5,5);assertPowerToughness(playerA,"Changeling Outcast",1,1);
        assertPermanentCount(playerA,"Orc Army Token",0);assertEquals(1,armyChoices);
    }
    @Test public void amassRetainsTheExistingArmyAndAddsOrc(){
        bowInHand();addCard(Zone.BATTLEFIELD,playerA,"Swamp",2);addCard(Zone.HAND,playerA,"Lazotep Reaver");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lazotep Reaver");waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN);
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,BOW);finish(1,PhaseStep.BEGIN_COMBAT);
        assertPowerToughness(playerA,"Zombie Army Token",2,2);assertPermanentCount(playerA,"Orc Army Token",0);
        Permanent army=currentGame.getBattlefield().getAllActivePermanents().stream().filter(p->p.getName().equals("Zombie Army Token")).findFirst().get();
        assertTrue(army.hasSubtype(SubType.ARMY,currentGame));assertTrue(army.hasSubtype(SubType.ZOMBIE,currentGame));assertTrue(army.hasSubtype(SubType.ORC,currentGame));
    }
    @Test public void torporOrbSuppressesEntryButNotLaterDrawTriggers(){
        bowInHand();addCard(Zone.BATTLEFIELD,playerA,"Torpor Orb");addCard(Zone.BATTLEFIELD,playerB,"Island");addCard(Zone.HAND,playerB,"Reach Through Mists");
        castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,BOW);castSpell(2,PhaseStep.PRECOMBAT_MAIN,playerB,"Reach Through Mists");finish(2,PhaseStep.BEGIN_COMBAT);
        assertLife(playerB,19);assertPowerToughness(playerA,"Orc Army Token",1,1);assertEquals(1,damageChoices);
    }
}
