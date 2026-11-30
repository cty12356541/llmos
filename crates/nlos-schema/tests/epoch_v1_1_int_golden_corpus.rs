//! W82-R5 integration test pinning `schema/golden/epochs/v1.1-int-20261121/`
//! against `nlos-schema`: the ADR-0028 decision 2A/3A additive wire fields
//! (`BlobReference` signed command proof, `LlmGateway` child budget binding)
//! must decode, adjudicate at [`VersionRoute::NativeCurrentEpoch`], and
//! re-encode byte-for-byte deterministically across all 4 epoch vectors.

use std::fs;
use std::path::{Path, PathBuf};

use nlos_schema::{
    VersionCompatibilityPolicy, VersionRoute, decode_attenuate_budget_request,
    decode_attenuate_budget_result, decode_mint_reference_request,
    decode_release_reference_request, encode_attenuate_budget_request,
    encode_attenuate_budget_result, encode_mint_reference_request,
    encode_release_reference_request,
};

fn epoch_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema/golden/epochs/v1.1-int-20261121")
}

fn decode_hex_file(path: &Path) -> Vec<u8> {
    let raw = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    assert!(raw.ends_with('\n'), "{} must end with LF", path.display());
    let trimmed = raw.trim_end_matches('\n');
    assert_eq!(trimmed.len() % 2, 0, "{} odd hex length", path.display());
    (0..trimmed.len())
        .step_by(2)
        .map(|idx| {
            u8::from_str_radix(&trimmed[idx..idx + 2], 16)
                .unwrap_or_else(|err| panic!("invalid hex in {}: {err}", path.display()))
        })
        .collect()
}

fn assert_native_current_epoch(schema: &nlos_schema::sabi::v1::SchemaIdentity) {
    let policy = VersionCompatibilityPolicy::default();
    assert_eq!(
        policy.adjudicate_schema_identity(schema).unwrap().route,
        VersionRoute::NativeCurrentEpoch
    );
}

#[test]
fn mint_command_proof_vector_round_trips_byte_for_byte() {
    let wire = decode_hex_file(
        &epoch_dir().join("nlos.sabi.BlobReference.MintReferenceRequest-command-proof-v1.1.hex"),
    );
    let mint = decode_mint_reference_request(&wire).expect("decode MintReferenceRequest");
    assert_native_current_epoch(mint.schema.as_ref().unwrap());

    assert_eq!(mint.recipient_principal_id, vec![0x22; 16]);
    assert_eq!(mint.max_chunk_bytes, 65_408);
    assert_eq!(mint.size_bytes, 70_000);

    let proof = mint.command_proof.as_ref().expect("command_proof present");
    let scope = proof.scope.as_ref().expect("scope present");
    assert_eq!(scope.workspace_id, vec![0x51; 16]);
    assert_eq!(scope.namespace_id, vec![0x52; 16]);
    assert_eq!(scope.workspace_revision, 7);
    assert_eq!(scope.source_capability_id, vec![0x53; 16]);
    assert_eq!(scope.source_capability_generation, 3);
    assert_eq!(scope.issued_at_ms, 1_799_999_999_000);
    assert_eq!(proof.signer_principal_id, vec![0x54; 16]);
    assert_eq!(proof.signature, vec![0x55; 64]);

    assert_eq!(encode_mint_reference_request(&mint).unwrap(), wire);
}

#[test]
fn release_command_proof_vector_round_trips_byte_for_byte() {
    let wire = decode_hex_file(
        &epoch_dir().join("nlos.sabi.BlobReference.ReleaseReferenceRequest-command-proof-v1.1.hex"),
    );
    let release = decode_release_reference_request(&wire).expect("decode ReleaseReferenceRequest");
    assert_native_current_epoch(release.schema.as_ref().unwrap());

    assert_eq!(release.reference_id, vec![0x61; 16]);
    let proof = release
        .command_proof
        .as_ref()
        .expect("command_proof present");
    let scope = proof.scope.as_ref().expect("scope present");
    assert_eq!(scope.workspace_id, vec![0x51; 16]);
    assert_eq!(scope.source_capability_generation, 3);
    assert_eq!(proof.signer_principal_id, vec![0x54; 16]);
    assert_eq!(proof.signature, vec![0x66; 64]);

    assert_eq!(encode_release_reference_request(&release).unwrap(), wire);
}

#[test]
fn attenuate_budget_child_vectors_round_trip_byte_for_byte() {
    let request_wire = decode_hex_file(
        &epoch_dir().join("nlos.sabi.LlmGateway.AttenuateBudgetRequest-child-selectors-v1.1.hex"),
    );
    let req =
        decode_attenuate_budget_request(&request_wire).expect("decode AttenuateBudgetRequest");
    assert_native_current_epoch(req.schema.as_ref().unwrap());

    assert_eq!(req.child_process_id, vec![0x71; 16]);
    assert_eq!(req.child_session_id, vec![0x72; 16]);
    assert_eq!(req.child_principal_id, vec![0x73; 16]);
    let child_limit = req.child_limit.as_ref().expect("child_limit present");
    assert_eq!(child_limit.api_calls, 100);
    assert_eq!(child_limit.prompt_tokens, 200_000);
    assert_eq!(child_limit.cost_microcredits, 1_500_000);
    assert_eq!(req.valid_until_ms, 1_800_000_000_000);

    assert_eq!(encode_attenuate_budget_request(&req).unwrap(), request_wire);

    let result_wire = decode_hex_file(
        &epoch_dir().join("nlos.sabi.LlmGateway.AttenuateBudgetResult-binding-receipt-v1.1.hex"),
    );
    let res = decode_attenuate_budget_result(&result_wire).expect("decode AttenuateBudgetResult");
    assert_native_current_epoch(res.schema.as_ref().unwrap());

    assert_eq!(res.child_account_id, vec![0x74; 16]);
    assert_eq!(res.child_binding_digest, vec![0x75; 32]);
    let granted = res.granted_limit.as_ref().expect("granted_limit present");
    assert_eq!(granted.total_tokens, 250_000);
    assert_eq!(res.valid_until_ms, 1_800_000_000_000);

    assert_eq!(encode_attenuate_budget_result(&res).unwrap(), result_wire);
}

#[test]
fn legacy_frames_without_additive_fields_remain_decodable() {
    // ADR-0014 additive-safety: a v1.1-int consumer must still decode frames
    // that predate the 2A/3A fields (no command_proof / child selectors).
    let legacy_mint = decode_hex_file(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../schema/golden/epochs/v1.1-blob-20261116/nlos.sabi.BlobReference.MintReferenceRequest-recipient-v1.1.hex",
        ),
    );
    let mint = decode_mint_reference_request(&legacy_mint).expect("decode legacy mint");
    assert!(mint.command_proof.is_none());
    assert_eq!(encode_mint_reference_request(&mint).unwrap(), legacy_mint);
}
