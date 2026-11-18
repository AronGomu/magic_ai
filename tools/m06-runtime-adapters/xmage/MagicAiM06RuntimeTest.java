package org.mage.test.magicai;
import com.google.gson.*;
import mage.abilities.keyword.FlyingAbility;
import mage.constants.*;
import mage.game.Game;
import mage.game.permanent.Permanent;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.junit.runners.Parameterized;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
import java.nio.file.*;
import java.util.*;
import static org.junit.Assert.*;
/** Real paid casts, resolution boundaries and actual cleanup; no injected effects. */
@RunWith(Parameterized.class)
public class MagicAiM06RuntimeTest extends CardTestPlayerBase {
 private final boolean second;private final JsonArray trace=new JsonArray();
 public MagicAiM06RuntimeTest(boolean second){this.second=second;}
 @Parameterized.Parameters(name="seatTwo={0}") public static Collection<Object[]> cases(){return Arrays.asList(new Object[][]{{false},{true}});}
 private void checkpoint(Game game,TestPlayer caster,int index){
  Permanent bear=game.getBattlefield().getAllActivePermanents(caster.getId()).stream().filter(p->p.getName().equals("Runeclaw Bear")).findFirst().orElseThrow(()->new AssertionError("lost original bear identity"));
  JsonObject row=new JsonObject();row.addProperty("checkpoint",index);row.addProperty("power",bear.getPower().getValue());row.addProperty("toughness",bear.getToughness().getValue());row.addProperty("blue",bear.getColor(game).isBlue());row.addProperty("green",bear.getColor(game).isGreen());row.addProperty("flying",bear.getAbilities().contains(FlyingAbility.getInstance()));row.addProperty("frog",bear.getSubtype(game).contains(SubType.FROG));row.addProperty("creature",bear.isCreature(game));row.addProperty("tapped_islands",game.getBattlefield().getAllActivePermanents(caster.getId()).stream().filter(p->p.getName().equals("Island")&&p.isTapped()).count());row.addProperty("controller",second?"Two":"One");row.addProperty("stack_size",game.getStack().size());trace.add(row);
 }
 @Test public void paidEffectsAcrossCleanup() throws Exception {
  TestPlayer caster=second?playerB:playerA;
  addCard(Zone.BATTLEFIELD,caster,"Runeclaw Bear");addCard(Zone.BATTLEFIELD,caster,"Island",4);addCard(Zone.HAND,caster,"Jump",2);addCard(Zone.HAND,caster,"Turn to Frog");
  runCode("initial",1,PhaseStep.PRECOMBAT_MAIN,caster,(info,player,game)->checkpoint(game,caster,0));
  castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,"Jump","Runeclaw Bear");waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,caster,true);
  runCode("after first Jump",1,PhaseStep.PRECOMBAT_MAIN,caster,(info,player,game)->checkpoint(game,caster,1));
  castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,"Turn to Frog","Runeclaw Bear");waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,caster,true);
  runCode("after Frog",1,PhaseStep.PRECOMBAT_MAIN,caster,(info,player,game)->checkpoint(game,caster,2));
  castSpell(1,PhaseStep.PRECOMBAT_MAIN,caster,"Jump","Runeclaw Bear");waitStackResolved(1,PhaseStep.PRECOMBAT_MAIN,caster,true);
  runCode("after later Jump",1,PhaseStep.PRECOMBAT_MAIN,caster,(info,player,game)->checkpoint(game,caster,3));
  runCode("after cleanup",2,PhaseStep.PRECOMBAT_MAIN,playerB,(info,player,game)->checkpoint(game,caster,4));
  setStrictChooseMode(true);setStopAt(2,PhaseStep.BEGIN_COMBAT);execute();assertEquals(5,trace.size());
  Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve("trace-"+(second?"Two":"One")+".json"),new GsonBuilder().setPrettyPrinting().create().toJson(trace).getBytes(java.nio.charset.StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW);
 }
}
