//! Shared copiable values for entry replacements and in-place permanent copies.
use super::*;
use crate::Object;

/// Historical identities. Neither the template nor the producer needs to remain
/// on the battlefield for a copy to retain its captured values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermanentCopyProvenance {
    pub template: ObjectId,
    pub effect: PermanentCopyEffect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermanentCopyEffect {
    Entry(ReplacementId),
    Ability { source: ObjectId, ability: ObjectId },
}

/// Changes that become part of a copy's own copiable values (CR 707.9a–b).
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PermanentCopyAdditions {
    pub creature_subtypes: BTreeSet<String>,
    pub keywords: BTreeSet<Keyword>,
}

impl PermanentCopyAdditions {
    pub(crate) fn is_empty(&self) -> bool {
        self.creature_subtypes.is_empty() && self.keywords.is_empty()
    }
}

pub(super) struct CopiedPermanent {
    pub(super) name: String,
    back: bool,
    provenance: PermanentCopyProvenance,
    additions: PermanentCopyAdditions,
}

impl CopiedPermanent {
    pub(super) fn capture(state: &State, template: ObjectId, effect: PermanentCopyEffect) -> Self {
        let faces = state.object_faces(template).unwrap();
        Self {
            name: faces.effective.into(),
            back: faces.effective_back_face(),
            provenance: PermanentCopyProvenance { template, effect },
            additions: state.objects[&template].copy_additions.clone(),
        }
    }

    pub(super) fn with_additions(
        mut self,
        defs: &Definitions,
        additions: PermanentCopyAdditions,
    ) -> Self {
        // The template may be a creature due to a noncopiable animation.
        let types = defs[&self.name].card_types();
        if types.contains(&CardType::Creature) || types.contains(&CardType::Kindred) {
            self.additions
                .creature_subtypes
                .extend(additions.creature_subtypes);
        }
        self.additions.keywords.extend(additions.keywords);
        self
    }

    pub(super) fn apply(&self, object: &mut Object) {
        if object.uncopied_face.is_none() {
            object.uncopied_face = Some(object.card.clone());
        }
        object.card.clone_from(&self.name);
        object.copies_back_face = self.back;
        object.permanent_copy = Some(self.provenance);
        object.copy_additions.clone_from(&self.additions);
    }
}

pub(super) fn template(
    defs: &Definitions,
    s: &Snapshot,
    id: ObjectId,
    template_type: Option<CardType>,
) -> bool {
    s.state.objects.get(&id).is_some_and(|object| {
        let def = s.state.faces(object).definition(defs);
        object.zone == Zone::Battlefield
            && matches!(
                def,
                Definition::Creature { .. }
                    | Definition::CreatureFixture { .. }
                    | Definition::TokenCreature { .. }
                    | Definition::TokenArtifact { .. }
                    | Definition::Artifact { .. }
                    | Definition::Vehicle { .. }
                    | Definition::Enchantment { .. }
                    | Definition::Equipment { .. }
                    | Definition::Class { .. }
            )
            && !def.chooses_card_name()
            && template_type
                .is_none_or(|kind| continuous::types(defs, &s.state, id).contains(&kind))
    })
}

pub(super) fn resolve(
    defs: &Definitions,
    s: &mut Snapshot,
    source: ObjectId,
    template_id: ObjectId,
    ability: ObjectId,
) -> Result<(), Error> {
    if !template(defs, s, source, None) {
        return Ok(());
    }
    let copy = CopiedPermanent::capture(
        &s.state,
        template_id,
        PermanentCopyEffect::Ability { source, ability },
    );
    let object = s.state.objects.get_mut(&source).unwrap();
    copy.apply(object);
    // The newly acquired linked abilities have never made a choice (CR 607.5a).
    object.chosen_creature_type = None;
    continuous::record_permanent_copy(defs, &mut s.state, source)
}
