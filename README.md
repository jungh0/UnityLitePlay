# LitePlay

[한국어](README.ko.md) · [Sample screenshot](docs/media/input-lab.png) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

[![Desktop builds](https://github.com/jungh0/UnityLitePlay/actions/workflows/release.yml/badge.svg?branch=main)](https://github.com/jungh0/UnityLitePlay/actions/workflows/release.yml)
[![Apache 2.0](https://img.shields.io/badge/license-Apache_2.0-355683)](LICENSE)
![Unity 6 Editor](https://img.shields.io/badge/Unity_6-Editor-30343a)
![macOS experimental](https://img.shields.io/badge/macOS-experimental-925311)

Play a scene, switch projects and test input without bringing a full editor layout to the foreground. LitePlay is a desktop companion for the Unity Editor. Your clicks and keystrokes go to the actual Game View.

![Input Lab running in LitePlay on Windows. Clicks move the orbit and Space reverses it.](docs/media/demo.gif)

## Try the sample

The **0.1.0 preview** includes a small project with a local package reference. From a source checkout on Windows x64, install Unity Editor 6000.0.68f1, WebView2, Rust stable and Visual Studio C++ desktop tools with the Windows SDK.

1. Run `Debug.cmd` to build and open LitePlay.
2. Run `StartSampleUnity.cmd` to open the sample in Unity. Wait for compilation.
3. Select **sample** in LitePlay and press **Play**. Click to move the orbit and press **Space** to reverse it.

On macOS, install Xcode Command Line Tools, Rust stable and PowerShell 7. Run `pwsh -File scripts/debug.ps1` and `pwsh -File scripts/sample.ps1`. The Mac preview uses a separate Game View and has not been tested on a physical Mac. Windows embeds the view and supports GPU sharing on Direct3D 11.

## Install in your project

1. Open [LitePlay 0.1.0 Preview](https://github.com/jungh0/UnityLitePlay/releases/tag/v0.1.0) and download the ZIP for your platform and its SHA-256 file. Compare the checksum, then extract the full ZIP.
2. Start `Start.cmd` on Windows or `app/LitePlay.app` on macOS. Windows builds are unsigned. The experimental Mac build is not notarized.
3. With Git on PATH, choose **Window → Package Manager → + → Install package from git URL** in the Unity Editor. Paste the address below or copy it from the package icon in LitePlay.

   ```text
   https://github.com/jungh0/UnityLitePlay.git?path=/unity-package#v0.1.0
   ```

4. Wait for a filled mint dot next to the project name. Press Play or attach to a running scene. Use Stop to end play mode. Closing the preview leaves the game running.

For disk installation, select **Install package from disk** and open `unity-package/package.json`. Keep that folder in place. To upgrade from a previously named package, remove the old package first and update both components together. The new package ID is `local.liteplay`.

## Local controls

With LitePlay open, run these commands in PowerShell. Replace `MyGame` with a project name or absolute path.

```powershell
.\LitePlay.ps1 list
.\LitePlay.ps1 pause MyGame
.\LitePlay.ps1 step MyGame
.\LitePlay.ps1 resume MyGame
```

Use a trusted desktop session. The package sends paths, status and logs over local IPC. Launch with `--no-discovery` to skip automatic process searches. Directly connected projects remain visible. Read the [security policy](SECURITY.md) before sharing logs or recordings.

## Build and contribute

Run `Build.cmd` on Windows or `pwsh -File scripts/package.ps1` on macOS to produce a local ZIP. The [build workflow](.github/workflows/release.yml) builds Windows and macOS artifacts. See [contributing](CONTRIBUTING.md) for tests, native builds and release checks. [Technical documentation](docs/README.md) is in Korean.

Update affected documentation in the same PR as the code. Keep the [file index](docs/08-file-index.md) and [documentation changelog](docs/CHANGELOG.md) in sync.

## License and trademarks

LitePlay is licensed under [Apache 2.0](LICENSE). See [icon credits](docs/Lucide-LICENSE.txt) and the dependency notices in the release ZIP.

LitePlay is an independent project. Unity Technologies and its affiliates do not sponsor or endorse LitePlay and have no affiliation with it. Unity is a trademark or registered trademark of Unity Technologies or its affiliates in the U.S. and elsewhere.
