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

pub(super) struct CopiedPermanent {
    pub(super) name: String,
    back: bool,
    provenance: PermanentCopyProvenance,
}

impl CopiedPermanent {
    pub(super) fn capture(state: &State, template: ObjectId, effect: PermanentCopyEffect) -> Self {
        let faces = state.object_faces(template).unwrap();
        Self {
            name: faces.effective.into(),
            back: faces.effective_back_face(),
            provenance: PermanentCopyProvenance { template, effect },
        }
    }

    pub(super) fn apply(&self, object: &mut Object) {
        if object.uncopied_face.is_none() {
            object.uncopied_face = Some(object.card.clone());
        }
        object.card.clone_from(&self.name);
        object.copies_back_face = self.back;
        object.permanent_copy = Some(self.provenance);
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
    copy.apply(s.state.objects.get_mut(&source).unwrap());
    continuous::record_permanent_copy(defs, &mut s.state, source)
}
