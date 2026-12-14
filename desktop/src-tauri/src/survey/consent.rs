//! One outstanding Z4 prompt, one revocable session capability. Only the
//! trusted native bridge supplies the app, clock, page epoch and focus facts.
use std::time::{Instant, SystemTime};

use llmos_survey_host::{Identity, Result};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::input_router::{InputOrigin, InputSource};
use crate::session::{DesktopSessionManager, DesktopSessionState};
use crate::trusted_ui::{
    ConsentGrantScope, ReversibilityClass, TrustedUiBroker, TrustedUiCallerOrigin,
    TrustedUiErrorCode, TrustedUiSecurityAuditCounters, Z4ActionScopeSpec, Z4ChallengeState,
    Z4ConsentChallengeRequest, Z4RequestingAppSpec, Z4ResourceCeilingSpec, Z4ReversibilityRiskSpec,
    parse_hex_id_16, sha256_domain_digest,
};

use super::{UNAVAILABLE, random};

const TTL: u64 = 60_000;
const DURATION: u64 = 30 * 60_000;
const TRUSTED: TrustedUiCallerOrigin = TrustedUiCallerOrigin::TcbTrustedBroker;
const SCOPE: ConsentGrantScope = ConsentGrantScope::CurrentSession;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Source {
    Pointer,
    Keyboard,
    Automation,
}

#[derive(Clone, Copy)]
pub(super) struct Moment {
    mono: Instant,
    wall: SystemTime,
}

impl Moment {
    pub fn now() -> Self {
        Self {
            mono: Instant::now(),
            wall: SystemTime::now(),
        }
    }
    fn age(self, now: Self) -> u64 {
        // Count sleep as well as elapsed monotonic time. Wall-clock rollback
        // cannot renew a session or advance the clickjacking arming timer.
        let Ok(wall) = now.wall.duration_since(self.wall) else {
            return u64::MAX;
        };
        let elapsed = now.mono.saturating_duration_since(self.mono).max(wall);
        u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
    }
}

struct Access {
    token: String,
    grant_id: [u8; 16],
    started: Moment,
}

pub(super) struct Gate {
    desktop: DesktopSessionManager,
    broker: TrustedUiBroker,
    audit: TrustedUiSecurityAuditCounters,
    origin: Instant,
    focused: bool,
    pending: Option<Moment>,
    active: Option<Access>,
    pub page: u64,
}

impl Gate {
    pub fn new(desktop: DesktopSessionManager) -> Self {
        Self {
            desktop,
            broker: TrustedUiBroker::new(),
            audit: TrustedUiSecurityAuditCounters::default(),
            origin: Instant::now(),
            focused: false,
            pending: None,
            active: None,
            page: 0,
        }
    }

    fn mono(&self, time: Moment) -> u64 {
        u64::try_from(time.mono.saturating_duration_since(self.origin).as_millis())
            .unwrap_or(u64::MAX)
    }

    pub fn focus(&mut self, focused: bool) {
        if focused
            && !self.focused
            && let Some(id) = self.broker.active_challenge_id()
        {
            let now = self.mono(Moment::now());
            if self
                .broker
                .notify_focus_regained(TRUSTED, id, now, &mut self.audit)
                .is_err()
            {
                self.pending = None;
            }
        }
        self.focused = focused;
    }

    fn clear(&mut self) -> Result<()> {
        self.active = None;
        self.pending = None;
        self.desktop.lock().map_err(|_| "unauthorized")?;
        self.broker.sync_with_session(
            self.desktop.state(),
            self.desktop.session_generation(),
            &mut self.audit,
        );
        self.desktop.unlock().map_err(|_| "unauthorized")?;
        Ok(())
    }

    pub fn navigate(&mut self, closed: bool) {
        self.page = self.page.saturating_add(1);
        self.focused = false;
        let _ = self.clear();
        if closed {
            let _ = self.desktop.close();
        }
    }

    pub fn page(&self, expected: u64) -> Result<()> {
        if expected != self.page || self.desktop.state() != DesktopSessionState::Active {
            return Err("unauthorized");
        }
        Ok(())
    }

