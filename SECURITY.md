# Reporting a security issue

Report issues against the latest preview. Older builds have no separate maintenance branch.

Use **Security → Report a vulnerability** in the GitHub repository when available. If private reporting is disabled, open a public issue asking the maintainer to enable it. Leave out technical details until a private channel is available.

In the private report, include the affected version, OS, Unity version, impact and minimal reproduction using the sample. Remove credentials, personal paths, game content and identifying screenshots. Never post an unredacted editor log.

## Local trust boundary

LitePlay runs on a trusted desktop. The editor package sends project paths, state and recent logs over local IPC. Other processes running under the same account may issue commands. The CLI can control playback, save a screenshot and change editor visibility on Windows. Only install packages and binaries from sources you trust.

Use `--no-discovery` to skip process and Unity CLI discovery when recording a demo. Connected editors can still appear. Close unrelated connected sessions and inspect every frame before publishing. Logs under `~/.LitePlay`, screenshots, tooltips and clipboard contents can contain private information.

Compare release hashes before opening a ZIP. The Windows binaries are unsigned and the experimental Mac app is ad hoc signed. See [known limitations](docs/07-security-and-known-issues.md).
