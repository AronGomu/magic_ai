package org.mage.test.magicai;

import mage.Mana;
import mage.abilities.SpellAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.stack.Spell;
import mage.target.Target;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.util.Arrays;
import java.util.List;
import java.util.stream.Collectors;

import static org.junit.Assert.*;

@RunWith(Parameterized.class)
public class MagicAiLilianasDefeatTest extends CardTestPlayerBase {
    private static final String DEFEAT = "Liliana's Defeat";
    private static final String WALKER = "Liliana Vess";
    private static final String CREATURE = "Orcish Bowmasters";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    @Parameterized.Parameters(name = "seat={0}, target={1}")
    public static Object[][] cases() {
        return new Object[][] {{0, WALKER}, {1, WALKER}, {0, CREATURE}, {1, CREATURE}};
    }

    private final int seat;
    private final String targetName;

    public MagicAiLilianasDefeatTest(int seat, String targetName) {
        this.seat = seat;
        this.targetName = targetName;
    }

    @Test
    public void defeat() {
        TestPlayer caster = seat == 0 ? playerA : playerB;
        TestPlayer opponent = seat == 0 ? playerB : playerA;
        activePlayer = caster;
        skipInitShuffling();
        addCard(Zone.HAND, caster, DEFEAT);
        addCard(Zone.BATTLEFIELD, caster, "Swamp");
        addCard(Zone.BATTLEFIELD, caster, "Island");
        addCard(Zone.BATTLEFIELD, opponent, WALKER);
        addCard(Zone.BATTLEFIELD, opponent, CREATURE);
        addCard(Zone.BATTLEFIELD, opponent, "Delver of Secrets");

        castSpell(1, MAIN, caster, DEFEAT, targetName);
        runCode("verify target and payment", 1, MAIN, caster, (info, player, game) -> {
            assertEquals(1, game.getStack().size());
            Spell spell = (Spell) game.getStack().peek();
            SpellAbility ability = spell.getSpellAbility();
            Target target = ability.getTargets().get(0).copy();
            assertEquals(targetName, game.getPermanent(target.getFirstTarget()).getName());
            target.clearChosen();
            List<String> candidates = target.possibleTargets(caster.getId(), ability, game).stream()
                    .map(id -> game.getPermanent(id).getName()).sorted().collect(Collectors.toList());
            assertEquals(Arrays.asList(WALKER, CREATURE), candidates);
            Mana payment = spell.getStackAbility().getManaCostsToPay().getPayment();
            assertEquals(1, payment.getBlack());
            assertEquals(1, payment.count());
        });
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        assertGraveyardCount(caster, DEFEAT, 1);
        assertGraveyardCount(opponent, targetName, 1);
        assertLife(caster, 20);
        int opponentLife = targetName.equals(WALKER) ? 17 : 20;
        assertLife(opponent, opponentLife);
        System.out.printf("DEFEAT_PROBE seat=%d target=%s candidates=%s life=20,%d%n",
                seat, targetName, Arrays.asList(WALKER, CREATURE), opponentLife);
    }
}
