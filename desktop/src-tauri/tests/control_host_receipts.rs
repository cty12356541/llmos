//! The TypeScript integration test consumes this very same serialized shape.
//! IDs and receipt bytes are synthetic. The real transport is covered by
//! ipc_enum_symmetry_side, independent of this JSON compatibility check.

use llmos_desktop_lib::dto::{OutcomeDto, ReceiptDto};

#[test]
fn workstation_fixture_matches_native_receipt_serialization() {
    let outcomes = [
        OutcomeDto::OperationPaused {
            receipt_id_hex: "01".repeat(16),
        },
        OutcomeDto::OperationResumed {
            receipt_id_hex: "02".repeat(16),
        },
        OutcomeDto::OperationCancelled {
            receipt_id_hex: "03".repeat(16),
        },
        OutcomeDto::ApplicationDisabled {
            receipt_id_hex: "04".repeat(16),
        },
        OutcomeDto::ApplicationUninstalled {
            receipt_id_hex: "05".repeat(16),
        },
        OutcomeDto::Failure {
            code: "SABI_ERROR_CODE_CONFLICT".to_owned(),
            retry: "RETRY_DIRECTIVE_DO_NOT_RETRY".to_owned(),
            safe_message: "conflict".to_owned(),
        },
    ];
    let receipts = outcomes.map(|outcome| ReceiptDto {
        control_command_id_hex: "ab".repeat(16),
        correlation_id_hex: "cd".repeat(16),
        receipt_hex: "0123".to_owned(),
        outcome,
    });
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../e2e/fixtures/control-host-receipts.json"
    ))
    .unwrap();
    assert_eq!(serde_json::to_value(receipts).unwrap(), fixture);
}
