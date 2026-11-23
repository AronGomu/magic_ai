package forge.ai.simulation;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.ability.ApiType;
import forge.game.ability.effects.CharmEffect;
import forge.game.card.Card;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.AbilitySub;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.function.Consumer;

import static org.testng.Assert.*;

public final class MagicAiDrownInTheLochTest extends AITest {
    private static final Gson JSON = new Gson();
    private static final String DROWN = "Drown in the Loch";
    private static final String CRYPT = "Tormod's Crypt";

    @DataProvider
    public Object[][] windows() throws Exception {
        var input = Path.of(System.getProperty("magicai.drown.input"));
        var rows = new ArrayList<Object[]>();
        JsonParser.parseString(Files.readString(input)).getAsJsonArray().forEach(window -> {
            for (int seat = 0; seat < 2; seat++) rows.add(new Object[]{window.getAsJsonObject(), seat});
        });
        return rows.toArray(Object[][]::new);
    }

    private void addPermanents(JsonObject row, String key, Player owner) {
        if (row.has(key)) row.getAsJsonArray(key).forEach(card -> addCard(card.getAsString(), owner));
    }

    private static void settle(Game game) {
        game.getAction().checkStateEffects(false, new HashSet<>());
        game.getStack().addAllTriggeredAbilitiesToStack();
    }

    private static void resolve(Game game) {
        game.getStack().resolveStack();
        settle(game);
    }

    private static SpellAbility play(Game game, Player caster, SpellAbility ability, Consumer<SpellAbility> announce) {
        game.getPhaseHandler().setPriority(caster);
        ability.setActivatingPlayer(caster);
        assertTrue(ability.canPlay(), ability.toString());
        assertTrue(ComputerUtil.handlePlayingSpellAbility(caster, ability, announce));
        settle(game);
        var stacked = game.getStack().peekAbility();
        assertEquals(stacked.getHostCard().getId(), ability.getHostCard().getId());
        return stacked;
    }

    private static List<Integer> graveyardSizes(List<Player> players) {
        return players.stream().map(p -> p.getCardsIn(ZoneType.Graveyard).size()).toList();
    }

    private static JsonObject finalState(Game game, List<Player> players) {
        var state = new JsonObject();
        for (var zone : List.of(ZoneType.Battlefield, ZoneType.Graveyard, ZoneType.Exile)) {
            state.add(zone.name().toLowerCase(Locale.ROOT), JSON.toJsonTree(players.stream()
                    .map(p -> game.getCardsIn(zone).stream().filter(c -> c.getOwner() == p)
                            .map(Card::getName).sorted().toList()).toList()));
        }
        state.add("life", JSON.toJsonTree(players.stream().map(Player::getLife).toList()));
        state.addProperty("stack_size", game.getStack().size());
        return state;
    }

