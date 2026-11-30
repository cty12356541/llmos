//! Daemon adapter for the signed `BlobReference` service (ADR-0028 2A).

use nlos_capability::blob_reference::{
    BLOB_REFERENCE_SERVICE, BlobCommandProof, BlobCommandScope, BlobError, BlobReferenceService,
    SignedMintCommand, SignedReleaseCommand, WorkspaceBinding,
};
use nlos_schema::REQUEST_ID_BYTES;
use nlos_schema::sabi::v1::{
    BlobCommandProofWire, Envelope, ReceiptReference, RetryDirective, SabiErrorCode, SabiFailure,
    SabiResponseContext, envelope,
};
use nlos_types::{CapabilityId, Generation, NamespaceId, PrincipalId, WorkspaceId};

use crate::service_auth::{ServiceSession, call_binding_for_request};

fn array16(bytes: &[u8]) -> Option<[u8; 16]> {
    bytes.try_into().ok()
}

fn generation(value: u64) -> Option<Generation> {
    std::num::NonZeroU64::new(value).map(Generation::new)
}

fn scope(wire: &BlobCommandProofWire) -> Option<BlobCommandScope> {
    let scope = wire.scope.as_ref()?;
    Some(BlobCommandScope {
        workspace: WorkspaceBinding {
            workspace: WorkspaceId::from_bytes(array16(&scope.workspace_id)?),
            namespace: NamespaceId::from_bytes(array16(&scope.namespace_id)?),
            revision: generation(scope.workspace_revision)?,
        },
        source: nlos_capability::CapabilityHandle {
            capability_id: CapabilityId::from_bytes(array16(&scope.source_capability_id)?),
            generation: generation(scope.source_capability_generation)?,
        },
        issued_at_ms: scope.issued_at_ms,
    })
}

fn signature(wire: &BlobCommandProofWire) -> Option<[u8; 64]> {
    wire.signature.as_slice().try_into().ok()
}

fn signer(wire: &BlobCommandProofWire) -> Option<PrincipalId> {
    Some(PrincipalId::from_bytes(array16(&wire.signer_principal_id)?))
}

fn mint_proof(wire: Option<&BlobCommandProofWire>) -> Option<SignedMintCommand> {
    let wire = wire?;
    Some(SignedMintCommand {
        scope: scope(wire)?,
        signer: signer(wire)?,
        signature: signature(wire)?,
    })
}

fn release_proof(wire: Option<&BlobCommandProofWire>) -> Option<SignedReleaseCommand> {
    let wire = wire?;
    Some(SignedReleaseCommand {
        scope: scope(wire)?,
        signer: signer(wire)?,
        signature: signature(wire)?,
    })
}

fn correlation(request: &Envelope) -> Vec<u8> {
    match request.common_context.as_ref() {
        Some(envelope::CommonContext::RequestContext(context))
            if context.correlation_id.len() == REQUEST_ID_BYTES =>
        {
            context.correlation_id.clone()
        }
        _ if request.request_id.len() == REQUEST_ID_BYTES => request.request_id.clone(),
        _ => vec![0; REQUEST_ID_BYTES],
    }
}

fn failure_code(error: &BlobError) -> SabiErrorCode {
    match error {
        BlobError::Authorization(_) | BlobError::BindingMismatch | BlobError::MissingSignature => {
            SabiErrorCode::Rights
        }
        BlobError::NotFound => SabiErrorCode::NotFound,
        BlobError::Expired => SabiErrorCode::Deadline,
        BlobError::UnsupportedBinding => SabiErrorCode::NotSupported,
        BlobError::InvalidRequest | BlobError::Wire(_) | BlobError::Common(_) => {
            SabiErrorCode::InvalidArgument
        }
        BlobError::QuotaExceeded | BlobError::RateLimited | BlobError::AuditFull => {
            SabiErrorCode::Quota
        }
        BlobError::IdempotencyConflict => SabiErrorCode::Conflict,
        BlobError::Io(_)
        | BlobError::Authority(_)
        | BlobError::Identity(_)
        | BlobError::CorruptRecord
        | BlobError::Poisoned
        | BlobError::InstanceActive
        | BlobError::Busy => SabiErrorCode::Durability,
        _ => SabiErrorCode::InvalidArgument,
    }
}

