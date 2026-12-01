use super::*;
use crate::binding::digest;
use core_store::{Experiment, Life, RAW_BYTES, Reader, StoreConfig, TemporaryRoot};
use core_types::scalar::{DecimalI64, DecimalU64, HexBytes, hex};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

fn config() -> StoreConfig {
    StoreConfig {
        encoding: Limits {
            max_bytes: 4 << 20,
            max_items: 4096,
            max_depth: 64,
        },
        busy_timeout: Duration::from_secs(1),
        max_pending_records: 32,
        max_pending_bytes: 1 << 20,
        max_object_bytes: 4 << 20,
        max_store_bytes: 64 << 20,
        max_sql_pages: 8192,
    }
}

fn header(lineage: Lineage) -> LineageHeaderV2 {
    LineageHeaderV2 {
        schema_version: 1,
        lineage,
        created_at_ns: DecimalI64(0),
        genesis_manifest_digest: None,
        world_id: None,
        world_seed: None,
    }
}

fn empty(root: &TemporaryRoot) -> Store<Rehearsal> {
    Store::<Rehearsal>::create_temporary(
        root,
        "rehearsal",
        header(Lineage::REHEARSAL),
        "rehearsal",
        config(),
    )
    .unwrap()
}

fn raw_ref(bytes: &[u8]) -> ObjectRef {
    ObjectRef {
        schema_version: 1,
        object_type: RAW_BYTES.into(),
        resource_version: "1".into(),
        digest: HexBytes(Sha256::digest(bytes).to_vec()),
        byte_length: DecimalU64(bytes.len() as u64),
    }
}

fn assert_bytes<T: WireMessage>(actual: &T, expected: &T) {
    let limits = config().encoding;
    assert_eq!(
        actual.canonical_bytes(limits).unwrap(),
        expected.canonical_bytes(limits).unwrap()
    );
}

// Standalone W02 reader: reconstruct from the published raw configuration.
#[test]
fn reader_rebuilds_starting_roots_and_reopen_retries_the_same_commit() {
    let root = TemporaryRoot::new().unwrap();
    let mut store = empty(&root);
    let cap = store.take_commit_capability().unwrap();
    let limits = config().encoding;
    let first = publish(&mut store, &cap, limits).unwrap();
    let head = store.head().unwrap();
    assert_eq!(head, (Some(hex(&first.digest.0)), 0, 0));
    let reader = Reader::<Rehearsal>::open_temporary(&root, "rehearsal", config()).unwrap();
    assert_eq!(reader.current_snapshot().unwrap().as_ref(), Some(&first));
    let p: InitialPublication = reader.read(&first).unwrap();
    let config_bytes = reader.read_raw(&p.q.environment.config).unwrap();
    assert_eq!(config_bytes, BYTES);
    let profile = Profile::load(p.header.lineage, &config_bytes, SCHEMA).unwrap();
    let r: RSnapshotV3 = reader.read(&p.r).unwrap();
    let law: LawVersion = reader.read(&r.law_version).unwrap();
    assert_bytes(&law, &profile.law);
    assert_eq!(r.law_version.resource_version, profile.dynamics.version);
    let expected = profile.snapshots(&r.law_version, limits).unwrap();
    let x: FastStateSnapshotV2 = reader.read(&p.x).unwrap();
    let theta: ThetaSnapshotV2 = reader.read(&p.theta).unwrap();
    assert_bytes(&x, &expected.x);
    assert_bytes(&r, &expected.r);
    assert_bytes(&theta, &expected.theta);
    assert!(x.learned.is_empty() && r.tendencies.is_empty());
    assert_eq!(theta.estimator.h, 0.05);
    assert_eq!(
        core_types::semantic::nature(&theta.values.baseline),
        [0.; 4]
    );
    assert_eq!(core_types::semantic::scale(&theta.values.gain), [1.; 4]);
    assert_eq!(
        core_types::semantic::scale(&theta.values.recovery_per_s),
        [1.; 4]
    );
    for reference in [&p.x, &p.r, &p.theta] {
        assert_eq!(reference.resource_version, profile.version);
    }
    let [registry, irl, carrier, model, tokenizer] =
        ["registry", "irl", "carrier", "model", "tokenizer"].map(|role| {
            let bytes = format!("NEMU-REHEARSAL-UNCONFIGURED-V1\0{role}").into_bytes();
            let reference = raw_ref(&bytes);
            assert_eq!(reader.read_raw(&reference).unwrap(), bytes);
            reference
        });
    let expected_q = InitialRuntimeRoot {
        schema_version: 1,
        irl: None,
        appraiser: None,
        matcher: None,
        fast: None,
        growth: None,
        dynamics: None,
        compiler: None,
        environment: VersionedEnvironmentV2 {
            schema_version: 1,
            registry,
            irl,
            carrier,
            model,
            tokenizer,
            config: raw_ref(BYTES),
            implementations: vec![],
            nature_appraiser: None,
            situation_matcher: None,
            direction_set: None,
            law_version: None,
        },
    };
    assert_bytes(&p.q, &expected_q);
    let roots = store.published_roots().unwrap().unwrap();
    let published_q: InitialRuntimeRoot = reader.read(&roots.q).unwrap();
    assert_bytes(&published_q, &expected_q);
    assert_eq!(publish(&mut store, &cap, limits).unwrap(), first);
    drop((reader, cap, store));
    let mut reopened = Store::<Rehearsal>::open_temporary(&root, "rehearsal", config()).unwrap();
    assert_eq!(reopened.head().unwrap(), head);
    let cap = reopened.take_commit_capability().unwrap();
    assert_eq!(publish(&mut reopened, &cap, limits).unwrap(), first);
    assert_eq!(reopened.head().unwrap(), head);
}

