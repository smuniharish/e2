# Desktop apps with Tauri and Electron

Implementation detail for desktop applications built from web front ends: process models, IPC security, isolation, updates and code signing, packaging, and choosing between Tauri and Electron. Freshness: written against Electron 45 (npm `electron` latest 45.8.3; 46 in beta) and Tauri 2 (npm `@tauri-apps/api` 2.13.0, `@tauri-apps/cli` 2.13.1; 3.0 in alpha) when checked on 2027-01-02; last reviewed 2027-01. Electron ships a major every eight weeks, so re-check the support window before each release of your app.

Contents: 1. Choosing a framework | 2. Process models | 3. Electron security baseline | 4. Electron IPC | 5. Tauri capabilities and IPC | 6. Updates and code signing | 7. Packaging and release | 8. Failure modes and recovery | 9. Verification | 10. Version notes | 11. Limitations | 12. Review checklist

## 1. Choosing a framework

| Concern | Electron | Tauri 2 |
|---|---|---|
| Rendering engine | Bundled Chromium; identical rendering on every OS | OS webview: WebView2 (Windows), WKWebView (macOS), webkitgtk (Linux); rendering and API support differ per platform |
| Privileged back end | Node.js in the main process; JavaScript/TypeScript throughout | Rust core process; JavaScript front end |
| Installer size and memory | Larger, because Chromium and Node ship with every app | Smaller, because the engine is provided by the OS |
| Engine security patches | Arrive only when you upgrade Electron and ship an update | Arrive through OS or WebView runtime updates, outside your release cycle |
| Permission model | Opt-in hardening (context isolation, sandbox, fuses, your own IPC allowlist) | Capability files deny by default and grant commands per window |
| Mobile targets | Not supported | iOS and Android targets share the capability model |
| Team skills | Web and Node only | Needs Rust for custom commands and plugins |

Prefer **Electron** when pixel-identical rendering across platforms, a Chromium-only web API, or an all-JavaScript team outweighs size. Prefer **Tauri** when footprint, a deny-by-default permission model or shared desktop/mobile code matter more and the team can own Rust. Either way, do not choose a desktop shell to display arbitrary remote websites: both frameworks assume the front end is your code.

## 2. Process models

**Electron**: one main process (Node.js, full OS access, owns windows and app lifecycle), one renderer process per web contents (Chromium, should be sandboxed), preload scripts that run before page scripts in an isolated context and expose a narrow API through `contextBridge`, and utility processes for background Node work.

**Tauri**: one Core process (Rust, full OS access, global state such as settings and database connections) that creates WebView processes for the UI. All IPC is routed through the Core, which makes it the single place to intercept and filter messages.

Rule for both: treat the web layer as untrusted input to the privileged process. An XSS in the web layer must not become code execution on the user's machine.

## 3. Electron security baseline

Defaults since Electron 5 (no Node integration), 12 (context isolation) and 20 (renderer sandbox) cover the largest risks. Do not turn them off.

```js
// Incorrect: renderer script can reach Node; an XSS becomes remote code execution
new BrowserWindow({ webPreferences: { nodeIntegration: true, contextIsolation: false } })

// Correct: keep defaults, expose a narrow preload API
const win = new BrowserWindow({
  webPreferences: { preload: path.join(__dirname, 'preload.js') }, // sandbox, contextIsolation on by default
})
win.loadFile('index.html')
```

- Disabling context isolation also disables the sandbox for that renderer, whatever `sandbox` says.
- Electron approves all session permission requests (camera, notifications, geolocation) unless you install `session.setPermissionRequestHandler`; install one that denies by default.
- Set a restrictive Content Security Policy (`script-src 'self'`); use a `<meta>` tag for local files, because headers cannot be set on `file://`.
- Prefer a custom protocol over `file://` for app content, and load remote resources only over HTTPS.
- Block unexpected navigation (`will-navigate`) and new windows (`setWindowOpenHandler`); open external links with `shell.openExternal` only after allowlisting the scheme and host.
- Never enable `webSecurity: false`, `allowRunningInsecureContent`, experimental Blink features or `allowpopups` in production.
- Flip fuses at package time: disable `runAsNode` (use utility processes instead of `child_process.fork`), and enable `embeddedAsarIntegrityValidation` with `onlyLoadAppFromAsar` so only the validated archive can load. Fuses are protected only if the binary is code-signed.

