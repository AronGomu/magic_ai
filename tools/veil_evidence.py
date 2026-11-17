"""Shared Veil evidence inventory; no native execution or acceptance shortcuts."""
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
CLASS='MagicAiVeilTest'
CLASSES={
'forge':[
'forge.ai.simulation.MagicAiVeilTest','forge.game.ability.effects.DrawEffect','forge.game.ability.effects.CounterEffect','forge.game.ability.effects.PumpEffect','forge.game.ability.effects.EffectEffect','forge.game.replacement.ReplacementHandler','forge.game.spellability.TargetRestrictions','forge.game.phase.PhaseHandler'],
'xmage':[
'org.mage.test.magicai.MagicAiVeilTest','org.mage.test.magicai.MagicAiVeilTest$Scripted','mage.cards.v.VeilOfSummerCondition','mage.watchers.Watchers','mage.game.GameState','mage.abilities.effects.common.DrawCardSourceControllerEffect','mage.abilities.effects.common.continuous.GainAbilityControllerEffect','mage.cards.v.VeilOfSummer','mage.cards.v.VeilOfSummerWatcher','mage.cards.v.VeilOfSummerEffect','mage.abilities.effects.common.CantBeCounteredControlledEffect','mage.abilities.effects.common.continuous.GainAbilityControlledEffect','mage.target.TargetImpl','mage.game.stack.Spell','mage.game.turn.CleanupStep','mage.game.turn.UntapStep']}
TOOLS=['tools/run_veil_native.py','tools/run_m02_native.py','tools/prepare_r01_native.py','tools/compare_damage_scenarios.py','tools/veil_evidence.py']
def compiled(base,engine):
    out={}
    for cls in CLASSES[engine]:
        module=('forge-gui-desktop' if cls.startswith('forge.ai.') else 'forge-game') if engine=='forge' else ('Mage.Tests' if cls.startswith('org.mage.') else ('Mage.Sets' if cls.startswith('mage.cards.') else 'Mage'))
        kind='test-classes' if ('.'+CLASS) in cls else 'classes'
        p=base/engine/module/'target'/kind/Path(cls.replace('.','/')+'.class')
        if not p.is_file():raise ValueError('missing compiled '+str(p))
        out[cls]=dict(path=str(p.relative_to(base/engine)),sha256=sha(p))
    return out
def tooling():return {p:sha(ROOT/p) for p in TOOLS}
