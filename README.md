# xdg-desktop-portal-logind

A standalone `org.freedesktop.impl.portal.Inhibit` backend for systemd-logind
and elogind. Applications use the public [XDG Inhibit portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Inhibit.html).
Only the portal frontend calls this backend. Sandboxed applications do not need
direct access to logind on the system bus.

Use this backend on desktops such as sway or niri when you want logind to handle
inhibition. If your desktop already provides session management and inhibition
(for example, GNOME), prefer its native integration.

## Supported requests

| XDG flag | Value | logind `what` | logind `mode` |
|---|---:|---|---|
| Logout | 1 | `shutdown` | `block-weak` |
| User Switch | 2 | Unsupported | — |
| Suspend | 4 | `sleep` | `block` |
| Idle | 8 | `idle` | `block` |

Combine flags with bitwise OR. Suspend and Idle together use one `sleep:idle`
lock in `block` mode. Logout always uses a separate weak lock. For example,
flags `13` request both `shutdown` in `block-weak` mode and `sleep:idle` in
`block` mode.

The backend rejects an empty mask, unknown bits, or any request containing
User Switch. If logind denies a lock or does not support its mode, the backend
releases any locks already acquired for that request and reports failure.
It never substitutes a strong shutdown lock for a weak one.

## What Logout protects

**Logout signals an objection to system shutdown or reboot. It does not
prevent a compositor from ending the desktop session.** A privileged caller
or the user who owns the weak lock can override it. An automatic updater
running as root may therefore reboot while the lock is held.

The backend does not queue or retry a reboot. Releasing a lock does not
resume a rejected reboot. To reboot after an application finishes, the reboot
scheduler must check for weak `shutdown` locks, keep the request pending and
retry when the locks disappear. The scheduler sets the maximum postponement.

Applications should request inhibition before starting work, wait for a
successful `Request.Response`, then call `Request.Close` after saving their
state. Closing the request or disconnecting the application releases all its
locks for that request. Save work incrementally in case shutdown proceeds anyway.

## Compatibility and limitations

- Logout requires `block-weak`, introduced in systemd 257. With older systemd
  releases or elogind, support depends on the installed implementation.
  If `block-weak` is unavailable, requests containing Logout fail. Suspend and
  Idle still work independently.
- Idle affects programs that honor logind idle inhibitors. For example, swayidle
  suppresses its idle timeouts when built with systemd or elogind support and
  configured to initialize logind integration via `before-sleep`, `lock` or
  `idlehint`. This backend does not implement `org.freedesktop.ScreenSaver`.
- This backend is not a session manager. `CreateMonitor` and `QueryEndResponse`
  return `NotSupported`. It sends no screensaver notifications or session state
  changes (`Running`, `Query End`, `Ending`). Do not wait for a logout query
  before acquiring an inhibitor.

## Installation

From the checkout root, build and install the daemon (release by default):

```sh
cargo xtask install --prefix "$HOME/.local"
```

The daemon is installed to `PREFIX/libexec/xdg-desktop-portal-logind`; the portal
and D-Bus activation files go under `PREFIX/share`. The default prefix is `/usr/local`.

For a debug build, pass `--debug` after `--`:

```sh
cargo xtask install --prefix "$HOME/.local" -- --debug
```

To stage a prebuilt daemon for packaging:

```sh
DESTDIR=/tmp/staging cargo xtask install --binary /path/to/prebuilt-daemon --prefix /usr
```

See `cargo xtask --help` for other options.

In `~/.config/xdg-desktop-portal/portals.conf`, preserve existing backend preferences
and add (or replace) this key under `[preferred]`:

```ini
[preferred]
# Keep existing default= and other interface preferences here.
org.freedesktop.impl.portal.Inhibit=logind
```

## Checking inhibition

These examples start a private session bus and a real portal frontend. They
acquire **real system inhibitors** but do not initiate shutdown or suspend.

```sh
sh scripts/test-portal.sh logout 30
sh scripts/test-portal.sh logout:sleep:idle 30
sh scripts/test-portal.sh --client-death logout:idle
```

While the second example runs, use `systemd-inhibit --list` or
`elogind-inhibit --list` in another terminal. Look for two entries from the
backend: `shutdown` / `block-weak` and `sleep:idle` / `block`. The client-death
example kills only the test client and checks that all its locks disappear
while the frontend and backend stay running.

To test against **mock logind** instead, run the private-bus integration tests.
They require `dbus-daemon`, `dbus-run-session` and `xdg-desktop-portal`.

```sh
cargo test --locked --test portal -- --ignored
```
