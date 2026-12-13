import {
  WorkstationCompositor,
  type WorkstationCompositorConfig,
  type WorkstationCompositorSnapshot,
} from "./compositor";
import type { CompositorSnapshotDto, ConfigDto } from "./types";
import { WM_LAYOUT_MODES } from "./wm/layout-solver";

type Host = Pick<CompositorSnapshotDto,
  "sessionState" | "sessionGeneration" | "activeUser" | "activeWorkspace" | "workspaces" | "layoutMode"
>;
type View = Pick<WorkstationCompositorSnapshot,
  "sessionState" | "activePrincipal" | "activeWorkspaceIdHex"
>;

function isId(value: unknown): value is string {
  return typeof value === "string" && /^[0-9a-f]{32}$/.test(value) && value !== "0".repeat(32);
}

export function configuredPrincipal(config: ConfigDto): string | null {
  const principal = typeof config.principalHex === "string" ? config.principalHex.trim().toLowerCase() : null;
  return isId(principal) ? principal : null;
}

function validHost(config: ConfigDto, host: Host): boolean {
  const user = host.activeUser;
  const current = host.activeWorkspace;
  const principal = configuredPrincipal(config);
  if (!principal || user?.principalIdHex !== principal || !isId(user.dataContainerScopeIdHex) ||
      !["zh-CN", "en-US"].includes(user.locale) || typeof user.displayName !== "string" ||
      !["system", "graphite-workstation", "paper-workstation"].includes(user.theme) ||
      !WM_LAYOUT_MODES.includes(host.layoutMode) || !WM_LAYOUT_MODES.includes(current?.layoutMode) ||
      !Number.isSafeInteger(host.sessionGeneration) || host.sessionGeneration < 1 ||
      !["ACTIVE", "LOCKED", "SUSPENDED", "CLOSED"].includes(host.sessionState) ||
      !isId(current?.workspaceIdHex) || current.ownerPrincipalIdHex !== principal ||
      current.state !== "ACTIVE" || !Array.isArray(host.workspaces)) return false;

  const ids = new Set<string>();
  for (const ws of host.workspaces) {
    if (!isId(ws?.workspaceIdHex) || ids.has(ws.workspaceIdHex) ||
        ws.ownerPrincipalIdHex !== principal || !WM_LAYOUT_MODES.includes(ws.layoutMode) ||
        !Number.isSafeInteger(ws.revision) || ws.revision < 1 || typeof ws.name !== "string") return false;
    if (ws.workspaceIdHex === current.workspaceIdHex &&
        (ws.state !== current.state || ws.revision !== current.revision)) return false;
    ids.add(ws.workspaceIdHex);
  }
  return ids.has(current.workspaceIdHex);
}

// The public host snapshot scopes local presentation. It carries neither
// authentication proof nor the user's private Z4 seal.
export function initialWorkstation(config: ConfigDto, host: Host | null): WorkstationCompositorConfig {
  const local: WorkstationCompositorConfig = {
    initialSecuritySealPhrase: host?.activeUser?.locale === "en-US" ? "Personal seal unavailable" : "个人印章不可用",
    initialSessionState: host && ["LOCKED", "SUSPENDED", "CLOSED"].includes(host.sessionState)
      ? host.sessionState : "ACTIVE",
  };
  if (!host || !validHost(config, host)) return local;
  return {
    ...local,
    initialSessionGeneration: host.sessionGeneration,
    initialPrincipal: host.activeUser,
    initialLocale: host.activeUser.locale,
    initialTheme: host.activeUser.theme,
    initialLayoutMode: host.layoutMode,
    // The compositor selects the first row. Rust enumerates by workspace ID.
    initialWorkspaces: [
      host.activeWorkspace,
      ...host.workspaces.filter((ws) =>
        ws.state === "ACTIVE" && ws.workspaceIdHex !== host.activeWorkspace.workspaceIdHex),
    ],
  };
}

export function sameViewOwner(a: View, b: View): boolean {
  return a.activePrincipal.principalIdHex === b.activePrincipal.principalIdHex &&
    a.activePrincipal.dataContainerScopeIdHex === b.activePrincipal.dataContainerScopeIdHex &&
    a.activeWorkspaceIdHex === b.activeWorkspaceIdHex;
}

export function matchesHostOwner(
  config: ConfigDto,
  host: Host,
  view: View,
): boolean {
  return validHost(config, host) &&
    host.activeUser.principalIdHex === view.activePrincipal.principalIdHex &&
    host.activeUser.dataContainerScopeIdHex === view.activePrincipal.dataContainerScopeIdHex &&
    host.activeWorkspace.workspaceIdHex === view.activeWorkspaceIdHex;
}

export function ownsDesktopLists(
  config: ConfigDto,
  host: Host,
  view: View,
): boolean {
  return Boolean(config.platformSupported && config.socketPath?.trim() && config.keyFile?.trim()) &&
    host.sessionState === "ACTIVE" && view.sessionState === "ACTIVE" &&
    matchesHostOwner(config, host, view);
}

// The local-only compositor activates synchronously. A connected workstation
// must hold the existing overlay and input block until the host agrees.
export class HostWorkstation extends WorkstationCompositor {
  private pending?: object;

  constructor(
    config: WorkstationCompositorConfig,
    private readonly confirmActivation?: (from: "LOCKED" | "SUSPENDED") => Promise<boolean>,
  ) {
    super(config);
  }

  public override lockSession(): number {
    const current = this.getSnapshot();
    if (current.sessionState === "CLOSED" || (current.sessionState === "LOCKED" && !this.pending)) {
      return current.sessionGeneration;
    }
    this.pending = undefined;
    return super.lockSession();
  }

  public override suspendSession(): number {
    const current = this.getSnapshot();
    if (current.sessionState !== "ACTIVE") return current.sessionGeneration;
    this.pending = undefined;
    return super.suspendSession();
  }

  public override closeSession(): number {
    this.pending = undefined;
    return super.closeSession();
  }

  public override switchUser(...args: Parameters<WorkstationCompositor["switchUser"]>): number {
    const current = this.getSnapshot();
    if (current.sessionState !== "ACTIVE") return current.sessionGeneration;
    return super.switchUser(...args);
  }

  public override switchWorkspace(workspaceIdHex: string): boolean {
    return this.getSnapshot().sessionState === "ACTIVE" && super.switchWorkspace(workspaceIdHex);
  }

  public override unlockSession(): boolean {
    return this.requestActivation("LOCKED");
  }

  public override resumeSession(): boolean {
    return this.requestActivation("SUSPENDED");
  }

  private requestActivation(from: "LOCKED" | "SUSPENDED"): boolean {
    const before = this.getSnapshot();
    if (this.pending || before.sessionState !== from) return false;
    const activate = () => from === "LOCKED" ? super.unlockSession() : super.resumeSession();
    if (!this.confirmActivation) return activate();
    const attempt = {};
    this.pending = attempt;
    void this.confirmActivation(from).then((approved) => {
      if (this.pending !== attempt || !approved) return;
      const now = this.getSnapshot();
      if (now.sessionState === from && now.sessionGeneration === before.sessionGeneration &&
          sameViewOwner(now, before)) activate();
    }).catch(() => undefined).finally(() => {
      if (this.pending === attempt) this.pending = undefined;
    });
    return false;
  }
}
