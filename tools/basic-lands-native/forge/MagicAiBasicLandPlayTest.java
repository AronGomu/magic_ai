package forge.ai.simulation;

import com.google.gson.Gson;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.card.MagicColor;
import forge.game.phase.PhaseType;
import forge.game.zone.ZoneType;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.stream.StreamSupport;

import static org.testng.Assert.*;

public class MagicAiBasicLandPlayTest extends AITest {
    @Test
    public void island() throws Exception {
        check("Island", MagicColor.BLUE);
    }

    @Test
    public void mountain() throws Exception {
        check("Mountain", MagicColor.RED);
    }

    private void check(String name, byte color) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getPlayers().get(0);
        var opponent = game.getPlayers().get(1);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, actor);
        var handLand = addCardToZone(name, actor, ZoneType.Hand);
        var second = addCardToZone(name, actor, ZoneType.Hand);
        var opposingLand = addCardToZone(name, opponent, ZoneType.Hand);
        boolean opponentRejected = !opponent.canPlayLand(opposingLand, false, null);
        assertTrue(opponentRejected);
        assertTrue(actor.canPlayLand(handLand, false, null));

        var land = actor.playLand(handLand, null);
        assertNotNull(land);
        boolean untappedAfterPlay = !land.isTapped();
        boolean secondRejected = !actor.canPlayLand(second, false, null);
        assertTrue(untappedAfterPlay);
        assertTrue(secondRejected);
        assertTrue(game.getStack().isEmpty());

        var mana = land.getManaAbilities().getFirst();
        mana.setActivatingPlayer(actor);
        assertTrue(ComputerUtil.playNoStack(actor, mana, game, false));
        var colors = StreamSupport.stream(actor.getManaPool().spliterator(), false)
                .map(m -> m.getColor()).toList();
        assertEquals(colors, java.util.List.of(color));
        assertTrue(land.isTapped());
        assertTrue(game.getStack().isEmpty());

        var projection = new Object[] {opponentRejected, secondRejected, untappedAfterPlay,
                land.isTapped(), game.getStack().size(), colors.size()};
        Files.writeString(Path.of(System.getProperty("magicai.output"), name + ".json"),
                new Gson().toJson(projection));
    }
}