// Model a previous binary that authenticated a different byte representation.
fn schema_for(bytes: &[u8]) -> Vec<u8> {
    let mut schema: Value = serde_json::from_slice(SCHEMA).unwrap();
    schema["x-sha256"] = json!(hex(&Sha256::digest(bytes)));
    serde_json::to_vec(&schema).unwrap()
}

#[test]
fn one_byte_change_rejects_both_tampering_and_a_conflicting_first_commit() {
    let root = TemporaryRoot::new().unwrap();
    let mut store = empty(&root);
    let cap = store.take_commit_capability().unwrap();
    let limits = config().encoding;
    let mut old = BYTES.to_vec();
    assert_eq!(old.last(), Some(&b'\n'));
    *old.last_mut().unwrap() = b' ';
    assert!(matches!(
        publish_resource(&mut store, &cap, limits, &old, SCHEMA),
        Err(Error::Rejected("start resource digest mismatch"))
    ));
    assert!(store.head().unwrap().0.is_none());

    let previous = publish_resource(&mut store, &cap, limits, &old, &schema_for(&old)).unwrap();
    let head = store.head().unwrap();
    drop((cap, store));
    let mut reopened = Store::<Rehearsal>::open_temporary(&root, "rehearsal", config()).unwrap();
    let cap = reopened.take_commit_capability().unwrap();
    assert!(matches!(
        publish(&mut reopened, &cap, limits),
        Err(Error::Store(core_store::Error::Rejected(
            "conflicting initial publication"
        )))
    ));
    assert_eq!(reopened.head().unwrap(), head);
    let reader = Reader::<Rehearsal>::open_temporary(&root, "rehearsal", config()).unwrap();
    assert_eq!(reader.current_snapshot().unwrap().as_ref(), Some(&previous));
    let p: InitialPublication = reader.read(&previous).unwrap();
    assert_eq!(reader.read_raw(&p.q.environment.config).unwrap(), old);
    assert!(reader.read_raw(&raw_ref(BYTES)).is_err());
}

#[test]
fn matching_digest_does_not_admit_another_version_or_invalid_shape() {
    for (path, replacement) in [
        ("/version", json!("rehearsal-start-v2")),
        ("/nature", json!([0, 0, 0])),
        ("/dynamics/sigma_prior", json!(null)),
        ("/unconfigured_roles/0", json!("model")),
    ] {
        let mut value: Value = serde_json::from_slice(BYTES).unwrap();
        *value.pointer_mut(path).unwrap() = replacement;
        let bytes = serde_json::to_vec(&value).unwrap();
        assert!(
            matches!(
                Profile::load(Lineage::REHEARSAL, &bytes, &schema_for(&bytes)),
                Err(Error::Rejected(
                    "unsupported rehearsal start schema or version"
                ))
            ),
            "{path}"
        );
    }
}

#[test]
fn life_and_experiment_stores_reject_the_rehearsal_resource() {
    let root = TemporaryRoot::new().unwrap();
    let mut eh = header(Lineage::EXPERIMENT);
    eh.world_id = Some("temporary-world".into());
    eh.world_seed = Some(DecimalU64(1));
    let experiment =
        Store::<Experiment>::create_temporary(&root, "experiment", eh, "experiment", config())
            .unwrap();
    let golden: Value =
        serde_json::from_slice(include_bytes!("../../../../contracts/golden/legal.json")).unwrap();
    let example = golden
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["request"]["name"] == GenesisManifestV2::NAME)
        .unwrap();
    let genesis: GenesisManifestV2 =
        serde_json::from_value(example["request"]["value"].clone()).unwrap();
    let mut lh = header(Lineage::LIFE);
    lh.genesis_manifest_digest = Some(digest(&genesis, config().encoding).unwrap());
    let life =
        Store::<Life>::create_from_genesis(&root, "life", lh, &genesis, "life", config()).unwrap();
    for lineage in [life.header().lineage, experiment.header().lineage] {
        assert!(matches!(
            Profile::load(lineage, BYTES, SCHEMA),
            Err(Error::Rejected("start resource requires rehearsal lineage"))
        ));
    }
    assert!(life.head().unwrap().0.is_none());
    assert!(experiment.head().unwrap().0.is_none());
    drop((life, experiment));
    for name in ["life", "experiment"] {
        assert!(Store::<Rehearsal>::open_temporary(&root, name, config()).is_err());
    }
}
