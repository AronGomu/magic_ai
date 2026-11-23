package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.GameActionUtil;
import forge.game.GameEntity;
import forge.game.card.Card;
import forge.game.card.CardCollectionView;
import forge.game.card.CardView;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerView;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import forge.util.collect.FCollectionView;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Map;

import static org.testng.Assert.*;

public class MagicAiOnceUponATimeTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String CARD = "Once Upon a Time";
    private static final String PRIOR = "Tormod's Crypt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var rows = new ArrayList<Object[]>();
        var fixture = Path.of(System.getProperty("magicai.once.input"));
        JsonParser.parseString(Files.readString(fixture)).getAsJsonArray().forEach(window -> {
            rows.add(new Object[] {window.getAsJsonObject(), 0});
            rows.add(new Object[] {window.getAsJsonObject(), 1});
        });
        return rows.toArray(Object[][]::new);
    }

    private static List<String> names(Iterable<Card> cards) {
        var result = new ArrayList<String>();
        for (var card : cards) result.add(card.getName());
        return result;
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
    }

    private static void play(Player caster, SpellAbility spell) {
        spell.setActivatingPlayer(caster);
        assertTrue(spell.canPlay());
        assertFalse(spell.usesTargeting());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, spell, announce -> {}));
    }

    @Test(dataProvider = "windows")
    public void onceUponATime(JsonObject input, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        caster.setLife(20, null);
        opponent.setLife(20, null);
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, caster);
        var spell = addCardToZone(CARD, caster, ZoneType.Hand);
        var library = new ArrayList<String>();
        input.getAsJsonArray("library").forEach(card -> {
            library.add(card.getAsString());
            addCardToZone(card.getAsString(), caster, ZoneType.Library);
        });
        addCardToZone("Forest", opponent, ZoneType.Library);
        boolean paid = input.get("paid").getAsBoolean();
        boolean priorCast = input.get("prior_cast").getAsBoolean();
        if (paid) {
            addCard("Forest", caster);
            addCard("Forest", caster);
        }
        settle(game);
        game.getPhaseHandler().setPriority(caster);
        if (priorCast) {
            var prior = addCardToZone(PRIOR, caster, ZoneType.Hand).getFirstSpellAbility();
            play(caster, prior);
            game.getStack().resolveStack();
            settle(game);
            assertEquals(names(caster.getCardsIn(ZoneType.Battlefield)).stream()
                    .filter(PRIOR::equals).count(), 1L);
            game.getPhaseHandler().setPriority(caster);
        }

        var looked = new ArrayList<String>();
        var candidates = new ArrayList<String>();
        var revealed = new ArrayList<String>();
        var selected = input.get("keep").isJsonNull() ? List.<String>of()
                : List.of(library.get(input.get("keep").getAsInt()));
        class Observer extends PlayerControllerAi {
            private final Player viewer;
            Observer(Player viewer) {
                super(game, viewer, viewer.getLobbyPlayer());
                this.viewer = viewer;
            }

            @Override public <T extends GameEntity> List<T> chooseEntitiesForEffect(
                    FCollectionView<T> options, int min, int max, DelayedReveal delayed,
                    SpellAbility source, String title, Player related, Map<String, Object> params) {
                assertEquals(viewer, caster);
                assertEquals(related, caster);
                assertEquals(source.getHostCard().getId(), spell.getId());
                assertEquals(min, 0);
                assertEquals(max, 1);
                assertNotNull(delayed);
                reveal(delayed);
                for (var option : options) candidates.add(option.getName());
                return selected.isEmpty() ? Collections.emptyList() : options.stream()
                        .filter(option -> selected.contains(option.getName())).toList();
            }

            @Override public void reveal(List<CardView> cards, ZoneType zone, PlayerView owner,
                    String message, boolean suffix) {
                assertEquals(viewer, caster);
                assertEquals(zone, ZoneType.Library);
                assertEquals(owner, PlayerView.get(caster));
                assertTrue(looked.isEmpty());
                for (var card : cards) looked.add(card.getName());
            }

            @Override public void reveal(CardCollectionView cards, ZoneType zone, Player owner,
                    String message, boolean suffix) {
                assertEquals(viewer, opponent);
                assertEquals(owner, caster);
                assertEquals(zone, ZoneType.Library);
                revealed.addAll(names(cards));
            }

            @Override public CardCollectionView orderMoveToZoneList(CardCollectionView cards,
                    ZoneType destination, SpellAbility source) {
                assertFalse(destination == ZoneType.Library && CARD.equals(source.getHostCard().getName()),
                        "native controller was asked to order the bottom");
                return super.orderMoveToZoneList(cards, destination, source);
            }
        }
        caster.dangerouslySetController(new Observer(caster));
        opponent.dangerouslySetController(new Observer(opponent));

        var printed = spell.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var alternatives = GameActionUtil.getAlternativeCosts(printed, caster, true).stream()
                .filter(SpellAbility::canPlay).toList();
        assertEquals(alternatives.size(), priorCast ? 0 : 1);
        play(caster, paid ? printed : alternatives.get(0));
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), spell.getId());
        assertTrue(stacked.getHostCard().isInZone(ZoneType.Stack));
        assertEquals(caster.getCardsIn(ZoneType.Battlefield).stream().filter(Card::isTapped).count(),
                paid ? 2L : 0L);
        var cast = new JsonObject();
        cast.addProperty("mana_value", stacked.getHostCard().getCMC());
        cast.addProperty("mana_paid", stacked.getPayingMana().size());
        cast.addProperty("targets", stacked.getTargets().size());

        game.getStack().resolveStack();
        settle(game);
        int lookedCount = Math.min(5, library.size());
        assertEquals(looked, library.subList(0, lookedCount));
        assertEquals(revealed, selected);
        assertEquals(names(caster.getCardsIn(ZoneType.Hand)), selected);
        assertEquals(names(opponent.getCardsIn(ZoneType.Library)), List.of("Forest"));
        var look = new JsonObject();
        look.add("cards", JSON.toJsonTree(looked));
        look.add("candidates", JSON.toJsonTree(candidates));

        var remaining = names(caster.getCardsIn(ZoneType.Library));
        int untouched = library.size() - lookedCount;
        var finalState = new JsonObject();
        finalState.add("hand", JSON.toJsonTree(names(caster.getCardsIn(ZoneType.Hand))));
        finalState.add("revealed", JSON.toJsonTree(revealed));
        finalState.add("graveyard", JSON.toJsonTree(names(caster.getCardsIn(ZoneType.Graveyard))));
        finalState.add("unchanged_top", JSON.toJsonTree(remaining.subList(0, untouched)));
        finalState.add("bottom_order", JSON.toJsonTree(remaining.subList(untouched, remaining.size())));
        finalState.addProperty("stack_size", game.getStack().size());

        var result = new JsonObject();
        result.addProperty("alternative_available", !alternatives.isEmpty());
        result.add("cast", cast);
        result.add("look", look);
        result.add("final", finalState);
        String name = input.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.once.output"), name), result.toString());
    }
}