## 4. Electron IPC

```js
// preload.js - Incorrect: hands the page the whole IPC bus
contextBridge.exposeInMainWorld('ipc', ipcRenderer)

// preload.js - Correct: one function per operation, no raw Electron objects
contextBridge.exposeInMainWorld('files', {
  openRecent: (id) => ipcRenderer.invoke('files:open-recent', id),
})

// main.js - validate the sender and the arguments on every handler
ipcMain.handle('files:open-recent', (event, id) => {
  if (new URL(event.senderFrame.url).protocol !== 'app:') throw new Error('untrusted sender')
  if (typeof id !== 'string' || !/^[a-z0-9-]{1,64}$/.test(id)) throw new Error('bad id')
  return recentFiles.open(id)   // resolves id to a known path; never accepts a raw path
})
```

- Expose operations, not capabilities: `openRecent(id)` rather than `readFile(path)`.
- Validate `event.senderFrame` on every handler; iframes and navigated pages can send IPC too.
- Never pass callbacks, `ipcRenderer`, or Electron/Node objects through `contextBridge`.
- Prefer `invoke`/`handle` (request-response with errors) over fire-and-forget `send` for anything that changes state.

## 5. Tauri capabilities and IPC

Commands and plugin APIs are unreachable from the front end until a capability grants them to a window.

```json
// src-tauri/capabilities/main.json
{
  "identifier": "main-window",
  "windows": ["main"],
  "permissions": ["core:default", "dialog:allow-open", "fs:allow-read-text-file"],
  "platforms": ["linux", "macOS", "windows"]
}
```

- Give each window its own capability file and grant only the commands it uses. A window listed in several capabilities receives the union of all of them, which silently widens its boundary.
- Scope file-system and shell permissions to explicit paths and programs; `fs` access without a scope is equivalent to full disk access for any script in that window.
- Remote URLs have no access to Tauri APIs unless a capability lists them under `remote.urls`. Treat adding one as a security review item.
- Validate command arguments in Rust even when the capability allows the call; the capability decides who may call, not what values are safe.
- Use the Isolation pattern, which the Tauri docs recommend wherever possible: an injected isolation application inspects every IPC message before it reaches the Core, limiting damage from compromised front-end dependencies.
- Keep a restrictive CSP in `tauri.conf.json`; Tauri's IPC boundary does not replace XSS prevention.

## 6. Updates and code signing

| Step | Electron | Tauri |
|---|---|---|
| OS code signing | Required in practice: macOS requires signing plus Apple notarisation; Windows warns on unsigned apps. Since June 2023 new Windows code-signing certificates need hardware-protected keys (the Electron docs phrase this as needing an EV certificate), so use a hardware token, an HSM or a cloud service such as Azure Artifact Signing | Same OS requirements apply to the bundles Tauri produces |
| Update integrity | Squirrel.Mac auto-update only works for signed apps; on other platforms integrity depends on the updater you choose and HTTPS | Updater signature verification is mandatory and cannot be disabled; public key in `tauri.conf.json`, private key signs artefacts |
| Transport | Use HTTPS update feeds | TLS is enforced in production; `dangerousInsecureTransportProtocol` exists and should stay off |

- Store signing keys and certificates in a hardware-backed or cloud signing service, not on developer laptops or in repository secrets readable by pull requests.
- Losing the Tauri updater private key means installed apps can no longer receive updates; back it up with access control and record who can use it.
- Stage rollouts (a small percentage or a beta channel first), monitor crash and update-failure rates, and keep the previous version's artefacts available for rollback.
- Electron apps must ship updates at least as often as Electron drops support for their major; an unsupported Electron means unpatched Chromium in every installation.

## 7. Packaging and release

- Build each OS on its own runner (or a supported cross-compilation path) and sign as part of the pipeline, not by hand.
- Pin Electron or Tauri versions exactly and upgrade deliberately; review the breaking-changes notes for each Electron major.
- Exclude development files, source maps with secrets and test fixtures from the package; inspect the archive before release.
- Record the framework version, Chromium or WebView minimum version, signing identity and updater key id in release notes for incident response.
- For Tauri on Windows, decide how WebView2 reaches target machines using the installer options documented for your Tauri version, and test an offline install on a clean machine.

