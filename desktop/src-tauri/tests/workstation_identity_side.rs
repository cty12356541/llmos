//! 本地工作站按连接配置隔离视图，凭据仍须经过真实认证入口核验。

use llmos_desktop_lib::compositor::WorkstationHostShell;
use llmos_desktop_lib::dto::compositor_snapshot_dto;
use llmos_desktop_lib::ipc::{AppState, SessionConfig, compositor_get_snapshot_core};
use llmos_desktop_lib::session::{UserProfile, WorkstationLocale, WorkstationTheme};

#[test]
fn cold_start_uses_the_configured_principal_and_isolated_scopes() {
    let state = AppState::from_session(SessionConfig {
        principal_hex: Some("CD".repeat(16)),
        ..SessionConfig::default()
    });
    let first = compositor_get_snapshot_core(&state, Some(false)).unwrap();
    let expected = UserProfile::with_isolated_scopes(
        [0xcd; 16],
        "Local",
        "Test",
        WorkstationLocale::ZhCn,
        WorkstationTheme::System,
    )
    .unwrap();
    assert_eq!(first.active_user.principal_id_hex, "cd".repeat(16));
    assert_eq!(
        first.active_user.data_container_scope_id_hex,
        expected.data_container_scope_id_hex()
    );
    assert_eq!(
        first.active_workspace.owner_principal_id_hex,
        "cd".repeat(16)
    );
    assert_eq!(
        first.workspaces,
        std::slice::from_ref(&first.active_workspace)
    );
    assert!(first.z4_trusted_context.is_none());
    assert_eq!(
        first.session_generation,
        first.focus_and_input_route.session_generation
    );

    let local = WorkstationHostShell::new_default_workstation();
    let offline = compositor_snapshot_dto(&local, false).unwrap();
    for principal in [
        None,
        Some("".to_owned()),
        Some("wrong".to_owned()),
        Some("00".repeat(16)),
    ] {
        let state = AppState::from_session(SessionConfig {
            principal_hex: principal,
            ..SessionConfig::default()
        });
        assert_eq!(
            compositor_get_snapshot_core(&state, Some(false)).unwrap(),
            offline
        );
    }
}

#[test]
fn changing_the_connection_drops_old_grants_focus_and_workspace_even_on_return() {
    let mut shell = WorkstationHostShell::for_configured_principal(Some([0x12; 16]));
    let original = compositor_snapshot_dto(&shell, false).unwrap();
    let workspace = shell.session.active_workspace().unwrap().workspace_id;
    let grant = [0x51; 16];
    shell
        .session
        .issue_transient_grant(grant, workspace)
        .unwrap();
    shell.route.set_focus([0x22; 16], [0x23; 16], 1);

    shell.rebind_configured_principal(Some([0x34; 16]));
    let other = compositor_snapshot_dto(&shell, false).unwrap();
    assert_eq!(other.active_user.principal_id_hex, "34".repeat(16));
    assert_ne!(
        original.active_user.data_container_scope_id_hex,
        other.active_user.data_container_scope_id_hex
    );
    assert_ne!(
        original.active_workspace.workspace_id_hex,
        other.active_workspace.workspace_id_hex
    );
    assert!(
        shell
            .session
            .inspect_workspace_for_active_user(workspace)
            .is_err()
    );
    assert!(shell.route.focused_window_id.is_none());

    shell.rebind_configured_principal(Some([0x12; 16]));
    let returned = compositor_snapshot_dto(&shell, false).unwrap();
    assert_eq!(original.active_user, returned.active_user);
    assert_eq!(original.active_workspace, returned.active_workspace);
    assert_eq!(returned.session_generation, original.session_generation + 2);
    assert_eq!(returned.session_generation, shell.route.session_generation);
    assert!(
        shell
            .session
            .validate_transient_grant(grant, workspace)
            .is_err()
    );
}

#[test]
fn replacement_does_not_unlock_resume_or_reopen_a_session() {
    for transition in ["lock", "suspend", "close"] {
        let mut shell = WorkstationHostShell::new_default_workstation();
        let generation = shell.transition_session(transition, None, None).unwrap();
        let before = shell.session.state();
        shell.rebind_configured_principal(Some([0x78; 16]));
        assert_eq!(before, shell.session.state());
        assert_eq!(generation + 1, shell.route.session_generation);
    }
}

#[cfg(all(any(unix, windows), feature = "dev-fixture"))]
#[tokio::test]
async fn real_fixture_and_local_shell_share_identity_but_configuration_does_not_grant_access() {
    use llmos_desktop_lib::devfixture::DevFixture;
    use llmos_desktop_lib::dto::OutcomeDto;
    use llmos_desktop_lib::ipc::{
        build_list_installed_applications, build_list_tasks, dispatch_app_state,
    };
    use nlos_system_control::control::ControlCommand;

    let mut fixture = DevFixture::spawn("wid").unwrap();
    let key = fixture.resource_root().join("workstation-test.key");
    fixture.write_key_file(&key).unwrap();
    let config = SessionConfig {
        principal_hex: Some(fixture.principal_hex().to_owned()),
        socket_path: Some(fixture.socket_authenticated().display().to_string()),
        key_file: Some(key.display().to_string()),
        ..SessionConfig::default()
    };
    let _servers = fixture.serve_forever();
    let state = AppState::from_session(config.clone());
    let host = compositor_get_snapshot_core(&state, Some(false)).unwrap();
    assert_eq!(host.active_user.principal_id_hex, fixture.principal_hex());
    assert_eq!(
        host.active_workspace.owner_principal_id_hex,
        fixture.principal_hex()
    );
    let receipt = dispatch_app_state(&state, ControlCommand::InspectHealth)
        .await
        .unwrap();
    assert!(matches!(receipt.outcome, OutcomeDto::Inspected { .. }));
    let tasks = dispatch_app_state(&state, build_list_tasks(None, 2).unwrap())
        .await
        .unwrap();
    let apps = dispatch_app_state(&state, build_list_installed_applications(None, 2).unwrap())
        .await
        .unwrap();
    // The basic dev_server does not mount a desktop enumeration source.
    // A bound shell must not turn that absence into a local success.
    for receipt in [tasks, apps] {
        assert!(
            matches!(&receipt.outcome, OutcomeDto::Failure { code, .. } if code == "SABI_ERROR_CODE_NOT_FOUND"),
            "{:?}",
            receipt.outcome
        );
    }

    let wrong = AppState::from_session(SessionConfig {
        principal_hex: Some("ef".repeat(16)),
        ..config
    });
    assert!(
        dispatch_app_state(&wrong, ControlCommand::InspectHealth)
            .await
            .is_err()
    );
}
