package org.mage.test.magicai;
import com.google.gson.*;
import mage.constants.*;
import mage.counters.CounterType;
import mage.game.permanent.Permanent;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

/** Bounded companion to pinned GideonTest.testGideonJuraNoPrevention.
 * Priority callbacks capture actual native intermediate state, not expected values. */
public class MagicAiM05Test extends CardTestPlayerBase {
    private final Map<String,JsonObject> points=new LinkedHashMap<>();
    private static class TracePlayer extends TestPlayer {
        final MagicAiM05Test trace;
        TracePlayer(String n, RangeOfInfluence r, MagicAiM05Test t){super(new org.mage.test.player.TestComputerPlayer(n,r));trace=t;}
        TracePlayer(TracePlayer o){super(o);trace=o.trace;}
        @Override public TestPlayer copy(){return new TracePlayer(this);}
        @Override public boolean priority(mage.game.Game g){trace.capture(g);return super.priority(g);}
    }
    @Override protected TestPlayer createNewPlayer(String n,RangeOfInfluence r){return new TracePlayer(n,r,this);}
    private void capture(mage.game.Game g){
        if(!g.getStack().isEmpty())return;
        for(Permanent p:g.getBattlefield().getAllActivePermanents())if(p.getName().equals("Gideon Jura")){
            boolean creature=p.isCreature(g);int damage=p.getDamage();
            String key=!creature?"initial":damage>0?"damaged":"animated";
            if(points.containsKey(key))return;
            JsonObject v=new JsonObject();v.addProperty("creature",creature);v.addProperty("damage",damage);v.addProperty("loyalty",p.getCounters(g).getCount(CounterType.LOYALTY));v.addProperty("power",p.getPower().getValue());v.addProperty("toughness",p.getToughness().getValue());points.put(key,v);
        }
    }
    private void scenario(boolean bypass)throws Exception {
        addCard(Zone.BATTLEFIELD,playerA,"Mountain");addCard(Zone.BATTLEFIELD,playerA,"Gideon Jura");
        if(bypass)addCard(Zone.BATTLEFIELD,playerA,"Leyline of Punishment");
        addCard(Zone.HAND,playerA,"Lightning Bolt");
        setStrictChooseMode(true);activateAbility(1,PhaseStep.PRECOMBAT_MAIN,playerA,"0:");
        castSpell(1,PhaseStep.POSTCOMBAT_MAIN,playerA,"Lightning Bolt","Gideon Jura");
        setStopAt(1,PhaseStep.END_TURN);execute();capture(currentGame);
        assertType("Gideon Jura",CardType.CREATURE,true);assertDamageReceived(playerA,"Gideon Jura",bypass?3:0);assertCounterCount(playerA,"Gideon Jura",CounterType.LOYALTY,bypass?3:6);
        Permanent p=getPermanent("Gideon Jura",playerA);JsonObject end=new JsonObject();end.addProperty("creature",p.isCreature(currentGame));end.addProperty("damage",p.getDamage());end.addProperty("loyalty",p.getCounters(currentGame).getCount(CounterType.LOYALTY));end.addProperty("power",p.getPower().getValue());end.addProperty("toughness",p.getToughness().getValue());points.put("afterBolt",end);
        Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve(bypass?"bypass.json":"prevent.json"),new GsonBuilder().setPrettyPrinting().create().toJson(points).getBytes(StandardCharsets.UTF_8));
    }
    @Test public void bypass()throws Exception{scenario(true);}
    @Test public void prevent()throws Exception{scenario(false);}
}