fn failure(request: &Envelope, code: SabiErrorCode, message: impl Into<String>) -> Envelope {
    let mut response = request.clone();
    response.payload.clear();
    response.common_context = Some(envelope::CommonContext::ResponseContext(
        SabiResponseContext {
            correlation_id: correlation(request),
            operation: None,
            receipts: Vec::new(),
            failure: Some(SabiFailure {
                code: code.into(),
                retry: RetryDirective::DoNotRetry.into(),
                safe_message: message.into(),
            }),
        },
    ));
    response
}

fn success(request: &Envelope, payload: Vec<u8>, receipt: nlos_types::ReceiptId) -> Envelope {
    let mut response = request.clone();
    response.payload = payload;
    response.common_context = Some(envelope::CommonContext::ResponseContext(
        SabiResponseContext {
            correlation_id: correlation(request),
            operation: None,
            receipts: vec![ReceiptReference {
                receipt_id: receipt.as_bytes().to_vec(),
            }],
            failure: None,
        },
    ));
    response
}

/// Live `blob_reference` channel adapter. The service object is optional so
/// an unconfigured daemon can fail closed without exposing a partial surface.
pub struct BlobControl<'a> {
    service: Option<&'a BlobReferenceService>,
    session: &'a ServiceSession,
}

impl<'a> BlobControl<'a> {
    #[must_use]
    pub const fn new(
        service: Option<&'a BlobReferenceService>,
        session: &'a ServiceSession,
    ) -> Self {
        Self { service, session }
    }

    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn handle_for_ipc(&self, request: &Envelope) -> Envelope {
        let Some(service) = self.service else {
            return failure(
                request,
                SabiErrorCode::NotSupported,
                "BlobReference service is not configured",
            );
        };
        let Ok((call, pins, _)) = call_binding_for_request(self.session, request) else {
            return failure(
                request,
                SabiErrorCode::Rights,
                "BlobReference session capability binding denied",
            );
        };
        // Keep the pins alive across the synchronous service call.
        let _pins = pins;
        let result = match request.method.as_str() {
            "mint_reference" => {
                let Ok(decoded) = nlos_schema::decode_mint_reference_request(&request.payload)
                else {
                    return failure(
                        request,
                        SabiErrorCode::InvalidArgument,
                        "invalid BlobReference mint request",
                    );
                };
                let signed = match decoded.command_proof.as_ref() {
                    None => None,
                    Some(wire) => match mint_proof(Some(wire)) {
                        Some(signed) => Some(signed),
                        None => {
                            return failure(
                                request,
                                SabiErrorCode::InvalidArgument,
                                "malformed BlobReference command proof",
                            );
                        }
                    },
                };
                if let Some(signed) = signed.as_ref()
                    && !call.capabilities.contains(&signed.scope.source)
                {
                    return failure(
                        request,
                        SabiErrorCode::Rights,
                        "command proof source is not a resolved session capability",
                    );
                }
                let proof = signed.as_ref().map(BlobCommandProof::Mint);
                service.handle_for_ipc(&call, request, proof)
            }
            "release_reference" => {
                let Ok(decoded) = nlos_schema::decode_release_reference_request(&request.payload)
                else {
                    return failure(
                        request,
                        SabiErrorCode::InvalidArgument,
                        "invalid BlobReference release request",
                    );
                };
                let signed = match decoded.command_proof.as_ref() {
                    None => None,
                    Some(wire) => match release_proof(Some(wire)) {
                        Some(signed) => Some(signed),
                        None => {
                            return failure(
                                request,
                                SabiErrorCode::InvalidArgument,
                                "malformed BlobReference command proof",
                            );
                        }
                    },
                };
                if let Some(signed) = signed.as_ref()
                    && !call.capabilities.contains(&signed.scope.source)
                {
                    return failure(
                        request,
                        SabiErrorCode::Rights,
                        "command proof source is not a resolved session capability",
                    );
                }
                let proof = signed.as_ref().map(BlobCommandProof::Release);
                service.handle_for_ipc(&call, request, proof)
            }
            _ => service.handle_for_ipc(&call, request, None),
        };
        match result {
            Ok(reply) => success(request, reply.payload, reply.receipt_id),
            Err(error) => {
                let code = failure_code(&error);
                failure(request, code, error.to_string())
            }
        }
    }
}

pub const SERVICE_NAME: &str = BLOB_REFERENCE_SERVICE;