    pub fn check(&mut self, token: &str) -> Result<u64> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.token == token)
            .ok_or("unauthorized")?;
        let remaining = DURATION.saturating_sub(active.started.age(Moment::now()));
        if remaining == 0 {
            self.clear()?;
            return Err("expired");
        }
        let workspace = self
            .desktop
            .active_workspace()
            .map_err(|_| "unauthorized")?
            .workspace_id;
        self.desktop
            .validate_transient_grant(active.grant_id, workspace)
            .map_err(|_| "unauthorized")?;
        Ok(remaining)
    }

    pub fn revoke(&mut self, token: &str) -> Result<Value> {
        self.check(token)?;
        self.clear()?;
        Ok(json!({"authorized":false}))
    }

    pub fn status(&mut self, identity: Value) -> Value {
        if let Some(token) = self.active.as_ref().map(|a| a.token.clone())
            && let Ok(ms) = self.check(&token)
        {
            return json!({"authorized":true,"identity":identity,"session":token,"remainingMs":ms});
        }
        json!({"authorized":false,"identity":identity,"remainingMs":0})
    }

    pub fn prepare(&mut self, id: &Identity, manifest: &str, identity: Value) -> Result<Value> {
        if !self.focused {
            return Err("not_ready");
        }
        self.clear()?;
        let spec = consent_spec(id, manifest)?;
        let now = Moment::now();
        let challenge = self
            .broker
            .open_consent_challenge(
                TRUSTED,
                &self.desktop,
                spec,
                self.mono(now),
                &mut self.audit,
            )
            .map_err(|_| UNAVAILABLE)?;
        self.pending = Some(now);
        Ok(
            json!({"challenge":challenge.challenge_id_hex,"identity":identity,
            "seal":challenge.security_seal_hint,"armMs":challenge.arming_window_ms,"ttlMs":TTL,"durationMs":DURATION}),
        )
    }

    pub fn decide(
        &mut self,
        challenge: String,
        allow: bool,
        source: Option<Source>,
        arrival: Moment,
        identity: Value,
    ) -> Result<Value> {
        let id = parse_hex_id_16("challenge", &challenge).map_err(|_| "denied")?;
        if self.broker.active_challenge_id() != Some(id) {
            return Err("denied");
        }
        let started = self.pending.ok_or("denied")?;
        if started.age(Moment::now()) >= TTL {
            self.clear()?;
            return Err("expired");
        }
        if allow && !self.focused {
            return Err("not_ready");
        }
        let source = match source {
            Some(Source::Pointer) => InputSource::Pointer,
            Some(Source::Keyboard) => InputSource::Keyboard,
            None | Some(Source::Automation) => InputSource::Automation,
        };
        // Measure the input at IPC arrival, before installer verification or
        // blocking-pool queueing, so a premature click cannot mature in flight.
        let decision = self
            .broker
            .decide_consent_challenge(
                InputOrigin::TrustedShell,
                source,
                &self.desktop,
                id,
                allow,
                Some(SCOPE),
                false,
                self.mono(arrival),
                &mut self.audit,
            )
            .map_err(|err| {
                if err.code == TrustedUiErrorCode::ClickjackingArmingActive {
                    "not_ready"
                } else {
                    "denied"
                }
            })?;
        self.pending = None;
        if allow {
            if decision.state != Z4ChallengeState::Approved
                || decision.chosen_grant_scope != Some(SCOPE)
                || decision.session_generation != self.desktop.session_generation()
            {
                return Err("denied");
            }
            let grant_id =
                parse_hex_id_16("receipt", &decision.receipt_id_hex).map_err(|_| "denied")?;
            let workspace = self
                .desktop
                .active_workspace()
                .map_err(|_| "denied")?
                .workspace_id;
            let token = hex::encode(random()?);
            self.desktop
                .issue_transient_grant(grant_id, workspace)
                .map_err(|_| "denied")?;
            self.active = Some(Access {
                token,
                grant_id,
                started: Moment::now(),
            });
        }
        Ok(self.status(identity))
    }
}

fn consent_spec(id: &Identity, manifest: &str) -> Result<Z4ConsentChallengeRequest> {
    let rights = ["create", "read", "edit", "search", "export", "dismiss"];
    let plan = sha256_domain_digest(
        b"llmos/survey/z4/v1",
        &[
            &random()?,
            manifest.as_bytes(),
            id.installation_id.as_bytes(),
            &id.generation.to_be_bytes(),
            rights.join(",").as_bytes(),
            &DURATION.to_be_bytes(),
        ],
    );
    Ok(Z4ConsentChallengeRequest{
        requesting_app:Z4RequestingAppSpec{
            display_name:"本机巡检".into(),publisher_name:format!("NLOS 内部试用 · Ed25519 {}",id.publisher_key),
            signature_verified:true,application_id_hex:id.application_id.clone(),installation_id_hex:id.installation_id.clone(),
            principal_id_hex:id.principal.clone(),installation_generation:id.generation,manifest_digest_hex:manifest.into(),
        },
        action_scope:Z4ActionScopeSpec{
            plain_summary_zh:"读写和检索当前账户的本机巡检报告，按操作导出到下载目录".into(),
            plain_summary_en:"Read, edit and search this account’s local reports and export to Downloads on request".into(),
            capability_rights:rights.into_iter().map(str::to_owned).collect(),
            control_scope:"local-survey".into(),plan_digest_hex:hex::encode(plan),
        },
        resource_ceiling:Z4ResourceCeilingSpec{
            plain_ceiling_zh:"最长 30 分钟，无外发、模型或计费，未强制系统级隔离".into(),
            plain_ceiling_en:"Up to 30 minutes, no upload, model or fees. No enforced OS sandbox.".into(),
            memory_ceiling_mib:0,token_budget_ceiling:0,network_egress_allowed:false,max_duration_ms:DURATION,
        },
        reversibility_and_risk:Z4ReversibilityRiskSpec{
            reversibility_class:ReversibilityClass::CompensatableRollback,
            plain_consequence_zh:"随时撤销后续访问，保留已保存的报告和导出文件".into(),
            plain_consequence_en:"Revoke future access at any time. Saved reports and exports remain.".into(),
            multi_target_count:1,partial_failure_disclosure_zh:None,partial_failure_disclosure_en:None,
            blast_radius_rows:vec![],requires_data_loss_receipt:false,
        },
        allowed_grant_scopes:vec![SCOPE],
    })
}

#[cfg(test)]
impl Gate {
    // Only age a real consent. Never mint a grant or skip the arming guard.
    pub(super) fn expire(&mut self) {
        let elapsed = std::time::Duration::from_millis(DURATION + 1);
        if let Some(pending) = self.pending.as_mut() {
            pending.wall -= elapsed;
        }
        if let Some(access) = self.active.as_mut() {
            access.started.wall -= elapsed;
        }
    }
}