## 8. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| XSS in a chat message runs shell commands | Node integration or a broad preload API reachable from the renderer | Restore defaults; replace the API with narrow operations; validate sender and args |
| Renderer can read arbitrary files | Preload exposes `readFile(path)` or Tauri `fs` without scope | Expose operations on ids; add path scopes |
| App silently grants camera or location | No Electron permission request handler | Add a deny-by-default handler |
| Tauri window gained unexpected commands | Window listed in several capabilities | Split capability files per window; review union |
| Users get "unknown publisher" or Gatekeeper blocks | Missing signing or notarisation | Sign and notarise in CI; re-release |
| Updates fail for all users after key rotation | Tauri private key lost or public key changed without transition | Restore key from backup; ship a manual-install release if lost |
| Layout breaks only on Linux or older Windows | OS webview differences under Tauri | Test on every target webview; add feature detection and fallbacks |
| Scanner flags a Chromium CVE in the app | Electron major out of support | Upgrade Electron and ship; adopt a release cadence that tracks support |

## 9. Verification

- Electron: confirm `contextIsolation`, `sandbox` and `nodeIntegration` values at runtime for every window; run an automated Electron security linter in CI if the team uses one; read the fuse state from the packaged binary.
- Attempt IPC from an injected script in a test build (and from an iframe) and confirm handlers reject untrusted senders and malformed arguments.
- Tauri: review generated capability schemas per window; try a command not granted and confirm it is rejected.
- Verify signatures on every artefact (`codesign`/`spctl` on macOS, `signtool verify` on Windows) and install an update from the real feed on a clean machine.
- Confirm the Electron major is within the latest three stable majors at each release.

## 10. Version notes

- Electron security checklist (20 recommendations, defaults by version, permission handler, CSP, IPC sender validation, fuses): https://www.electronjs.org/docs/latest/tutorial/security (checked 2027-01-02, docs at v45.8.3).
- Electron release timeline and support policy (latest three stable majors, eight-week cadence, only latest minor per major patched): https://www.electronjs.org/docs/latest/tutorial/electron-timelines.
- Electron code signing (macOS notarisation, Squirrel.Mac requirement, Windows EV requirement since June 2023, Azure Artifact Signing): https://www.electronjs.org/docs/latest/tutorial/code-signing.
- Electron fuses: https://www.electronjs.org/docs/latest/tutorial/fuses.
- Tauri process model and platform webviews: https://v2.tauri.app/concept/process-model/.
- Tauri security overview and trust boundaries: https://v2.tauri.app/security/; capabilities: https://v2.tauri.app/security/capabilities/.
- Tauri Isolation pattern: https://v2.tauri.app/concept/inter-process-communication/isolation/.
- Tauri updater (mandatory signatures, key loss, TLS enforcement): https://v2.tauri.app/plugin/updater/.
- Package versions: npm registry dist-tags for `electron`, `@tauri-apps/api`, `@tauri-apps/cli`, checked 2027-01-02.

## 11. Limitations

- Other shells (Flutter desktop, .NET MAUI, Wails, native toolkits) are not compared.
- Store distribution (Mac App Store, Microsoft Store) adds sandbox and review rules not covered here.
- Electron update tooling outside the built-in `autoUpdater` (for example third-party updaters) was not evaluated.
- Tauri 3 is in alpha at review; capability and plugin APIs may change.

## 12. Review checklist

- [ ] Framework choice is recorded with the rendering, size, patching and skills trade-offs above.
- [ ] Electron: Node integration off, context isolation and sandbox on in every window; permission handler denies by default; navigation and new windows restricted.
- [ ] Preload or command APIs expose narrow operations; every handler validates sender and arguments.
- [ ] Tauri: one capability per window, scoped `fs`/`shell` permissions, no unexplained `remote.urls`, Isolation pattern considered.
- [ ] CSP is restrictive; no remote code runs with privileged access.
- [ ] Artefacts are signed (and notarised on macOS); updater keys are in managed storage with a backup and named custodians.
- [ ] Electron major is supported; upgrade cadence is scheduled.
