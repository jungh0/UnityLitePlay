# Reporting a security issue

Report issues against the latest preview. Older builds have no separate maintenance branch.

Use **Security → Report a vulnerability** in the GitHub repository when available. If private reporting is disabled, open a public issue asking the maintainer to enable it. Leave out technical details until a private channel is available.

In the private report, include the affected version, OS, Unity version, impact and minimal reproduction using the sample. Remove credentials, personal paths, game content and identifying screenshots. Never post an unredacted editor log.

## Local trust boundary

LitePlay runs on a trusted desktop. The editor package sends project paths, state and recent logs over local IPC. Other processes running under the same account may issue commands. The CLI can control playback, save a screenshot and change editor visibility on Windows. Only install packages and binaries from sources you trust.

Use `--no-discovery` to skip process and Unity CLI discovery when recording a demo. Connected editors can still appear. Close unrelated connected sessions and inspect every frame before publishing. Logs under `~/.LitePlay`, screenshots, tooltips and clipboard contents can contain private information.

Compare release hashes before opening a ZIP. The Windows binaries are unsigned and the experimental Mac app is ad hoc signed. See [known limitations](docs/07-security-and-known-issues.md).

## Updates

Updater-enabled builds contact the public GitHub Releases API at launch and every six hours unless disabled in the package menu. The request does not include project paths, logs or credentials. GitHub receives ordinary network metadata including the client IP address. A manual check uses the same endpoint.

A click authorizes one installation. The desktop updater trusts the official repository and GitHub over HTTPS. It requires a matching asset name, URL, size and API SHA-256 digest. This does not provide independent publisher authentication if the release account is compromised. Only the executable or Mac bundle is replaced. Keep a known-good archive for recovery.

Package updates change the selected project's official Git pin through Unity Package Manager. For the original 0.1.0 bridge, LitePlay checks the editor PID and path and replaces only the exact official dependency in the manifest. Check the resulting manifest and lock file before committing. If resolution fails, restore the previous pin using Package Manager.
