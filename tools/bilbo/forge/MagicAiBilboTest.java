package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.player.DelayedReveal;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.card.Card;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.replacement.ReplacementEffect;
import forge.game.spellability.SpellAbility;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;

import static org.testng.Assert.*;

public class MagicAiBilboTest extends AITest {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static final String BILBO = "Bilbo, Thief in the Night";
    private static final String ADVENTURER = "Brazen Borrower";
    private static final String ADVENTURE = "Petty Theft";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var input = Files.readString(Path.of(System.getProperty("magicai.bilbo.input")));
        JsonParser.parseString(input).getAsJsonArray().forEach(row -> {
            for (int seat : new int[]{0, 1}) rows.add(new Object[]{row.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static String zone(Game game, Card original) {
        if (original == null) return null;
        return game.getCardState(original).getZone().getZoneType().name();
    }

    private static JsonObject state(Game game, Player opponent, Card bilbo, Card card, Card victim, Card land) {
        var row = new JsonObject();
        row.addProperty("bilbo_zone", zone(game, bilbo));
        row.addProperty("card_zone", zone(game, card));
        row.addProperty("target_zone", zone(game, victim));
        row.addProperty("stack", game.getStack().size());
        row.addProperty("tapped_lands", land != null && game.getCardState(land).isTapped() ? 1 : 0);
        row.addProperty("opponent_life", opponent.getLife());
        row.addProperty("adventure_permission", card.getName().equals(ADVENTURER)
                && !game.getCardState(card).getMayPlay().isEmpty());
        return row;
    }

    @Test(dataProvider = "windows")
    public void bilbo(JsonObject window, int seat) throws Exception {
        var game = initAndCreateGame();
        var actor = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        String name = window.get("card").getAsString();
        boolean adventure = name.equals(ADVENTURER);
        boolean counter = window.has("counter");
        boolean decline = window.has("decline");
        var bilbo = addCard(BILBO, actor);
        var card = addCardToZone(name, actor, ZoneType.Graveyard);
        var victim = adventure || name.equals("Pyroclasm") ? addCard("Grizzly Bears", opponent) : null;
        var land = window.has("land") ? addCard(window.get("land").getAsString(), actor) : null;
        var answer = counter ? addCardToZone("Counterspell", opponent, ZoneType.Hand) : null;
        if (counter) {
            addCard("Island", opponent);
            addCard("Island", opponent);
        }
        if (window.has("cage")) addCard("Grafdigger's Cage", opponent);

        actor.dangerouslySetController(new PlayerControllerAi(game, actor, actor.getLobbyPlayer()) {
            @Override public void orderAndPlaySimultaneousSa(List<SpellAbility> abilities) {
                for (SpellAbility ability : abilities) {
                    assertTrue(ability.isTrigger() && ability.getHostCard().getName().equals(BILBO)
                            && !ability.usesTargeting());
                    assertTrue(ComputerUtil.playStack(ability, actor, game));
                }
            }

            @Override public boolean confirmTrigger(WrappedAbility ability) {
                assertEquals(ability.getHostCard().getName(), BILBO);
                return !decline;
            }

            @Override public boolean confirmAction(SpellAbility ability, PlayerActionConfirmMode mode,
                    String message, List<String> options, Card shown, Map<String, Object> params) {
                return true;
            }

            @Override public <T extends GameEntity> T chooseSingleEntityForEffect(FCollectionView<T> options,
                    DelayedReveal reveal, SpellAbility ability, String title, boolean optional,
                    Player targeted, Map<String, Object> params) {
                return options.stream().filter(option -> option.getId() == card.getId()).findFirst().orElse(null);
            }

            @Override public boolean playSaFromPlayEffect(SpellAbility cast) {
                assertTrue(cast.isSpell() && cast.getHostCard().getId() == card.getId());
                if (adventure) {
                    assertEquals(cast.getCardState().getName(), ADVENTURE);
                    assertTrue(cast.canTarget(victim));
                    cast.getTargets().add(victim);
                } else if (name.equals("Lightning Bolt")) {
                    assertTrue(cast.canTarget(opponent));
                    cast.getTargets().add(opponent);
                }
                return ComputerUtil.playStack(cast, actor, game);
            }

            @Override public ReplacementEffect chooseSingleReplacementEffect(List<ReplacementEffect> effects) {
                if (!adventure || effects.size() == 1) return effects.get(0);
                boolean wantAdventure = !window.has("bilbo_replacement");
                return effects.stream()
                        .filter(effect -> "Adventure".equals(effect.getParam("Description")) == wantAdventure)
                        .findFirst().orElseThrow();
            }
        });
        game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS, actor, 1);
        var combat = new Combat(actor);
        game.getPhaseHandler().setCombat(combat);
        combat.addAttacker(bilbo, opponent);
        bilbo.tap(true, null, null);
        game.getTriggerHandler().resetActiveTriggers();
        CombatUtil.checkDeclaredAttacker(game, bilbo, combat, true);
        settle(game);
        assertTrue(game.getStack().peekAbility().isTrigger());
        var trace = new JsonObject();
        trace.add("declared", state(game, opponent, bilbo, card, victim, land));
        resolve(game);
        if (!game.getStack().isEmpty()) {
            var cast = game.getStack().peekAbility();
            assertTrue(cast.isSpell() && cast.getHostCard().getId() == card.getId());
            trace.add("cast", state(game, opponent, bilbo, card, victim, land));
            if (counter) {
                var spell = answer.getFirstSpellAbility();
                spell.setActivatingPlayer(opponent);
                game.getPhaseHandler().setPriority(opponent);
                assertTrue(ComputerUtil.handlePlayingSpellAbility(opponent, spell, selected -> {
                    assertTrue(selected.canTargetSpellAbility(cast));
                    selected.getTargets().add(cast);
                }));
            }
            resolve(game);
        }
        trace.add("final", state(game, opponent, bilbo, card, victim, land));
        Files.writeString(Path.of(System.getProperty("magicai.bilbo.output"),
                window.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json")), JSON.toJson(trace));
    }
}
