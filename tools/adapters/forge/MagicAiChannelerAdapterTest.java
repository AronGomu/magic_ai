package forge.ai.simulation;
import com.google.gson.*;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.ai.PlayerControllerAi;
import forge.game.Game;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.phase.PhaseType;
import forge.game.player.Player;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.DataProvider;
import org.testng.annotations.Test;
import org.apache.commons.lang3.tuple.ImmutablePair;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Exact-input Channeler bridge: original cast triggers, surveil, static effects and combat constraints. */
public class MagicAiChannelerAdapterTest extends AITest {
    @DataProvider(name="cases")
    public Object[][] cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).toArray(Object[][]::new);
        }
    }
    private JsonObject projection(Game game,Player one,Player two) {
        JsonArray players=new JsonArray();players.add(normalize(one));players.add(normalize(two));
        JsonArray sizes=new JsonArray();sizes.add(one.getCardsIn(ZoneType.Library).size());sizes.add(two.getCardsIn(ZoneType.Library).size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    @Test(dataProvider="cases")
    public void runScenario(Path input) throws Exception {
        JsonObject scenario=JsonParser.parseString(Files.readString(input)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("channelerMustAttack","3c876bc50de91d38b82c2eb83626f9dafbab8405391db213b23aaa7d20e04e8b");
        hashes.put("channelerStifled","daca0e0aa87ccfb5d0c5c3a77ce2bfc42769ac509386c5bf54e7f415acdcb4fe");
        hashes.put("channelerSurveilDelirium","ffb76936b38a91684324ffa12e8f3337f097335e8d093a5273a7c3d2d7b434b7");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean attack=name.equals("channelerMustAttack"),counter=name.equals("channelerStifled");
        Game game=initAndCreateGame();Player one=game.getPlayers().get(0),two=game.getPlayers().get(1);
        one.setLife(20,null);two.setLife(20,null);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        Map<Integer,Card> objects=new HashMap<>();int id=1;
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();Player owner=object.get("owner").getAsString().equals("One")?one:two;
            Card card=addCardToZone(object.get("card").getAsString(),owner,ZoneType.valueOf(object.get("zone").getAsString()));
            card.setSickness(false);objects.put(id++,card);
        }
        game.getAction().checkStateEffects(false,new HashSet<>());
        JsonObject result;
        if(attack) {
            game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_ATTACKERS,one);
            forge.game.combat.Combat combat=new forge.game.combat.Combat(one);game.getPhaseHandler().setCombat(combat);
            Card channeler=objects.get(1),bear=objects.get(2);
            JsonObject legality=new JsonObject();JsonArray candidates=new JsonArray(),required=new JsonArray(),pairs=new JsonArray();
            if(forge.game.combat.CombatUtil.canAttack(channeler,two))candidates.add(channeler.getName());
            // With exactly one eligible creature, rejecting the empty declaration
            // proves that creature is required by the original attack constraints.
            assertEquals(candidates.size(),1);
            if(!forge.game.combat.CombatUtil.validateAttackers(combat))required.add(channeler.getName());
            combat.addAttacker(channeler,two);assertTrue(forge.game.combat.CombatUtil.validateAttackers(combat));channeler.setTapped(true);
            game.getPhaseHandler().devModeSet(PhaseType.COMBAT_DECLARE_BLOCKERS,one);
            if(forge.game.combat.CombatUtil.canBlock(channeler,bear,combat)) {
                JsonObject pair=new JsonObject();pair.addProperty("blocker",bear.getName());pair.addProperty("attacker",channeler.getName());pairs.add(pair);
            }
            legality.add("candidates",candidates);legality.add("required",required);legality.add("legal_pairs",pairs);
            result=projection(game,one,two);result.add("combat",legality);
        } else {
            final JsonObject[] request={null};
            one.dangerouslySetController(new PlayerControllerAi(game,one,one.getLobbyPlayer()) {
                @Override public ImmutablePair<CardCollection,CardCollection> arrangeForSurveil(CardCollection top) {
                    assertNull(request[0]);assertFalse(counter);assertEquals(top.size(),1);assertEquals(top.get(0).getName(),"Grizzly Bears");
                    request[0]=new JsonObject();request[0].addProperty("actor","One");JsonArray cards=new JsonArray();for(Card c:top)cards.add(c.getName());request[0].add("cards",cards);
                    return new ImmutablePair<>(new CardCollection(),new CardCollection(top));
                }
            });
            SpellAbility mana=objects.get(2).getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
            SpellAbility bolt=objects.get(3).getFirstSpellAbility();bolt.setActivatingPlayer(one);
            assertTrue(ComputerUtil.handlePlayingSpellAbility(one,bolt,playing->{playing.resetTargets();playing.getTargets().add(two);}));
            game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
            assertEquals(game.getStack().size(),2);assertNull(request[0]);JsonObject afterCast=projection(game,one,two);
            if(counter) {
                SpellAbility target=game.getStack().peekAbility();
                SpellAbility blue=objects.get(4).getManaAbilities().get(0);blue.setActivatingPlayer(two);assertTrue(ComputerUtil.playNoStack(two,blue,game,false));
                SpellAbility stifle=objects.get(5).getFirstSpellAbility();stifle.setActivatingPlayer(two);
                assertTrue(ComputerUtil.handlePlayingSpellAbility(two,stifle,playing->{playing.resetTargets();playing.getTargets().add(target);}));
            }
            // Resolve just Surveil or Stifle, preserving the original Bolt below it.
            game.getStack().resolveStack();game.getAction().checkStateEffects(false,new HashSet<>());game.getStack().addAllTriggeredAbilitiesToStack();
            assertEquals(game.getStack().size(),1);JsonObject afterTrigger=projection(game,one,two);
            if(counter)assertNull(request[0]);else assertNotNull(request[0]);
            GameSimulator.resolveStack(game,two);
            result=projection(game,one,two);result.add("after_cast",afterCast);result.add("after_trigger",afterTrigger);
            result.add("surveil_request",request[0]==null?JsonNull.INSTANCE:request[0]);
        }
        result.addProperty("scenario",name);
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.writeString(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result));
    }
    private JsonObject normalize(Player player) {
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getCardsIn(ZoneType.Hand))hand.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Graveyard))graveyard.add(card.getName());
        for(Card card:player.getCardsIn(ZoneType.Battlefield)) {
            battlefield.add(card.getName()+"|"+card.isTapped());
            if(card.isCreature())creatures.add(card.getName()+"|"+card.getNetPower()+"|"+card.getNetToughness()+"|"+card.getDamage());
        }
        Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);Collections.sort(creatures);
        Gson gson=new Gson();JsonObject result=new JsonObject();result.addProperty("life",player.getLife());
        result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));return result;
    }
}
