//! Library discovery is scoped by both owner and application, with retention at read time.
use nlos_artifact::{ArtifactError, ArtifactStore, SetRetentionRequest};
use nlos_types::{ApplicationId, ArtifactId, IdempotencyKey};
use support::{TestStoreDir, artifact_id, artifact_spec, put};

mod support;

#[test]
fn discovery_paginates_only_live_heads_in_the_requested_scope() {
    let root = TestStoreDir::new("owned-heads");
    let store = ArtifactStore::open(root.root()).unwrap();
    let app = ApplicationId::from_bytes([11; 16]);
    let other = ApplicationId::from_bytes([12; 16]);
    for tag in [7, 2, 9, 0, 5, 1, 4, 6, 3, 8] {
        let mut spec = artifact_spec(tag);
        spec.application_id = match tag {
            1 => Some(other),
            4 => None,
            _ => Some(app),
        };
        spec.owner = match tag {
            2 => None,
            3 => Some("Bob".into()),
            _ => Some("Ann".into()),
        };
        spec.created_at_ms = 1_000;
        store.create_artifact(spec).unwrap();
        if tag != 6 {
            store
                .put_revision(put(artifact_id(tag), 0, &[tag]))
                .unwrap();
        }
    }
    store
        .set_retention(SetRetentionRequest {
            artifact_id: artifact_id(5),
            retention_ms: 5_000,
        })
        .unwrap();
    let ids = |after, now| {
        store
            .list_owned_artifacts(app, "Ann", after, 2, now)
            .unwrap()
            .into_iter()
            .map(|row| row.artifact_id)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(None, 6_000), [artifact_id(0), artifact_id(5)]);
    assert_eq!(ids(None, 6_001), [artifact_id(0), artifact_id(7)]);
    assert_eq!(
        ids(Some(artifact_id(7)), u64::MAX),
        [artifact_id(8), artifact_id(9)]
    );
    assert_eq!(ids(Some(artifact_id(9)), u64::MAX), []);
    for (owner, limit) in [("", 1), ("Ann", 0), ("Ann", 257)] {
        assert!(matches!(
            store.list_owned_artifacts(app, owner, None, limit, 5_000),
            Err(ArtifactError::InvalidSpec(_))
        ));
    }
}

#[test]
fn discovery_round_trips_a_full_page_and_a_literal_owner_across_connections() {
    let root = TestStoreDir::new("literal-owner");
    let store = ArtifactStore::open(root.root()).unwrap();
    let reader = ArtifactStore::open(root.root()).unwrap();
    let app = ApplicationId::from_bytes([7; 16]);
    let owner = "Ann%_工位 ' OR 1=1 --";
    let mut ids = vec![];
    for i in 0..311u128 {
        // Visit all 311 IDs in a different order from discovery.
        let n = (i * 31) % 311;
        let id = ArtifactId::from_bytes(n.to_be_bytes());
        let mut rec = artifact_spec(0);
        rec.artifact_id = id;
        rec.idempotency_key = IdempotencyKey::from_bytes(n.to_be_bytes());
        rec.owner = Some(if n % 17 == 1 {
            owner.to_uppercase()
        } else {
            owner.to_string()
        });
        rec.application_id = Some(app);
        store.create_artifact(rec).unwrap();
        if n % 31 == 3 {
            continue;
        }
        store.put_revision(put(id, 0, b"new")).unwrap();
        if n % 19 == 2 {
            store
                .set_retention(SetRetentionRequest {
                    artifact_id: id,
                    retention_ms: 7,
                })
                .unwrap();
        } else if n % 17 != 1 {
            ids.push(n);
        }
    }
    ids.sort_unstable();
    let first = reader
        .list_owned_artifacts(app, owner, None, 256, u64::MAX)
        .unwrap();
    assert_eq!(first.len(), 256);
    let second = reader
        .list_owned_artifacts(app, owner, Some(first[255].artifact_id), 256, u64::MAX)
        .unwrap();
    assert_eq!(second.len(), 10);
    let got = first
        .iter()
        .chain(&second)
        .map(|r| u128::from_be_bytes(*r.artifact_id.as_bytes()))
        .collect::<Vec<_>>();
    assert_eq!(got, ids);
    assert_eq!(
        reader
            .list_owned_artifacts(app, "Ann%_工位", None, 256, 0)
            .unwrap(),
        [] as [nlos_artifact::ArtifactRecord; 0]
    );
}