    @Test(dataProvider = "windows")
    public void drown(JsonObject row, int seat) throws Exception {
        var game = initAndCreateGame();
        var caster = game.getRegisteredPlayers().get(seat);
        var opponent = game.getRegisteredPlayers().get(1 - seat);
        var players = List.of(caster, opponent);
        var result = new JsonObject();
        int mode = row.has("mode") ? row.get("mode").getAsInt() : -1;
        game.getPhaseHandler().devModeSet(PhaseType.MAIN1, opponent);
        players.forEach(p -> p.setLife(20, null));
        caster.dangerouslySetController(new PlayerControllerAi(game, caster, caster.getLobbyPlayer()) {
            @Override public List<AbilitySub> chooseModeForAbility(SpellAbility source,
                    List<AbilitySub> possible, int min, int max, boolean repeat) {
                assertEquals(source.getHostCard().getName(), DROWN);
                assertEquals(min, 1);
                assertEquals(max, 1);
                var choice = source.getAdditionalAbilityList("Choices").get(mode);
                assertTrue(possible.contains(choice));
                return new ArrayList<>(List.of(choice));
            }
        });

        var source = addCardToZone(DROWN, caster, ZoneType.Hand);
        var island = addCard("Island", caster);
        var swamp = addCard("Swamp", caster);
        addCardToZone("Brainstorm", opponent, ZoneType.Hand);
        addCardToZone("Island", caster, ZoneType.Library);
        addCardToZone("Swamp", opponent, ZoneType.Library);
        addPermanents(row, "caster_permanents", caster);
        addPermanents(row, "opponent_permanents", opponent);
        for (int i = 0; i < players.size(); i++) {
            int cards = row.getAsJsonArray("graveyards").get(i).getAsInt();
            for (int j = 0; j < cards; j++) addCardToZone(j % 2 == 0 ? "Forest" : "Ponder", players.get(i), ZoneType.Graveyard);
        }
        Card lead = row.has("lead") ? addCardToZone(row.get("lead").getAsString(), opponent, ZoneType.Hand) : null;
        int x = row.has("x") ? row.get("x").getAsInt() : 0;
        var leadMana = new ArrayList<Card>();
        if (lead != null) for (int i = 0; i < Math.max(x, 1); i++) leadMana.add(addCard("Mountain", opponent));
        settle(game);
        SpellAbility leadSpell = lead == null ? null : play(game, opponent, lead.getFirstSpellAbility(), spell -> {
            if (x > 0) {
                spell.setXManaCostPaid(x);
            } else {
                assertTrue(spell.canTarget(caster));
                spell.getTargets().add(caster);
            }
        });

        game.getPhaseHandler().setPriority(caster);
        var printed = source.getFirstSpellAbility();
        printed.setActivatingPlayer(caster);
        var choices = printed.getAdditionalAbilityList("Choices");
        choices.forEach(choice -> choice.setActivatingPlayer(caster));
        var modes = CharmEffect.makePossibleOptions(printed).stream().map(choices::indexOf).toList();
        assertEquals(choices.size(), 2);
        var candidates = new ArrayList<List<String>>();
        var spells = new ArrayList<String>();
        for (var instance : game.getStack()) {
            var item = instance.getSpellAbility();
            if (choices.get(0).canTargetSpellAbility(item)) spells.add(item.getHostCard().getName());
        }
        spells.sort(String::compareTo);
        candidates.add(spells);
        var creatures = choices.get(1);
        candidates.add(creatures.getTargetRestrictions().getAllCandidates(creatures)
                .stream().map(target -> target.getName()).sorted().toList());

        var initial = new JsonObject();
        initial.add("modes", JSON.toJsonTree(modes));
        initial.add("candidates", JSON.toJsonTree(candidates));
        initial.addProperty("mana_value", source.getCMC());
        if (leadSpell != null) initial.addProperty("lead_value", leadSpell.getHostCard().getCMC());
        result.add("initial", initial);

        if (mode >= 0) {
            String targetName = row.get("target").getAsString();
            assertTrue(modes.contains(mode));
            var stacked = play(game, caster, printed, announce -> {
                var chosen = announce.getSubAbility();
                if (mode == 0) {
                    assertNotNull(leadSpell);
                    assertEquals(leadSpell.getHostCard().getName(), targetName);
                    assertTrue(chosen.canTargetSpellAbility(leadSpell));
                    chosen.getTargets().add(leadSpell);
                } else {
                    var target = game.getCardsIn(ZoneType.Battlefield).stream()
                            .filter(card -> card.getName().equals(targetName)).findFirst().orElseThrow();
                    assertTrue(chosen.canTarget(target));
                    chosen.getTargets().add(target);
                }
            });
            assertTrue(island.isTapped() && swamp.isTapped());
            var selected = stacked.getSubAbility().getTargets();
            assertEquals(selected.size(), 1);
            String name = mode == 0 ? selected.getFirstTargetedSpell().getHostCard().getName()
                    : selected.getFirstTargetedCard().getName();
            var cast = new JsonObject();
            cast.addProperty("mode", stacked.getSubAbility().getApi() == ApiType.Counter ? 0 : 1);
            cast.add("targets", JSON.toJsonTree(List.of(name)));
            cast.addProperty("mana_paid", stacked.getPayingMana().size());
            cast.addProperty("stack_size", game.getStack().size());
            result.add("cast", cast);

            if (row.has("crypt_response")) {
                var crypt = opponent.getCardsIn(ZoneType.Battlefield).stream()
                        .filter(card -> card.getName().equals(CRYPT)).findFirst().orElseThrow();
                var activate = crypt.getSpellAbilities().stream().filter(sa -> sa.getApi() == ApiType.ChangeZoneAll)
                        .findFirst().orElseThrow();
                var stackedCrypt = play(game, opponent, activate, announce -> {
                    assertTrue(announce.canTarget(opponent));
                    announce.getTargets().add(opponent);
                });
                assertFalse(stackedCrypt.isSpell());
                assertTrue(game.getCardState(crypt).isInZone(ZoneType.Graveyard));
                resolve(game);
                assertTrue(game.getCardState(crypt).isInZone(ZoneType.Exile));
            }

            assertSame(game.getStack().peekAbility(), stacked);
            var before = new JsonObject();
            before.add("graveyard_sizes", JSON.toJsonTree(graveyardSizes(players)));
            before.addProperty("stack_size", game.getStack().size());
            result.add("before_resolution", before);
            resolve(game);
            assertTrue(game.getCardState(source).isInZone(ZoneType.Graveyard));
        }
        while (!game.getStack().isEmpty()) resolve(game);
        result.add("final", finalState(game, players));
        var filename = row.get("name").getAsString() + (seat == 0 ? "-One.json" : "-Two.json");
        Files.writeString(Path.of(System.getProperty("magicai.drown.output"), filename), JSON.toJson(result));
    }
}
