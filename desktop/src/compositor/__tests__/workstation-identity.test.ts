// Run from the repository root with npx tsx desktop/src/compositor/__tests__/workstation-identity.test.ts
import { createWorkstationCompositor } from "../index";
import type { ConfigDto, SessionWorkspaceDto, UserProfilePublicDto } from "../../types";
import { bindOmnibarToCompositor } from "../../views/omnibar";
import {
  HostWorkstation,
  configuredPrincipal,
  initialWorkstation,
  ownsDesktopLists,
  sameViewOwner,
} from "../../workstation-identity";

let checks = 0;
function check(value: boolean, reason: string): void {
  if (!value) throw new Error(reason);
  checks += 1;
}

const config: ConfigDto = {
  source: "env",
  principalHex: "CD".repeat(16),
  socketPath: "synthetic-socket",
  keyFile: "synthetic-key-path",
  platformSupported: true,
  resourceRoot: null,
  applicationRoot: null,
  cliSocket: null,
  cliPath: null,
};
const user: UserProfilePublicDto = {
  principalIdHex: "cd".repeat(16),
  dataContainerScopeIdHex: "12".repeat(16),
  locale: "en-US",
  theme: "paper-workstation",
  displayName: "Local operator",
};
const home: SessionWorkspaceDto = {
  workspaceIdHex: "fe".repeat(16),
  ownerPrincipalIdHex: user.principalIdHex,
  state: "ACTIVE",
  layoutMode: "quadrants",
  name: "Main",
  revision: 2,
};
const other = { ...home, workspaceIdHex: "01".repeat(16), name: "Other" };
const host = {
  activeUser: user,
  activeWorkspace: home,
  workspaces: [other, home],
  layoutMode: home.layoutMode,
  sessionState: "ACTIVE" as const,
  sessionGeneration: 7,
};
const compositor = createWorkstationCompositor(initialWorkstation(config, host));
const view = compositor.getSnapshot();
check(view.activePrincipal.principalIdHex === user.principalIdHex, "principal");
check(view.activePrincipal.dataContainerScopeIdHex === user.dataContainerScopeIdHex, "container");
check(view.activeWorkspaceIdHex === home.workspaceIdHex, "active workspace precedes sorted list");
check(view.workspaces.length === 2 && view.wm.layoutMode === home.layoutMode, "layout");
check(view.sessionGeneration === 7 && view.locale === user.locale && view.theme === user.theme, "session");
check(ownsDesktopLists(config, host, view), "matching active local and host sessions");
check(!initialWorkstation(config, null).initialPrincipal, "a missing snapshot cannot mint a profile");

for (const principalHex of [null, "", "bad", "00".repeat(16), "ff".repeat(16)]) {
  const wrong = { ...config, principalHex };
  check(!initialWorkstation(wrong, host).initialPrincipal, "no foreign principal projection");
  check(!ownsDesktopLists(wrong, host, view), "reject unbound or different principal");
}
check(configuredPrincipal({ ...config, principalHex: "00".repeat(16) }) === null, "zero is unbound");
for (const change of [{ keyFile: null }, { socketPath: " " }, { platformSupported: false }]) {
  check(!ownsDesktopLists({ ...config, ...change }, host, view), "incomplete control connection");
}
for (const change of [
  { activeWorkspace: { ...home, ownerPrincipalIdHex: "be".repeat(16) } },
  { activeWorkspace: { ...home, state: "ARCHIVED" as const } },
  { activeWorkspace: { ...home, revision: 3 } },
  { workspaces: [other] },
  { workspaces: [home, home] },
  { workspaces: [home, { ...other, ownerPrincipalIdHex: "ff".repeat(16) }] },
  { activeUser: { ...user, dataContainerScopeIdHex: "" } },
  { sessionGeneration: 0 },
]) {
  const invalid = { ...host, ...change };
  check(!initialWorkstation(config, invalid).initialPrincipal, "invalid workspace/session projection");
  check(!ownsDesktopLists(config, invalid, view), "invalid workspace/session read");
}
for (const sessionState of ["LOCKED", "SUSPENDED", "CLOSED"] as const) {
  const inactive = { ...host, sessionState };
  const local = createWorkstationCompositor(initialWorkstation(config, inactive)).getSnapshot();
  check(local.sessionState === sessionState && local.sessionGeneration === 7, "preserve inactive session");
  check(!ownsDesktopLists(config, inactive, view), "inactive host");
  check(!ownsDesktopLists(config, host, local), "inactive view");
}
compositor.switchWorkspace(other.workspaceIdHex);
check(!ownsDesktopLists(config, host, compositor.getSnapshot()), "another workspace");
compositor.switchWorkspace(home.workspaceIdHex);
check(sameViewOwner(view, compositor.getSnapshot()), "same workspace can request a fresh read");
compositor.switchUser({ ...user, dataContainerScopeIdHex: "cc".repeat(16) });
check(!sameViewOwner(view, compositor.getSnapshot()), "same principal with a different container");
check(!ownsDesktopLists(config, host, compositor.getSnapshot()), "different container must not query");
compositor.switchUser({ ...user, principalIdHex: "aa".repeat(16) });
check(!ownsDesktopLists(config, host, compositor.getSnapshot()), "another principal must not query");

async function activationChecks(): Promise<void> {
  const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 0));
  for (const state of ["LOCKED", "SUSPENDED"] as const) {
    let resolve!: (confirmed: boolean) => void;
    let requests = 0;
    const workstation = new HostWorkstation(initialWorkstation(config, host), async (from) => {
      requests++;
      if (requests === 2) throw new Error("unavailable");
      return from === state && new Promise<boolean>((done) => { resolve = done; });
    });
    const { controller, unbind } = bindOmnibarToCompositor(workstation);
    const activate = () => state === "LOCKED" ? workstation.unlockSession() : workstation.resumeSession();
    const deactivate = () => state === "LOCKED" ? workstation.lockSession() : workstation.suspendSession();
    const checkBlocked = (reason: string) => {
      workstation.handleKeydown({ key: " ", ctrlKey: true });
      check(workstation.getSnapshot().sessionState === state, reason);
      check(!controller.getSnapshot().open && !controller.openPalette(), "private draft stays hidden");
    };
    controller.openPalette();
    controller.setDraftUtterance("private draft");
    deactivate();
    activate();
    activate();
    check(requests === 1, "coalesce repeated activation attempts");
    checkBlocked("await host confirmation");
    resolve(false);
    await settle();
    checkBlocked("host rejection");
    activate();
    await settle();
    checkBlocked("host exception");
    workstation.switchUser({ ...user, principalIdHex: "bb".repeat(16) });
    check(!workstation.switchWorkspace(other.workspaceIdHex), "no workspace bypass");
    checkBlocked("no local account bypass");
    activate();
    resolve(true);
    await settle();
    check(workstation.getSnapshot().sessionState === "ACTIVE" && controller.openPalette(), "confirmed activation");
    check(controller.getSnapshot().draftUtterance === "private draft", "same owner retains draft");
    deactivate();
    activate();
    workstation.closeSession();
    resolve(true);
    await settle();
    workstation.handleKeydown({ key: "l", altKey: true, ctrlKey: true });
    workstation.unlockSession();
    await settle();
    check(workstation.getSnapshot().sessionState === "CLOSED", "late approval cannot reopen closed desktop");
    unbind();
  }
  const local = new HostWorkstation(initialWorkstation(config, null));
  local.lockSession();
  check(local.unlockSession(), "the offline preview remains usable");
  console.log(`Workstation identity checks passed (${checks})`);
}

void activationChecks();
