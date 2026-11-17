package org.mage.test.magicai;
import com.google.gson.*;
import java.nio.file.*;
import mage.game.permanent.Permanent;
import org.junit.Test;
/** Actual original execution; exported checkpoint is a bounded companion comparison. */
public class MagicAiM06BelenonTest extends org.mage.test.cards.battle.BattleDuelTest {
 @Override @Test public void testDefeated() {
  super.testDefeated();
  JsonObject result=new JsonObject();
  for(Permanent p:currentGame.getBattlefield().getAllActivePermanents(playerA.getId())) {
   if(p.getName().equals("Belenon War Anthem")) { result.addProperty("anthem_white",p.getColor(currentGame).isWhite());result.addProperty("anthem_enchantment",p.isEnchantment(currentGame)); }
   if(p.getName().equals("Knight Token")) {result.addProperty("power",p.getPower().getValue());result.addProperty("toughness",p.getToughness().getValue());}
  }
  try { Path out=Paths.get(System.getProperty("magicai.output"));Files.createDirectories(out);Files.write(out.resolve("belenon.json"),new Gson().toJson(result).getBytes(java.nio.charset.StandardCharsets.UTF_8),StandardOpenOption.CREATE_NEW); } catch(Exception e) {throw new AssertionError(e);}
 }
}
