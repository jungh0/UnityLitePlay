# LitePlay

Unity 6 Editor only. Windows x64 embeds a real Game View, with GPU sharing on Direct3D 11. The experimental macOS implementation opens a separate Unity Game View. Input goes to Unity directly.

Choose **+ → Install package from git URL** in Package Manager. Paste the address below for [LitePlay 0.2.0](https://github.com/jungh0/UnityLitePlay/releases/tag/v0.2.0). Git must be available on PATH. No source checkout is required. To update an official Git install, select the project tab in LitePlay 0.2.0 or later and click the package update button. You can also install the new release URL manually.

```text
https://github.com/jungh0/UnityLitePlay.git?path=/unity-package#v0.2.0
```

For an offline package source, extract the desktop ZIP and choose **Install package from disk**. Select `unity-package/package.json` and keep that folder in place. Unity references this local directory.

Run the desktop app separately. Select your project and press Play, or attach to a running game. The editor shares the project path, state and logs through a local Windows named pipe or macOS Unix socket. Use a trusted user session. Compatibility depends on Unity Editor internal APIs.

Close Unity before replacing loaded native plugins manually. Remove LitePlay in Package Manager to disconnect permanently. Player builds exclude this package.

[Apache License 2.0](LICENSE.md)

LitePlay is independent of Unity Technologies and its affiliates. They do not sponsor or endorse this project. Unity is a trademark or registered trademark of Unity Technologies or its affiliates in the U.S. and elsewhere.
