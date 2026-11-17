package forge.ai.simulation;

import com.google.gson.*;
import com.google.common.collect.HashMultiset;
import forge.ai.AITest;
import forge.ai.ComputerUtil;
import forge.game.Game;
import forge.game.card.*;
import forge.game.player.Player;
import forge.game.phase.PhaseType;
import forge.game.spellability.SpellAbility;
import forge.game.zone.ZoneType;
import org.testng.annotations.Test;
import java.nio.file.*;
import java.util.*;
import static org.testng.Assert.*;

/** Authored paid casts with real stock cards. Initial counters are explicit
 * battlefield setup, never a creature/artifact substitute for a planeswalker/Siege. */
public class MagicAiM03DamageDomainsTest extends AITest {
    private Game game; private Player one, two;
    private final Map<String,Card> cards = new LinkedHashMap<>();
    private final JsonArray rows = new JsonArray();
    private String seat(Player p) { assertTrue(p==one||p==two); return p==one?"One":"Two"; }
    private void settle() { game.getAction().checkStateEffects(false,new HashSet<>()); game.getStack().addAllTriggeredAbilitiesToStack(); }
    private Card put(String name,Player owner,ZoneType zone) { Card c=addCardToZone(name,owner,zone); cards.put(name,c); return c; }
    private JsonObject snapshot(String label) {
        JsonObject row=new JsonObject(); row.addProperty("label",label); JsonArray battlefield=new JsonArray();
        for(Card c:game.getCardsIn(ZoneType.Battlefield)) {
            JsonObject p=new JsonObject(); p.addProperty("name",c.getName()); p.addProperty("owner",seat(c.getOwner()));p.addProperty("controller",seat(c.getController()));
            p.addProperty("protector",c.getProtectingPlayer()==null?"none":seat(c.getProtectingPlayer()));
            p.addProperty("defense",c.getCounters(CounterEnumType.DEFENSE));p.addProperty("loyalty",c.getCounters(CounterEnumType.LOYALTY));
            p.addProperty("damage",c.getDamage());p.addProperty("power",c.getNetPower());p.addProperty("toughness",c.getNetToughness());battlefield.add(p);
        }
        row.add("battlefield",battlefield);JsonArray stack=new JsonArray();
        for(forge.game.spellability.SpellAbilityStackInstance item:game.getStack()){JsonObject s=new JsonObject();s.addProperty("name",item.getSpellAbility().getHostCard().getName());stack.add(s);}row.add("stack",stack);
        JsonObject candidates=new JsonObject();
        for(String name:Arrays.asList("Lightning Bolt","Unholy Heat")) {
            SpellAbility source=cards.get(name).getFirstSpellAbility().copy();source.setActivatingPlayer(one);source.clearTargets();List<String> valid=new ArrayList<>();
            for(Player p:Arrays.asList(one,two))if(source.canTarget(p))valid.add("Player:"+seat(p));
            for(Card c:game.getCardsIn(ZoneType.Battlefield))if(source.canTarget(c))valid.add(c.getName());Collections.sort(valid);candidates.add(name,new Gson().toJsonTree(valid));
        }
        row.add("candidates",candidates);return row;
    }
    private void cast(String name,String target,Card land) {
        SpellAbility mana=land.getManaAbilities().get(0);mana.setActivatingPlayer(one);assertTrue(ComputerUtil.playNoStack(one,mana,game,false));
        SpellAbility source=cards.get(name).getFirstSpellAbility();source.setActivatingPlayer(one);
        assertTrue(ComputerUtil.handlePlayingSpellAbility(one,source,playing->{playing.clearTargets();assertTrue(playing.canTarget(cards.get(target)));playing.getTargets().add(cards.get(target));assertTrue(game.getStack().hasLegalTargeting(playing));}));
        cards.put(name,game.getStack().peekAbility().getHostCard());settle();
    }
    @Test public void runScenario() throws Exception {
        game=initAndCreateGame();one=game.getPlayers().get(0);two=game.getPlayers().get(1);game.getPhaseHandler().devModeSet(PhaseType.MAIN1,one);
        one.setLife(20,null);two.setLife(20,null);
        Card first=addCardToZone("Mountain",one,ZoneType.Battlefield),second=addCardToZone("Mountain",one,ZoneType.Battlefield);addCardToZone("Mountain",one,ZoneType.Battlefield);
        put("Unholy Heat",one,ZoneType.Hand);put("Lightning Bolt",one,ZoneType.Hand);
        Card walker=put("Jace Beleren",two,ZoneType.Battlefield),battle=put("Invasion of Belenon",one,ZoneType.Battlefield);put("Grizzly Bears",two,ZoneType.Battlefield);
        assertTrue(walker.isPlaneswalker());assertFalse(walker.isCreature());assertEquals(walker.getBaseLoyalty(),"3");
        assertTrue(battle.isBattle());assertTrue(battle.getType().hasSubtype("Siege"));
        com.google.common.collect.Multiset<forge.game.card.CounterType> loyalty=HashMultiset.create(),defense=HashMultiset.create();
        loyalty.add(CounterEnumType.LOYALTY,3);defense.add(CounterEnumType.DEFENSE,5);walker.setCounters(loyalty);battle.setCounters(defense);battle.setProtectingPlayer(two);settle();
        rows.add(snapshot("initial"));
        cast("Unholy Heat","Jace Beleren",first);rows.add(snapshot("heat_stack"));game.getStack().resolveStack();settle();rows.add(snapshot("heat_resolved"));
        cast("Lightning Bolt","Invasion of Belenon",second);rows.add(snapshot("bolt_stack"));game.getStack().resolveStack();settle();rows.add(snapshot("bolt_resolved"));
        assertEquals(walker.getCounters(CounterEnumType.LOYALTY),1);assertEquals(battle.getCounters(CounterEnumType.DEFENSE),2);
        JsonObject result=new JsonObject();result.addProperty("name","authoredDamageDomains");result.add("checkpoints",rows);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.writeString(out.resolve("authoredDamageDomains.json"),new GsonBuilder().setPrettyPrinting().create().toJson(result),StandardOpenOption.CREATE_NEW);
    }
}
