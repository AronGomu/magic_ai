package org.mage.test.magicai;
import com.google.gson.*;
import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.players.Player;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;
import static org.junit.Assert.*;

/** Exact-input Channeler bridge; original trigger, delirium and forced-attack rules. */
@RunWith(Parameterized.class)
public class MagicAiChannelerAdapterTest extends CardTestPlayerBase {
    private final Path input;
    private JsonObject afterCast, afterTrigger, surveilRequest, combatProjection;
    private JsonArray candidates;
    public MagicAiChannelerAdapterTest(Path input) {this.input=input;}
    @Parameterized.Parameters(name="{0}")
    public static Collection<Object[]> cases() throws Exception {
        try(java.util.stream.Stream<Path> paths=Files.list(Paths.get(System.getProperty("magicai.scenarios")))) {
            return paths.filter(p->p.toString().endsWith(".json")).sorted().map(p->new Object[]{p}).collect(Collectors.toList());
        }
    }
    private static class TracePlayer extends org.mage.test.player.TestPlayer {
        private final MagicAiChannelerAdapterTest trace;
        TracePlayer(String name,mage.constants.RangeOfInfluence range,MagicAiChannelerAdapterTest trace) {
            super(new org.mage.test.player.TestComputerPlayer(name,range));this.trace=trace;
        }
        TracePlayer(TracePlayer other) {super(other);trace=other.trace;}
        @Override public org.mage.test.player.TestPlayer copy() {return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game game) {
            trace.capture(game);boolean result=super.priority(game);trace.capture(game);return result;
        }
        @Override public Player.SurveilResult doSurveil(int value,mage.abilities.Ability source,mage.game.Game game) {
            assertNull(trace.surveilRequest);assertEquals(1,value);
            trace.surveilRequest=new JsonObject();trace.surveilRequest.addProperty("actor",getId().equals(trace.playerA.getId())?"One":"Two");
            List<String> cards=trace.library(this,game).stream().limit(value).collect(Collectors.toList());
            trace.surveilRequest.add("cards",new Gson().toJsonTree(cards));
            return super.doSurveil(value,source,game);
        }
    }
    @Override protected org.mage.test.player.TestPlayer createNewPlayer(String name,mage.constants.RangeOfInfluence range) {
        return new TracePlayer(name,range,this);
    }
    private List<String> library(Player p,mage.game.Game game) {
        return p.getLibrary().getCards(game).stream().map(Card::getName).collect(Collectors.toList());
    }
    private JsonObject projection(mage.game.Game game) {
        Player one=game.getPlayer(playerA.getId()),two=game.getPlayer(playerB.getId());
        JsonArray players=new JsonArray();players.add(normalize(one,game));players.add(normalize(two,game));
        JsonArray sizes=new JsonArray();sizes.add(one.getLibrary().size());sizes.add(two.getLibrary().size());
        JsonObject result=new JsonObject();result.add("players",players);result.add("library_sizes",sizes);result.addProperty("stack_size",game.getStack().size());return result;
    }
    private void capture(mage.game.Game game) {
        boolean attack=input.getFileName().toString().equals("channelerMustAttack.json");
        if(attack) {
            if(candidates==null && game.getStep().getType()==PhaseStep.BEGIN_COMBAT) {
                candidates=new JsonArray();for(Permanent p:game.getPlayer(playerA.getId()).getAvailableAttackers(game))candidates.add(p.getName());
            }
            if(combatProjection==null && game.getStep().getType()==PhaseStep.DECLARE_ATTACKERS && !game.getCombat().getAttackers().isEmpty()) {
                assertNotNull(candidates);JsonArray required=new JsonArray(),pairs=new JsonArray();
                for(UUID id:game.getCombat().getCreaturesForcedToAttack().keySet())required.add(game.getPermanent(id).getName());
                for(Permanent blocker:game.getBattlefield().getAllActivePermanents(playerB.getId())) {
                    for(UUID attacker:game.getCombat().getAttackers())if(blocker.canBlock(attacker,game)) {
                        JsonObject pair=new JsonObject();pair.addProperty("blocker",blocker.getName());pair.addProperty("attacker",game.getPermanent(attacker).getName());pairs.add(pair);
                    }
                }
                combatProjection=new JsonObject();combatProjection.add("candidates",candidates);combatProjection.add("required",required);combatProjection.add("legal_pairs",pairs);
            }
        } else {
            if(afterCast==null && game.getStack().size()==2 && game.getPlayer(playerB.getId()).getHand().size()==(input.getFileName().toString().equals("channelerStifled.json")?1:0)) {
                assertNull(surveilRequest);afterCast=projection(game);
            }
            if(afterCast!=null && afterTrigger==null && game.getStack().size()==1) {
                boolean finished=surveilRequest!=null || game.getPlayer(playerB.getId()).getGraveyard().getCards(game).stream().anyMatch(c->c.getName().equals("Stifle"));
                if(finished)afterTrigger=projection(game);
            }
        }
    }
    @Test public void runScenario() throws Exception {
        JsonObject scenario=JsonParser.parseString(new String(Files.readAllBytes(input),StandardCharsets.UTF_8)).getAsJsonObject();String name=scenario.get("name").getAsString();
        Map<String,String> hashes=new HashMap<>();
        hashes.put("channelerMustAttack","3c876bc50de91d38b82c2eb83626f9dafbab8405391db213b23aaa7d20e04e8b");
        hashes.put("channelerStifled","daca0e0aa87ccfb5d0c5c3a77ce2bfc42769ac509386c5bf54e7f415acdcb4fe");
        hashes.put("channelerSurveilDelirium","ffb76936b38a91684324ffa12e8f3337f097335e8d093a5273a7c3d2d7b434b7");
        StringBuilder digest=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(input)))digest.append(String.format("%02x",b & 255));
        assertEquals(hashes.get(name),digest.toString());
        boolean attack=name.equals("channelerMustAttack"),counter=name.equals("channelerStifled");
        removeAllCardsFromLibrary(playerA);removeAllCardsFromLibrary(playerB);skipInitShuffling();
        // Current exact fixtures each have zero or one library card.
        for(JsonElement element:scenario.getAsJsonObject("setup").getAsJsonArray("objects")) {
            JsonObject object=element.getAsJsonObject();org.mage.test.player.TestPlayer owner=object.get("owner").getAsString().equals("One")?playerA:playerB;
            addCard(Zone.valueOf(object.get("zone").getAsString().toUpperCase(Locale.ROOT)),owner,object.get("card").getAsString());
        }
        if(!attack) {
            castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerA,"Lightning Bolt",playerB);
            if(counter)castSpell(1,PhaseStep.PRECOMBAT_MAIN,playerB,"Stifle","stack ability (Whenever you cast a noncreature spell");
            else addTarget(playerA,"Grizzly Bears");
        }
        // No scripted attacker: XMage's original requirement pass must force it.
        setStrictChooseMode(true);setStopAt(1,attack?PhaseStep.DECLARE_BLOCKERS:PhaseStep.BEGIN_COMBAT);execute();
        JsonObject result=projection(currentGame);result.addProperty("scenario",name);
        if(attack) {
            assertNotNull("Combat legality checkpoint missing",combatProjection);result.add("combat",combatProjection);
        } else {
            assertNotNull("Cast checkpoint missing",afterCast);assertNotNull("Trigger checkpoint missing",afterTrigger);
            if(counter)assertNull(surveilRequest);else assertNotNull(surveilRequest);
            result.add("after_cast",afterCast);result.add("after_trigger",afterTrigger);result.add("surveil_request",surveilRequest==null?JsonNull.INSTANCE:surveilRequest);
        }
        Path output=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(output);Files.write(output.resolve(input.getFileName()),new GsonBuilder().serializeNulls().setPrettyPrinting().create().toJson(result).getBytes(StandardCharsets.UTF_8));
    }
    private JsonObject normalize(Player player) {return normalize(player,currentGame);}
    private JsonObject normalize(Player player,mage.game.Game game) {
        JsonObject result=new JsonObject();
        result.addProperty("life",player.getLife());
        List<String> hand=new ArrayList<>(),graveyard=new ArrayList<>(),battlefield=new ArrayList<>(),creatures=new ArrayList<>();
        for(Card card:player.getHand().getCards(game))hand.add(card.getName());
        for(Card card:player.getGraveyard().getCards(game))graveyard.add(card.getName());
        for(Permanent permanent:game.getBattlefield().getAllActivePermanents(player.getId())) {
            battlefield.add(permanent.getName()+"|"+permanent.isTapped());
            if(permanent.isCreature(game))creatures.add(permanent.getName()+"|"+permanent.getPower().getValue()+"|"+permanent.getToughness().getValue()+"|"+permanent.getDamage());
        }
        Collections.sort(creatures);Collections.sort(hand);Collections.sort(graveyard);Collections.sort(battlefield);
        Gson gson=new Gson();result.add("hand",gson.toJsonTree(hand));result.add("graveyard",gson.toJsonTree(graveyard));result.add("battlefield",gson.toJsonTree(battlefield));result.add("creatures",gson.toJsonTree(creatures));
        return result;
    }
}
