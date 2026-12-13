# LitePlay

[한국어](README.ko.md) · [Sample screenshot](docs/media/input-lab.png) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

[![Desktop builds](https://github.com/jungh0/UnityLitePlay/actions/workflows/release.yml/badge.svg?branch=main)](https://github.com/jungh0/UnityLitePlay/actions/workflows/release.yml)
[![Apache 2.0](https://img.shields.io/badge/license-Apache_2.0-355683)](LICENSE)
![Unity 6 Editor](https://img.shields.io/badge/Unity_6-Editor-30343a)
![macOS experimental](https://img.shields.io/badge/macOS-experimental-925311)

**LitePlay brings multiple Unity projects into one window so you can test changes while AI coding assistants work across projects.**

Each project has its own Unity Editor window. Every time an assistant changes a script, you have to find the right window, check whether compilation finished, run the scene and read the console. With several projects open, keeping track of those windows becomes a job of its own.

On Windows, click the **eye icon** on each project tab to hide all the main editor windows. The editors keep running in the background. Switch tabs in LitePlay to check compilation, inspect logs and play or pause each scene.

LitePlay uses Unity’s **native Game View**. On Windows, it embeds the view inside LitePlay and sends mouse and keyboard input directly to it. There’s no video encoding or streaming. The experimental macOS build opens a separate Game View for interaction.

![Input Lab running in LitePlay on Windows. Clicks move the orbit and Space reverses it.](docs/media/demo.gif)

**Install the desktop app once per computer and the editor package once per Unity project.** Keep the Unity Editor running. On subsequent launches, open your project in Unity, start LitePlay and select the project tab.

[Install](#install-in-your-project) · [First run](#first-run) · [Controls](#controls) · [Troubleshooting](#troubleshooting) · [Updates](#updates-and-removal) · [Sample](#try-the-sample) · [CLI](#local-controls)

## Install in your project

### 1. Start the desktop app

| Platform | LitePlay 0.2.0 Preview | Launch |
| --- | --- | --- |
| Windows x64 | [Windows ZIP](https://github.com/jungh0/UnityLitePlay/releases/download/v0.2.0/LitePlay-0.2.0-win-x64.zip) · [SHA-256](https://github.com/jungh0/UnityLitePlay/releases/download/v0.2.0/LitePlay-0.2.0-win-x64.zip.sha256) | Install WebView2 Runtime if needed. Run `Start.cmd`. |
| Apple Silicon Mac | [macOS ZIP](https://github.com/jungh0/UnityLitePlay/releases/download/v0.2.0/LitePlay-0.2.0-macos-arm64.zip) · [SHA-256](https://github.com/jungh0/UnityLitePlay/releases/download/v0.2.0/LitePlay-0.2.0-macos-arm64.zip.sha256) | Open `app/LitePlay.app`. The Mac preview uses a separate Game View and still needs testing on a physical Mac. |

On the [release page](https://github.com/jungh0/UnityLitePlay/releases/tag/v0.2.0), choose the ZIP named for your platform. **Source code** is for building the app or trying the sample. The prebuilt app needs no Rust toolchain. Windows builds are unsigned and the Mac app is not notarized.

Before launching, compare the hash below with the first value in the matching `.sha256` file. Extract the **entire ZIP**, keeping the folders together.

```powershell
# Windows PowerShell
Get-FileHash .\LitePlay-0.2.0-win-x64.zip -Algorithm SHA256
```

```sh
# macOS Terminal
shasum -a 256 LitePlay-0.2.0-macos-arm64.zip
```

### 2. Install the Unity package

1. Run `git --version` in a terminal. If you just installed Git, restart Unity Hub and the editor so they pick up the new PATH.
2. Open your Unity 6 project. Go to **Window → Package Manager → + → Install package from git URL**.
3. Paste the full URL below and click **Install**. You can also copy it from the package icon in LitePlay or from `INSTALL.txt` in the ZIP.

```text
https://github.com/jungh0/UnityLitePlay.git?path=/unity-package#v0.2.0
```

Look for **LitePlay** (`local.liteplay`) under **In Project**. Wait for compilation and a **filled mint dot** beside your project in LitePlay. The package runs only in the editor. Git installation requires no local source checkout.

**Without Git**, use **+ → Install package from disk** and select `unity-package/package.json` in the extracted ZIP. Keep that directory in place. Unity references it directly.

## First run

1. **Open the scene** you want to test in Unity. Select the matching project tab in LitePlay. Hover over a tab to check its full path.
2. **Choose landscape or portrait** at the top right. Press ▶ in the center or on the bottom bar. If Unity is already playing, click **Connect** (게임 연결) in the center.
3. **Click inside the game** to give it keyboard focus. On macOS, interact with the separate Unity Game View.
4. Press **⏸** to pause, **▶** to resume or **■** to stop play mode.

> Switching tabs or closing LitePlay disconnects the preview. The game continues running in Unity. To return, select its tab and reconnect if prompted.

## Controls

![LitePlay running Input Lab with project tabs above and playback controls below](docs/media/input-lab.png)

| Location | Control | What it does |
| --- | --- | --- |
| Top left | Project tabs | Switch between open projects. Scroll the tab strip with the mouse wheel. |
| Top right | Eye · Windows only | Hide or restore the main Unity window while keeping the preview available. |
| Top right | Package | Copy the Git URL or find the local package path. |
| Top right | Landscape / portrait | Request 1920 × 1080 or 1080 × 1920. LitePlay remembers your choice per project. |
| Bottom left | Console | Show the latest 80 entries for this project. Clear affects only the LitePlay log buffer. |
| Bottom center | Stop / play / pause | End play mode, start the scene, pause or resume. |
| Bottom center | Circular arrows | Ask Unity to refresh assets and scripts. The icon spins while Unity reports compilation. |
| Bottom right | Resolution, FPS and expand | Check Unity's reported values. Click expand again or press Esc with LitePlay focused to restore the layout. |

### Project indicators

| Tab marker | Meaning | Next step |
| --- | --- | --- |
| Filled mint dot | Connected | Wait for compilation, then play or attach. |
| Mint ring | Package registered, awaiting connection | Check the Unity Console for compilation errors. |
| Gray dot | Package missing | Install the package in this project. |
| Dotted ring | Installation status unknown | Check Package Manager directly. |

### Keep the editor out of the way

On Windows, LitePlay temporarily applies **Play Unfocused** to existing Game Views when it starts play mode. Use the eye icon to hide the main window. Separate tools and dialogs can stay visible. A normal exit restores hidden windows. After a forced exit, reopen LitePlay and click the eye on the affected tab.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| No project tabs | Open the project on the same computer and allow about 10 seconds for discovery. With `--no-discovery`, only directly connected editors appear. |
| Git installation fails | Check Git on PATH and include the full `?path=/unity-package#v0.2.0` suffix. Disk installation also works. |
| A tab appears but Play is disabled | Discovery can find projects before the package loads. Check the dot, wait for compilation and resolve the first Unity Console error. |
| Empty preview during play | Close the installation dialog and click Connect. If input works without video on Windows, check Direct3D 11 and the package version. On Mac, look for the separate Game View. |
| Keys do nothing | Click inside the Game View and check that the scene is running and unpaused. |

## Updates and removal

### In-app updates

**Upgrading from 0.1.0?** Download the 0.2.0 desktop ZIP once and launch it. Stop play mode, select a project using the official 0.1.0 Git URL and click **↓ 패키지**. Once `Packages/manifest.json` points to `#v0.2.0`, **save your work and reopen the Unity project** to finish this first upgrade. Confirm LitePlay 0.2.0 in Package Manager. You can also install the Git URL above directly.

LitePlay checks GitHub on launch and every six hours. Open the package menu to turn off **새 버전 자동 확인** or choose **지금 확인** to check manually. Installation requires a click.

- **↓ 앱** downloads the release for your platform, verifies the ZIP against GitHub's SHA-256 digest, replaces the desktop app and restarts it. Use a writable folder and keep the distribution layout.
- **↑ on a project tab** signals a newer package. Select the tab and click **↓ 패키지** to update its official Git dependency. Stop play mode, including paused sessions. Pending updates wait for compilation. Use **대기 취소** to cancel before submission.
- If both are available, update the app first and then each project. Review the project's manifest and lock file. Local packages, embedded packages and forks remain under manual control. The app update leaves the bundled disk package untouched.

### Manual updates

The Git URL pins the package to `v0.2.0`. The circular arrows refresh project assets. They do not download releases.

1. Get the matching app ZIP and Git URL from [Releases](https://github.com/jungh0/UnityLitePlay/releases). Close LitePlay, extract to a new folder and start the new app.
2. Stop play mode in each project. Use **Install package from git URL** again with the new release URL. You can update the same Git package in place.
3. For disk installs, select the new `unity-package/package.json`. When switching from disk to Git or migrating from a differently named package, remove the previous package first.
4. Wait for compilation and check the connection. For shared projects, commit both `Packages/manifest.json` and `Packages/packages-lock.json`.

To uninstall, select **LitePlay → Remove** in Package Manager for each project. Once no project depends on the local folder, close the app and delete its extracted directory.

## Try the sample

Download the [source ZIP](https://github.com/jungh0/UnityLitePlay/archive/refs/tags/v0.2.0.zip) and extract it. Add the `sample/` folder in Unity Hub and open it with **6000.0.68f1**. Keep the sibling `unity-package/` folder in place. The sample already references it.

Start the prebuilt app, select **sample** and press **Play**. An empty scene is fine. Click to move the orbit, then press **Space** to reverse it. Check the CLICK and SPACE counters, change orientation and try pausing and resuming.

To build from source on Windows, install Rust stable, MSVC C++ desktop tools and the Windows SDK. Run `Debug.cmd` for the app and `StartSampleUnity.cmd` for the editor. On macOS, install Xcode Command Line Tools, Rust stable and PowerShell 7. Run `pwsh -File scripts/debug.ps1` and `pwsh -File scripts/sample.ps1`.

## Local controls

Open PowerShell in the extracted app directory with LitePlay running. Use PowerShell 7 on macOS. Run the commands individually, replacing `MyGame` with a project folder name or a quoted absolute path. For this example, start play mode in LitePlay first.

```powershell
.\LitePlay.ps1 list
.\LitePlay.ps1 pause MyGame
.\LitePlay.ps1 step MyGame
.\LitePlay.ps1 shot MyGame
.\LitePlay.ps1 resume MyGame
.\LitePlay.ps1 logs MyGame
.\LitePlay.ps1 stop MyGame
```

- Use `step` while paused. With a connected preview, `shot` saves a PNG in Pictures. Check `logs` for the path.
- CLI `play`, `restart` and `stop` detach the selected preview. Click Connect to see the running scene again. A `sent` reply for a playback command means it was queued. Check `list` for the resulting state.
- On Windows, `hide` and `show` control the editor window. In a source checkout, `.\LitePlay.ps1 sample (Resolve-Path .\sample).Path` selects the open sample and starts or attaches to it.

Use a trusted desktop session. The package sends paths, status and logs over local IPC. Launch with `--no-discovery` to skip automatic process searches. Directly connected projects remain visible. Read the [security policy](SECURITY.md) before sharing logs or recordings.

## Build and contribute

Run `Build.cmd` on Windows or `pwsh -File scripts/package.ps1` on macOS to produce a local ZIP. The [build workflow](.github/workflows/release.yml) builds Windows and macOS artifacts. See [contributing](CONTRIBUTING.md) for tests, native builds and release checks. [Technical documentation](docs/README.md) is in Korean.

Update affected documentation in the same PR as the code. Keep the [file index](docs/08-file-index.md) and [documentation changelog](docs/CHANGELOG.md) in sync.

## License and trademarks

LitePlay is licensed under [Apache 2.0](LICENSE). See [icon credits](docs/Lucide-LICENSE.txt) and the dependency notices in the release ZIP.

LitePlay is an independent project. Unity Technologies and its affiliates do not sponsor or endorse LitePlay and have no affiliation with it. Unity is a trademark or registered trademark of Unity Technologies or its affiliates in the U.S. and elsewhere.
