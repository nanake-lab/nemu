//! ADR 0049 / V2-198. Resource-driven first publication for disconnected REHEARSAL.
mod profile;

use crate::{Error, Result, stages::Snapshot, store::bootstrap_rehearsal};
use core_kernel::{
    dynamics::{DynamicsState, export_snapshot},
    fast,
};
use core_store::{CommitCapability, Rehearsal, Store};
use core_types::{WireMessage, contract::Limits, generated::*};
use profile::{BYTES, Profile, SCHEMA};

impl Profile {
    fn snapshots(&self, law: &ObjectRef, limits: Limits) -> Result<Snapshot> {
        let x = fast::FastState::new(self.nature, vec![])
            .and_then(|state| fast::serialize(&state, &self.version, 0))
            .map_err(|e| Error::Contract(format!("initial fast state: {e:?}")))?;
        let state = DynamicsState::genesis(self.dynamics.clone())
            .map_err(|e| Error::Contract(format!("initial dynamics: {e:?}")))?;
        Ok(Snapshot {
            x: FastStateSnapshotV2::from_canonical(&x, limits).map_err(Error::Contract)?,
            r: RSnapshotV3 {
                schema_version: 1,
                revision: self.version.clone(),
                law_version: law.clone(),
                tendencies: vec![],
            },
            theta: export_snapshot(&state, &self.version, law, &self.fuses, limits)
                .map_err(|e| Error::Contract(e.to_string()))?,
        })
    }
}

/// Publish the embedded start resource, or verify that it matches the first
/// commit even when subsequent events have advanced the head. Only the existing
/// rehearsal writer and its commit capability can make the prepared objects visible.
pub fn publish(
    store: &mut Store<Rehearsal>,
    capability: &CommitCapability<Rehearsal>,
    limits: Limits,
) -> Result<ObjectRef> {
    publish_resource(store, capability, limits, BYTES, SCHEMA)
}

fn publish_resource(
    store: &mut Store<Rehearsal>,
    capability: &CommitCapability<Rehearsal>,
    limits: Limits,
    bytes: &[u8],
    schema: &[u8],
) -> Result<ObjectRef> {
    let profile = Profile::load(store.header().lineage, bytes, schema)?;
    // Verify before preparing even the leaves: a retry must not repair missing committed bytes.
    store.verify()?;
    let law = store.prepare(&profile.law, &profile.dynamics.version)?;
    let initial = profile.snapshots(law.reference(), limits)?;
    let config = store.prepare_raw(bytes)?;
    let mut roles = Vec::with_capacity(profile.unconfigured_roles.len());
    for role in &profile.unconfigured_roles {
        roles
            .push(store.prepare_raw(format!("NEMU-REHEARSAL-UNCONFIGURED-V1\0{role}").as_bytes())?);
    }
    // The versioned schema fixes the order. Keep these pins until publication completes.
    let environment = VersionedEnvironmentV2 {
        schema_version: 1,
        registry: roles[0].reference().clone(),
        irl: roles[1].reference().clone(),
        carrier: roles[2].reference().clone(),
        model: roles[3].reference().clone(),
        tokenizer: roles[4].reference().clone(),
        config: config.reference().clone(),
        implementations: vec![],
        nature_appraiser: None,
        situation_matcher: None,
        direction_set: None,
        law_version: None,
    };
    bootstrap_rehearsal(store, capability, &environment, &initial)
}

#[cfg(test)]
mod tests;
